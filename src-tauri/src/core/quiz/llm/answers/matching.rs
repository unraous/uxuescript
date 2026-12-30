use super::choice::match_label;
use crate::core::quiz::Question;

fn matching_groups(options: &[String]) -> (Vec<String>, Vec<String>) {
    let mut left = Vec::new();
    let mut right = Vec::new();
    for option in options {
        if let Some(rest) = option.strip_prefix("第1组 ") {
            if let Some((label, _)) = rest.split_once(' ')
                && !label.is_empty()
            {
                left.push(label.to_owned());
            }
        } else if let Some(rest) = option.strip_prefix("第2组 ")
            && let Some((label, _)) = rest.split_once(' ')
            && !label.is_empty()
        {
            right.push(label.to_owned());
        }
    }
    (left, right)
}

pub(super) fn check_matching(question: &Question, content: &str) -> Result<String, String> {
    if !question.data.kind.contains("连线") {
        return Ok(content.to_owned());
    }
    let (left_labels, right_labels) = matching_groups(&question.data.options);
    if left_labels.is_empty() || right_labels.is_empty() {
        return Ok(content.to_owned());
    }
    let normalized = content.replace('；', ";").replace('：', ":");
    let pairs: Vec<&str> = normalized
        .split(';')
        .map(str::trim)
        .filter(|pair| !pair.is_empty())
        .collect();
    if pairs.is_empty() {
        return Err(format!(
            "题号 {} 的连线题答案 [{}] 为空或格式无效，应按 编号:字母 以英文分号分隔，第1组可选项为 [{}]，第2组可选项为 [{}]",
            question.data.id,
            content.trim(),
            left_labels.join(", "),
            right_labels.join(", ")
        ));
    }

    let mut seen_left = Vec::with_capacity(pairs.len());
    let mut resolved = Vec::with_capacity(pairs.len());
    for pair in pairs {
        let Some((raw_left, raw_right)) = pair.split_once(':') else {
            return Err(format!(
                "题号 {} 的连线题配对 [{}] 缺少冒号分隔，第1组可选项为 [{}]，第2组可选项为 [{}]",
                question.data.id,
                pair,
                left_labels.join(", "),
                right_labels.join(", ")
            ));
        };
        if raw_right.contains(':') {
            return Err(format!(
                "题号 {} 的连线题配对 [{}] 包含多余冒号",
                question.data.id, pair
            ));
        }
        let Some(matched_left) = match_label(&left_labels, raw_left) else {
            return Err(format!(
                "题号 {} 的连线题左侧标识 [{}] 不在第1组 [{}] 中",
                question.data.id,
                raw_left.trim(),
                left_labels.join(", ")
            ));
        };
        let Some(matched_right) = match_label(&right_labels, raw_right) else {
            return Err(format!(
                "题号 {} 的连线题右侧标识 [{}] 不在第2组 [{}] 中",
                question.data.id,
                raw_right.trim(),
                right_labels.join(", ")
            ));
        };
        if seen_left.iter().any(|item| item == matched_left) {
            return Err(format!(
                "题号 {} 的连线题左侧标识 [{}] 重复出现",
                question.data.id, matched_left
            ));
        }
        seen_left.push(matched_left.clone());
        resolved.push(format!("{matched_left}:{matched_right}"));
    }

    if resolved.len() != left_labels.len() {
        return Err(format!(
            "题号 {} 的连线题需覆盖全部 {} 项第1组条目 [{}]，实际收到 {} 项",
            question.data.id,
            left_labels.len(),
            left_labels.join(", "),
            resolved.len()
        ));
    }
    Ok(resolved.join(";"))
}
