mod answers;
mod batch;
mod media;
mod pool;
mod prompt;
mod protocol;

use crate::config::{general::GeneralConfig, llm::LLMProvider};
use crate::core::quiz::Folio;
use answers::AnswerError;
use anyhow::{Context, Result};
use batch::Batch;
use pool::RequestPool;
use reqwest::header::{ACCEPT, HeaderMap, HeaderValue};
use serde::{Deserialize, Serialize};
use specta::Type;
use std::time::Duration;

#[derive(Serialize, Deserialize, Debug, Clone, Type)]
pub struct AnswerItem {
    pub index: String,
    pub explanation: String,
    pub content: String,
}

fn with_choice_hint(prompt: &prompt::Prompt, hint: &str) -> prompt::Prompt {
    let mut parts = prompt.parts.clone();
    parts.push(prompt::Part::Text(format!(
        "上次输出存在无效选项或格式错误（{hint}）。请严格仅使用对应题目 options 中给出的现有选项标识并按要求格式作答，不要输出页面不存在的标识。"
    )));
    prompt::Prompt {
        system: prompt.system.clone(),
        parts,
    }
}

/// 只重新请求格式错误的批次，已成功批次留在原任务结果中。
async fn solve_batch_inner(
    client: &reqwest::Client,
    provider: &LLMProvider,
    model: &str,
    batch: &Batch,
    pool: &RequestPool,
    allow_choice_fallback: bool,
) -> Result<Vec<AnswerItem>> {
    const MAX_RETRIES: u32 = 2;
    let base_prompt = prompt::build(batch).await?;
    let mut retry_prompt = None;
    for attempt in 0..=MAX_RETRIES {
        let active_prompt = retry_prompt.as_ref().unwrap_or(&base_prompt);
        let result = protocol::solve(client, provider, model, batch, active_prompt, pool).await;
        match result {
            Err(mut error) => {
                let is_answer_error = error.is::<AnswerError>();
                if is_answer_error && attempt < MAX_RETRIES {
                    let hint = error
                        .downcast_ref::<AnswerError>()
                        .and_then(AnswerError::choice_hint)
                        .map(str::to_owned);
                    log::warn!(
                        "题号 {}–{} 的批次{}，重试 {}/{}",
                        batch.questions[0].question.data.id,
                        batch.questions[batch.questions.len() - 1].question.data.id,
                        error,
                        attempt + 1,
                        MAX_RETRIES
                    );
                    retry_prompt = hint.map(|detail| with_choice_hint(&base_prompt, &detail));
                    continue;
                }
                if allow_choice_fallback
                    && let Some(answer_error) = error.downcast_mut::<AnswerError>()
                    && let Some(fallback) = answer_error.take_choice_fallback()
                {
                    log::warn!(
                        "题号 {}–{} 多次重试仍超出页面可选项（{}），已回退为页面有效首选项以便继续提交与自动重试",
                        batch.questions[0].question.data.id,
                        batch.questions[batch.questions.len() - 1].question.data.id,
                        answer_error
                    );
                    return Ok(fallback);
                }
                return Err(error);
            }
            Ok(answers) => return Ok(answers),
        }
    }
    unreachable!("最后一次求解直接返回结果")
}

#[cfg(test)]
async fn solve_batch(
    client: &reqwest::Client,
    provider: &LLMProvider,
    model: &str,
    batch: &Batch,
    pool: &RequestPool,
) -> Result<Vec<AnswerItem>> {
    solve_batch_inner(client, provider, model, batch, pool, false).await
}

/// 按配置分批求解整份卷面。
pub async fn solve(
    provider: &LLMProvider,
    folio: Folio,
    settings: GeneralConfig,
    allow_partial: bool,
) -> Result<Vec<AnswerItem>> {
    let chosen_model = provider
        .chosen_model
        .and_then(|idx| provider.models.get(idx))
        .ok_or_else(|| anyhow::anyhow!("未为提供商 [{}] 选择有效模型", provider.name))?;

    let batches = batch::prepare(folio, settings.batch_size.get() as usize)?;
    let question_count: usize = batches.iter().map(|batch| batch.questions.len()).sum();
    log::debug!(
        "将使用 [{}] 提供商模型 [{}] 进行推理 (题目总数: {}, 分组大小: {}, 最大并发: {})",
        provider.name,
        chosen_model,
        question_count,
        settings.batch_size,
        settings.concurrency
    );

    let client = reqwest::Client::builder()
        .connect_timeout(Duration::from_secs(15))
        .timeout(Duration::from_secs(180))
        .user_agent(concat!("uXueScript/", env!("CARGO_PKG_VERSION")))
        .default_headers(HeaderMap::from_iter([(
            ACCEPT,
            HeaderValue::from_static("application/json"),
        )]))
        .build()?;
    let key_digest = provider
        .api_key
        .as_ref()
        .map(|key| format!("{:x}", md5::compute(key.expose().as_bytes())))
        .unwrap_or_default();
    // 仅按服务商地址和密钥摘要共享并发池，避免运行中修改并发数后分裂出未协同的新池。
    let pool_key = format!("{}\0{}", provider.base_url, key_digest);
    let pool = RequestPool::shared(pool_key, settings.concurrency.get() as usize);
    let mut handles = Vec::new();

    for chunk in batches {
        let client = client.clone();
        let provider = provider.clone();
        let model = chosen_model.to_string();
        let pool = pool.clone();

        handles.push(tokio::spawn(async move {
            solve_batch_inner(&client, &provider, &model, &chunk, &pool, !allow_partial)
                .await
                .with_context(|| {
                    format!(
                        "题号 {}–{} 求解失败，未提交答案",
                        chunk.questions[0].question.data.id,
                        chunk.questions[chunk.questions.len() - 1].question.data.id
                    )
                })
        }));
    }

    let mut all_answers = Vec::with_capacity(question_count);
    let mut failures = Vec::new();
    for handle in handles {
        match handle.await? {
            Ok(answers) => all_answers.extend(answers),
            Err(error) => failures.push(format!("{error:#}")),
        }
    }
    if !failures.is_empty() {
        let message = format!(
            "成功求解 {} 题，失败 {} 批。{}",
            all_answers.len(),
            failures.len(),
            failures.join("；")
        );
        if !allow_partial || all_answers.is_empty() {
            anyhow::bail!(message);
        }
        log::warn!("{message}");
    }

    Ok(all_answers)
}

#[cfg(test)]
#[path = "../../../tests/unit/core/quiz/llm.rs"]
mod tests;

#[cfg(test)]
#[path = "../../../tests/live/core/quiz/llm.rs"]
mod live_tests;
