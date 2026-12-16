mod mapper;
mod payload;
mod typr;

pub mod folio;
pub mod llm;

pub use folio::{Entry, Folio};
use llm::AnswerItem;
use mapper::decrypt;
pub use payload::{Question, QuestionData, QuestionImage};

use crate::config::CONFIG;
use anyhow::Result;

async fn solve_with_provider(folio: Folio, allow_partial: bool) -> Result<Vec<AnswerItem>> {
    let active_id = CONFIG.llm.active_provider.lock().clone();
    let provider = CONFIG
        .llm
        .providers
        .lock()
        .get(&active_id)
        .cloned()
        .ok_or_else(|| anyhow::anyhow!("大模型提供商 [{}] 不存在", active_id))?;
    let general = *CONFIG.general.lock();
    llm::solve(&provider, folio, general, allow_partial).await
}

pub async fn check_model() -> Result<()> {
    let probe = Folio {
        entries: vec![Entry::Question(Question {
            data: QuestionData {
                id: "1".into(),
                kind: "简答题".into(),
                stem: "天空为什么是蓝色的？请用一句话回答。".into(),
                options: Vec::new(),
                blank_count: None,
            },
            images: Vec::new(),
        })],
        ..Default::default()
    };
    solve_with_provider(probe, false).await?;
    Ok(())
}

/// 使用字体哈希字典解密混淆题目，并结合当前全局配置的大语言模型自动生成测验答案。
pub async fn solve(payload: Folio, allow_partial: bool) -> Result<Vec<AnswerItem>> {
    let decrypted = decrypt(payload);
    if decrypted.entries.is_empty() {
        anyhow::bail!("题目解析失败");
    }
    solve_with_provider(decrypted, allow_partial).await
}

#[cfg(test)]
#[path = "../../tests/live/core/quiz.rs"]
mod live_tests;
