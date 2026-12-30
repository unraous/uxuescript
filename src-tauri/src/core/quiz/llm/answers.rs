mod choice;
mod json;
mod matching;

use self::choice::{ChoiceCheck, check_choice};
use self::json::{has_unexpected_control_chars, repair_invalid_json_escapes, unwrap_code_fence};
use self::matching::check_matching;
use crate::core::quiz::{Question, llm::AnswerItem};
use anyhow::Result;

#[derive(Debug, thiserror::Error)]
#[error("答案格式错误: {message}")]
pub(super) struct AnswerError {
    message: String,
    choice_hint: Option<String>,
    choice_fallback: Option<Vec<AnswerItem>>,
}

impl AnswerError {
    fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
            choice_hint: None,
            choice_fallback: None,
        }
    }

    pub(super) fn choice_hint(&self) -> Option<&str> {
        self.choice_hint.as_deref()
    }

    pub(super) fn take_choice_fallback(&mut self) -> Option<Vec<AnswerItem>> {
        self.choice_fallback.take()
    }
}

pub(super) fn parse<'a>(
    content: &str,
    questions: impl IntoIterator<Item = &'a Question>,
) -> Result<Vec<AnswerItem>> {
    #[derive(serde::Deserialize)]
    #[serde(untagged)]
    enum Output {
        Array(Vec<AnswerItem>),
        Object { answers: Vec<AnswerItem> },
    }
    let questions: Vec<_> = questions.into_iter().collect();
    let unwrapped = unwrap_code_fence(content);
    let parsed = serde_json::from_str::<Output>(unwrapped)
        .or_else(|first_err| {
            let repaired = repair_invalid_json_escapes(unwrapped);
            serde_json::from_str::<Output>(&repaired).map_err(|_| first_err)
        })
        .map_err(|error| AnswerError::new(format!("JSON 解析失败: {error}")))?;
    let mut answers = match parsed {
        Output::Array(answers) | Output::Object { answers } => answers,
    };
    if answers.len() != questions.len() {
        return Err(AnswerError::new(format!(
            "预期 {} 题，收到 {} 个答案",
            questions.len(),
            answers.len()
        ))
        .into());
    }
    let mut ordered = Vec::with_capacity(questions.len());
    let mut hints = Vec::new();
    let mut can_fallback = true;
    for question in questions {
        let index = answers
            .iter()
            .position(|answer| answer.index == question.data.id)
            .ok_or_else(|| AnswerError::new(format!("题号 {} 缺失或重复", question.data.id)))?;
        let mut answer = answers.remove(index);
        if answer.content.trim().is_empty() {
            return Err(AnswerError::new(format!("题号 {} 的答案为空", question.data.id)).into());
        }
        if has_unexpected_control_chars(&answer.content) {
            return Err(AnswerError::new(format!(
                "题号 {} 的答案包含异常控制字符（请对反斜杠进行 JSON 双转义）",
                question.data.id
            ))
            .into());
        }
        if let Some(count) = question.data.blank_count {
            let blanks: Vec<_> = answer.content.split(';').map(str::trim).collect();
            if blanks.len() != count as usize || blanks.iter().any(|value| value.is_empty()) {
                return Err(AnswerError::new(format!(
                    "题号 {} 需要 {} 个非空答案，收到 {} 项",
                    question.data.id,
                    count,
                    blanks.len()
                ))
                .into());
            }
        }
        match check_matching(question, &answer.content) {
            Ok(normalized) => answer.content = normalized,
            Err(message) => {
                can_fallback = false;
                hints.push(message);
            }
        }
        match check_choice(question, &answer.content) {
            ChoiceCheck::Valid(normalized) => answer.content = normalized,
            ChoiceCheck::OutOfRange { message, fallback } => {
                hints.push(message);
                answer.content = fallback;
            }
        }
        ordered.push(answer);
    }
    if !hints.is_empty() {
        let message = hints.join("；");
        return Err(AnswerError {
            choice_hint: Some(message.clone()),
            message,
            choice_fallback: can_fallback.then_some(ordered),
        }
        .into());
    }
    Ok(ordered)
}

#[cfg(test)]
#[path = "../../../../tests/unit/core/quiz/llm/answers.rs"]
mod tests;
