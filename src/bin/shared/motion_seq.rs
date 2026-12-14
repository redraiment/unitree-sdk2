//! 官方 `motion.seq`（YAML 序列文件）的最小读取器。
//!
//! 只认 `content: JointDisplacement` 这一 `MultiValueSeq` 分量里
//! `- [ 数值, ... ]` 形式的帧行，足够覆盖上游示例自带的 `motion.seq`，
//! 避免为一个示例引入完整 YAML 依赖。

#![allow(dead_code)]

use std::fs;
use std::path::Path;

/// 返回每条轨迹点的关节角度；文件不存在或没有该分量时返回空表。
pub fn load(path: &Path) -> Vec<Vec<f64>> {
    let content = match fs::read_to_string(path) {
        Ok(content) => content,
        Err(error) => {
            eprintln!("读取 {} 失败：{error}", path.display());
            return Vec::new();
        }
    };

    let mut frames = Vec::new();
    let mut in_value_seq = false;
    for line in content.lines() {
        let trimmed = line.trim();
        if let Some(rest) = trimmed.strip_prefix("type:") {
            in_value_seq = rest.contains("MultiValueSeq");
            continue;
        }
        if !in_value_seq || !trimmed.starts_with("- [") {
            continue;
        }
        let values: Vec<f64> = trimmed
            .trim_start_matches("- [")
            .trim_end_matches(']')
            .split(',')
            .filter_map(|item| item.trim().parse().ok())
            .collect();
        if !values.is_empty() {
            frames.push(values);
        }
    }
    frames
}
