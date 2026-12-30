use anyhow::{Context, Result, bail};
use base64::{Engine, engine::general_purpose::STANDARD};
use reqwest::{
    StatusCode, Url,
    header::{CONNECTION, CONTENT_TYPE, HeaderMap, HeaderValue, REFERER},
    redirect::Policy,
};
use std::time::Duration;

use crate::core::url::{Type, classify};

const MAX_IMAGE_BYTES: usize = 5 * 1024 * 1024;
const CHAOXING_REFERER: &str = "https://mooc1-api.chaoxing.com/";
const DOWNLOAD_ATTEMPTS: usize = 3;

fn client_builder() -> reqwest::ClientBuilder {
    reqwest::Client::builder()
        .connect_timeout(Duration::from_secs(10))
        .timeout(Duration::from_secs(30))
        // 超星图片源会频繁重置复用的 keep-alive 连接（os error 10053），禁用空闲连接池避免首包大面积重连。
        .pool_max_idle_per_host(0)
        .default_headers(HeaderMap::from_iter([(
            REFERER,
            HeaderValue::from_static(CHAOXING_REFERER),
        )]))
        .redirect(Policy::custom(|attempt| {
            if attempt.previous().len() >= 5 || classify(attempt.url()) == Type::Unknown {
                attempt.stop()
            } else {
                attempt.follow()
            }
        }))
}

pub(crate) fn client() -> reqwest::Result<reqwest::Client> {
    client_builder().build()
}

fn image_mime(mime: &str) -> &str {
    // 超星图片服务使用 image/jpg，模型接口需要标准的 image/jpeg。
    if mime.eq_ignore_ascii_case("image/jpg") {
        "image/jpeg"
    } else {
        mime
    }
}

fn supported_mime(mime: &str) -> Option<&'static str> {
    match image_mime(mime.trim()).to_ascii_lowercase().as_str() {
        "image/png" => Some("image/png"),
        "image/jpeg" => Some("image/jpeg"),
        "image/gif" => Some("image/gif"),
        "image/webp" => Some("image/webp"),
        _ => None,
    }
}

/// 根据文件头魔数识别真实图片格式。
/// 超星 `/ananas/latex/p/*` 等公式图片常返回重复或错误的 `Content-Type`（如 `application/octet-stream`），
/// 实际正文为 PNG 等标准位图，按魔数判定可避免误拒和 MIME 失配。
fn sniff_mime(bytes: &[u8]) -> Option<&'static str> {
    if bytes.starts_with(b"\x89PNG\r\n\x1a\n") {
        Some("image/png")
    } else if bytes.starts_with(b"\xFF\xD8\xFF") {
        Some("image/jpeg")
    } else if bytes.starts_with(b"GIF87a") || bytes.starts_with(b"GIF89a") {
        Some("image/gif")
    } else if bytes.len() >= 12 && &bytes[..4] == b"RIFF" && &bytes[8..12] == b"WEBP" {
        Some("image/webp")
    } else {
        None
    }
}

fn header_mime(headers: &HeaderMap) -> Option<&'static str> {
    headers
        .get_all(CONTENT_TYPE)
        .iter()
        .filter_map(|value| value.to_str().ok())
        .filter_map(|value| value.split(';').next())
        .find_map(supported_mime)
}

fn first_header_mime(headers: &HeaderMap) -> String {
    headers
        .get(CONTENT_TYPE)
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.split(';').next())
        .map(str::trim)
        .unwrap_or("")
        .to_owned()
}

fn decode_data_url(url: &str) -> Result<(String, Vec<u8>)> {
    if url.len() < 5 || !url[..5].eq_ignore_ascii_case("data:") {
        bail!("无效的 data URL");
    }
    let rest = &url[5..];
    let (meta, payload) = rest.split_once(',').context("data URL 缺少正文分隔符")?;
    if !meta
        .split(';')
        .any(|part| part.trim().eq_ignore_ascii_case("base64"))
    {
        bail!("仅支持 base64 编码的 data 图片");
    }
    let declared = meta.split(';').next().unwrap_or("");
    let cleaned: String = payload.chars().filter(|c| !c.is_whitespace()).collect();
    if cleaned.len() > MAX_IMAGE_BYTES.div_ceil(3) * 4 {
        bail!("图片超过 5 MiB 限制");
    }
    let bytes = STANDARD
        .decode(cleaned)
        .context("data 图片 base64 解码失败")?;
    if bytes.is_empty() {
        bail!("data 图片正文为空");
    }
    if bytes.len() > MAX_IMAGE_BYTES {
        bail!("图片超过 5 MiB 限制");
    }
    let mime = sniff_mime(&bytes)
        .or_else(|| supported_mime(declared))
        .ok_or_else(|| anyhow::anyhow!("不支持的 data 图片格式 {declared}"))?;
    Ok((mime.to_owned(), bytes))
}

fn is_retryable_status(status: StatusCode) -> bool {
    status == StatusCode::TOO_MANY_REQUESTS
        || status == StatusCode::REQUEST_TIMEOUT
        || status.is_server_error()
}

async fn fetch_once(
    client: &reqwest::Client,
    url: &Url,
    close_connection: bool,
) -> Result<(HeaderMap, Vec<u8>), (anyhow::Error, bool)> {
    let mut request = client.get(url.clone());
    if close_connection {
        request = request.header(CONNECTION, "close");
    }
    let mut response = request
        .send()
        .await
        .map_err(|error| (anyhow::Error::from(error), true))?;
    let status = response.status();
    if !status.is_success() {
        return Err((
            anyhow::anyhow!("图片下载失败 ({status}): {url}"),
            is_retryable_status(status),
        ));
    }
    let headers = response.headers().clone();
    let mut bytes = Vec::new();
    while let Some(chunk) = response
        .chunk()
        .await
        .map_err(|error| (anyhow::Error::from(error), true))?
    {
        if bytes.len() + chunk.len() > MAX_IMAGE_BYTES {
            return Err((anyhow::anyhow!("图片超过 5 MiB 限制: {url}"), false));
        }
        bytes.extend_from_slice(&chunk);
    }
    if bytes.is_empty() {
        return Err((anyhow::anyhow!("图片响应正文为空: {url}"), true));
    }
    Ok((headers, bytes))
}

pub(crate) async fn download(client: &reqwest::Client, url: &str) -> Result<(String, Vec<u8>)> {
    if url.len() >= 5 && url[..5].eq_ignore_ascii_case("data:") {
        return decode_data_url(url);
    }
    let parsed = Url::parse(url).context("图片地址无效")?;
    if !matches!(parsed.scheme(), "http" | "https") {
        bail!("不支持的图片协议 {}: {parsed}", parsed.scheme());
    }
    if classify(&parsed) == Type::Unknown {
        bail!("图片地址不属于可信超星域名: {parsed}");
    }

    for attempt in 0..DOWNLOAD_ATTEMPTS {
        if attempt > 0 {
            let delay_ms = if attempt == 1 { 300 } else { 800 };
            tokio::time::sleep(Duration::from_millis(delay_ms)).await;
        }
        // 重试时显式关闭连接复用，避免 Windows/代理下陈旧 keep-alive 连接持续触发 os error 10053。
        match fetch_once(client, &parsed, attempt > 0).await {
            Ok((headers, bytes)) => {
                let mime = sniff_mime(&bytes).or_else(|| header_mime(&headers));
                let Some(mime) = mime else {
                    bail!("不支持的图片格式 {}: {parsed}", first_header_mime(&headers));
                };
                return Ok((mime.to_owned(), bytes));
            }
            Err((error, retryable)) if retryable && attempt + 1 < DOWNLOAD_ATTEMPTS => {
                log::warn!(
                    "图片下载遇到临时错误（第 {}/{} 次），稍后重试: {error}",
                    attempt + 1,
                    DOWNLOAD_ATTEMPTS
                );
            }
            Err((error, _)) => return Err(error),
        }
    }
    unreachable!("最后一次下载尝试直接返回结果")
}

/// 下载图片并生成可直接用于界面的 data URL。
pub(crate) async fn download_data_url(url: &str) -> Result<String> {
    let client = client()?;
    let (mime, bytes) = download(&client, url).await?;
    Ok(format!("data:{mime};base64,{}", STANDARD.encode(bytes)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{Read, Write};

    #[test]
    fn normalizes_chaoxing_jpg_mime() {
        assert_eq!(image_mime("image/jpg"), "image/jpeg");
        assert_eq!(image_mime("image/png"), "image/png");
    }

    #[test]
    fn sniffs_common_image_magic_bytes() {
        assert_eq!(sniff_mime(b"\x89PNG\r\n\x1a\nrest"), Some("image/png"));
        assert_eq!(sniff_mime(b"\xFF\xD8\xFF\xE0rest"), Some("image/jpeg"));
        assert_eq!(sniff_mime(b"GIF89a..."), Some("image/gif"));
        assert_eq!(
            sniff_mime(b"RIFF\x12\x00\x00\x00WEBP..."),
            Some("image/webp")
        );
        assert_eq!(sniff_mime(b"<html>not image</html>"), None);
    }

    #[tokio::test]
    async fn downloads_chaoxing_latex_png_despite_octet_stream_header() {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap();
        let png = b"\x89PNG\r\n\x1a\n\x00\x00\x00\x0DIHDR";
        let server = std::thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            let mut request = [0; 4096];
            let _ = stream.read(&mut request).unwrap();
            let head = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: application/octet-stream\r\nContent-Type: image/jpeg;charset=UTF-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                png.len()
            );
            stream.write_all(head.as_bytes()).unwrap();
            stream.write_all(png).unwrap();
        });
        let client = client_builder()
            .no_proxy()
            .resolve("mooc1.chaoxing.com", address)
            .build()
            .unwrap();
        let (mime, bytes) = download(
            &client,
            &format!(
                "http://mooc1.chaoxing.com:{}/ananas/latex/p/395942",
                address.port()
            ),
        )
        .await
        .unwrap();
        assert_eq!(mime, "image/png");
        assert_eq!(bytes, png);
        server.join().unwrap();
    }

    #[tokio::test]
    async fn retries_transient_connection_reset_before_succeeding() {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap();
        let png = b"\x89PNG\r\n\x1a\n\x00\x00\x00\x0DIHDR";
        let server = std::thread::spawn(move || {
            // 首次连接直接断开模拟 os error 10053，第二次正常返回图片。
            let (first, _) = listener.accept().unwrap();
            drop(first);
            let (mut second, _) = listener.accept().unwrap();
            let mut request = [0; 4096];
            let _ = second.read(&mut request).unwrap();
            let head = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: image/png\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                png.len()
            );
            second.write_all(head.as_bytes()).unwrap();
            second.write_all(png).unwrap();
        });
        let client = client_builder()
            .no_proxy()
            .resolve("p.ananas.chaoxing.com", address)
            .build()
            .unwrap();
        let (mime, bytes) = download(
            &client,
            &format!(
                "http://p.ananas.chaoxing.com:{}/star3/origin/a.png",
                address.port()
            ),
        )
        .await
        .unwrap();
        assert_eq!(mime, "image/png");
        assert_eq!(bytes, png);
        server.join().unwrap();
    }

    #[tokio::test]
    async fn decodes_inline_data_url_image() {
        let client = client().unwrap();
        let png = b"\x89PNG\r\n\x1a\n\x00\x00\x00\x0DIHDR";
        let data_url = format!("DATA:image/png; base64,{}", STANDARD.encode(png));
        let (mime, bytes) = download(&client, &data_url).await.unwrap();
        assert_eq!(mime, "image/png");
        assert_eq!(bytes, png);

        assert!(download(&client, "data:image/png;base64,").await.is_err());
        assert!(download(&client, "ftp://p.cldisk.com/a.png").await.is_err());
    }

    #[tokio::test]
    async fn retries_empty_http_200_body_before_succeeding() {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap();
        let png = b"\x89PNG\r\n\x1a\n\x00\x00\x00\x0DIHDR";
        let server = std::thread::spawn(move || {
            let (mut first, _) = listener.accept().unwrap();
            let mut request = [0; 4096];
            let _ = first.read(&mut request).unwrap();
            first
                .write_all(b"HTTP/1.1 200 OK\r\nContent-Type: image/png\r\nContent-Length: 0\r\nConnection: close\r\n\r\n")
                .unwrap();

            let (mut second, _) = listener.accept().unwrap();
            let _ = second.read(&mut request).unwrap();
            let head = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: image/png\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                png.len()
            );
            second.write_all(head.as_bytes()).unwrap();
            second.write_all(png).unwrap();
        });
        let client = client_builder()
            .no_proxy()
            .resolve("p.cldisk.com", address)
            .build()
            .unwrap();
        let (mime, bytes) = download(
            &client,
            &format!("http://p.cldisk.com:{}/empty-then-ok.png", address.port()),
        )
        .await
        .unwrap();
        assert_eq!(mime, "image/png");
        assert_eq!(bytes, png);
        server.join().unwrap();
    }

    #[tokio::test]
    async fn downloads_trusted_image_with_chaoxing_referer() {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap();
        let server = std::thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            let mut request = [0; 4096];
            let len = stream.read(&mut request).unwrap();
            let request = String::from_utf8_lossy(&request[..len]).to_lowercase();
            assert!(request.contains("referer: https://mooc1-api.chaoxing.com/"));
            stream.write_all(b"HTTP/1.1 200 OK\r\nContent-Type: image/png\r\nContent-Length: 3\r\nConnection: close\r\n\r\npng").unwrap();
        });
        let client = client_builder()
            .no_proxy()
            .resolve("p.cldisk.com", address)
            .build()
            .unwrap();
        let (mime, bytes) = download(
            &client,
            &format!("http://p.cldisk.com:{}/cover.png", address.port()),
        )
        .await
        .unwrap();
        assert_eq!(mime, "image/png");
        assert_eq!(bytes, b"png");
        server.join().unwrap();
    }
}
