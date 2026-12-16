use serde::Deserialize;

#[derive(Deserialize)]
struct OllamaTagsResponse {
    models: Vec<OllamaModelEntry>,
}

#[derive(Deserialize)]
struct OllamaModelEntry {
    model: String,
}

fn tags_url(base_url: &str) -> String {
    format!(
        "{}/tags",
        &base_url[..base_url.rfind('/').unwrap_or(base_url.len())]
    )
}

fn parse_models(body: &str) -> Result<Vec<String>, serde_json::Error> {
    serde_json::from_str::<OllamaTagsResponse>(body)
        .map(|data| data.models.into_iter().map(|model| model.model).collect())
}

/// 从本地 Ollama 服务拉取可用模型列表。
/// 连接失败、响应体读取失败或模型列表解析失败时记录失败阶段并返回空列表。
pub async fn fetch_models(base_url: &str) -> Vec<String> {
    let client = reqwest::Client::new();
    let tags_url = tags_url(base_url);

    let resp = match client.get(&tags_url).send().await {
        Ok(r) => r,
        Err(error) => {
            log::warn!("Ollama 模型列表请求失败: {}", error.without_url());
            return vec![];
        }
    };
    let status = resp.status();
    let body = match resp.text().await {
        Ok(body) => body,
        Err(error) => {
            log::warn!(
                "Ollama 模型列表读取失败 (HTTP {status}): {}",
                error.without_url()
            );
            return vec![];
        }
    };
    match parse_models(&body) {
        Ok(models) => models,
        Err(error) => {
            log::warn!(
                "Ollama 模型列表解析失败 (HTTP {status})，类型 {:?}，行 {}，列 {}",
                error.classify(),
                error.line(),
                error.column()
            );
            vec![]
        }
    }
}

#[cfg(test)]
#[path = "../../../tests/unit/config/llm/ollama.rs"]
mod tests;

#[cfg(test)]
#[path = "../../../tests/live/config/llm/ollama.rs"]
mod live_tests;
