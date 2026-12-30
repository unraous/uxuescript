use crate::core::quiz::Question;

pub(super) enum ChoiceCheck {
    Valid(String),
    OutOfRange { message: String, fallback: String },
}

pub(super) fn strip_choice_punctuation(raw: &str) -> &str {
    raw.trim()
        .trim_end_matches(['.', '．', '、', ')', '）', '。', ' '])
        .trim_start_matches(['(', '（', ' '])
}

pub(super) fn match_label<'a>(labels: &'a [String], raw: &str) -> Option<&'a String> {
    let trimmed = raw.trim();
    if let Some(exact) = labels
        .iter()
        .find(|label| label.eq_ignore_ascii_case(trimmed))
    {
        return Some(exact);
    }
    let stripped = strip_choice_punctuation(trimmed);
    if stripped.is_empty() {
        return None;
    }
    labels
        .iter()
        .find(|label| strip_choice_punctuation(label).eq_ignore_ascii_case(stripped))
}

fn option_labels(options: &[String]) -> Vec<String> {
    options
        .iter()
        .filter_map(|option| option.split_whitespace().next())
        .map(str::to_owned)
        .collect()
}

fn is_multi_separator(ch: char) -> bool {
    ch.is_whitespace()
        || matches!(
            ch,
            ',' | '，' | '、' | ';' | '；' | '.' | '．' | '(' | ')' | '（' | '）' | '。'
        )
}

fn check_multiple(question: &Question, content: &str, labels: &[String]) -> ChoiceCheck {
    let mut selected = Vec::new();
    let mut invalid = None;
    let all_single_char = labels
        .iter()
        .all(|label| strip_choice_punctuation(label).chars().count() == 1);

    for token in content
        .split(is_multi_separator)
        .map(str::trim)
        .filter(|part| !part.is_empty())
    {
        if let Some(matched) = match_label(labels, token) {
            if !selected.iter().any(|item| item == matched) {
                selected.push(matched.clone());
            }
            continue;
        }
        if all_single_char
            && token
                .chars()
                .all(|ch| ch.is_ascii_uppercase() || ch.is_ascii_digit())
        {
            for ch in token.chars() {
                let piece = ch.to_string();
                if let Some(matched) = match_label(labels, &piece) {
                    if !selected.iter().any(|item| item == matched) {
                        selected.push(matched.clone());
                    }
                } else if invalid.is_none() {
                    invalid = Some(piece);
                }
            }
        } else if invalid.is_none() {
            invalid = Some(token.to_owned());
        }
    }

    if let Some(token) = invalid {
        let fallback = if selected.is_empty() {
            labels[0].clone()
        } else {
            selected.join("")
        };
        return ChoiceCheck::OutOfRange {
            message: format!(
                "题号 {} 的多选答案 [{}] 包含无效选项 [{}]，可选项为 [{}]",
                question.data.id,
                content,
                token,
                labels.join(", ")
            ),
            fallback,
        };
    }
    if selected.is_empty() {
        return ChoiceCheck::OutOfRange {
            message: format!(
                "题号 {} 的多选答案 [{}] 未包含有效选项，可选项为 [{}]",
                question.data.id,
                content,
                labels.join(", ")
            ),
            fallback: labels[0].clone(),
        };
    }
    ChoiceCheck::Valid(selected.join(""))
}

pub(super) fn check_choice(question: &Question, content: &str) -> ChoiceCheck {
    let labels = option_labels(&question.data.options);
    // 只有包含至少两个可选项时才校验标识范围，兼容无选项题与最小单选项占位测试。
    if labels.len() < 2 {
        return ChoiceCheck::Valid(content.to_owned());
    }
    let kind = question.data.kind.as_str();
    if kind.contains("多选") {
        return check_multiple(question, content, &labels);
    }
    if kind.contains("单选") || kind.contains("判断") {
        if let Some(matched) = match_label(&labels, content) {
            return ChoiceCheck::Valid(matched.clone());
        }
        return ChoiceCheck::OutOfRange {
            message: format!(
                "题号 {} 的答案 [{}] 不在可选项 [{}] 中",
                question.data.id,
                content.trim(),
                labels.join(", ")
            ),
            fallback: labels[0].clone(),
        };
    }
    ChoiceCheck::Valid(content.to_owned())
}
