/// 剥离模型外层包裹的 Markdown 代码块围栏（兼容单行围栏及首行直接输出 JSON 的情况）。
pub(super) fn unwrap_code_fence(content: &str) -> &str {
    let trimmed = content.trim();
    let Some(rest) = trimmed.strip_prefix("```") else {
        return trimmed;
    };
    let Some(body) = rest.strip_suffix("```") else {
        return trimmed;
    };
    let is_lang_tag = |tag: &str| {
        !tag.is_empty()
            && tag
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
    };
    match body.split_once('\n') {
        Some((first_line, tail)) => {
            let tag = first_line.trim();
            if tag.is_empty() || is_lang_tag(tag) {
                tail.trim()
            } else {
                body.trim()
            }
        }
        None => {
            let stripped = body.trim();
            if let Some((first_word, tail)) = stripped.split_once(char::is_whitespace)
                && is_lang_tag(first_word)
            {
                tail.trim()
            } else {
                stripped
            }
        }
    }
}

/// 仅在严格 JSON 解析失败后修复字符串中的非法反斜杠转义（如数学题 explanation 中的 LaTeX `\lim`、`\sin`）。
/// 同时将 `\b`、`\f` 及不接 `\n` 的 `\r` 转义为字面反斜杠，避免 `\beta`、`\frac`、`\right` 变成控制字符。
pub(super) fn repair_invalid_json_escapes(input: &str) -> String {
    let mut out = String::with_capacity(input.len() + 16);
    let mut chars = input.chars().peekable();
    let mut in_string = false;

    while let Some(ch) = chars.next() {
        if !in_string {
            if ch == '"' {
                in_string = true;
            }
            out.push(ch);
            continue;
        }
        if ch == '"' {
            in_string = false;
            out.push(ch);
            continue;
        }
        if ch != '\\' {
            out.push(ch);
            continue;
        }
        match chars.peek().copied() {
            Some('"' | '\\' | '/' | 'n' | 't') => {
                out.push('\\');
                out.push(chars.next().unwrap());
            }
            Some('r') => {
                let _ = chars.next();
                let mut lookahead = chars.clone();
                if lookahead.next() == Some('\\') && lookahead.next() == Some('n') {
                    out.push_str("\\r");
                } else {
                    out.push_str("\\\\r");
                }
            }
            Some('b' | 'f') => {
                out.push_str("\\\\");
                out.push(chars.next().unwrap());
            }
            Some('u') => {
                let mut lookahead = chars.clone();
                let _ = lookahead.next();
                let valid_hex =
                    (0..4).all(|_| lookahead.next().is_some_and(|hex| hex.is_ascii_hexdigit()));
                if valid_hex {
                    out.push('\\');
                } else {
                    out.push_str("\\\\");
                }
                out.push(chars.next().unwrap());
            }
            Some(other) => {
                out.push_str("\\\\");
                out.push(other);
                let _ = chars.next();
            }
            None => out.push('\\'),
        }
    }
    out
}

/// 检测答案正文是否包含意外控制字符（例如未转义 `\beta`/`\frac` 导致的 BS/FF/孤立 CR）。
pub(super) fn has_unexpected_control_chars(text: &str) -> bool {
    text.chars().any(|ch| matches!(ch, '\x08' | '\x0c' | '\r'))
}
