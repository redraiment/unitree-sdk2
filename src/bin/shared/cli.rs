//! 高层客户端示例共用的 `--key=value` 解析，对应上游各 `*_loco_client_example.cpp` 的入参约定。
//!
//! 上游把参数收进 `std::map` 后按字典序执行；这里按命令行书写顺序执行，
//! 方便“先站起来、再移动”这类有先后依赖的指令序列。

#![allow(dead_code)]

use std::env;

pub struct Command {
    pub key: String,
    pub value: String,
}

pub fn parse_commands() -> Vec<Command> {
    env::args()
        .skip(1)
        .filter_map(|argument| {
            let key_value = argument.strip_prefix("--")?;
            let (key, value) = match key_value.split_once('=') {
                Some((key, value)) => (key, value.trim_matches('"')),
                None => (key_value, ""),
            };
            Some(Command {
                key: key.to_owned(),
                value: value.to_owned(),
            })
        })
        .collect()
}

pub fn int(command: &Command) -> Option<i32> {
    match command.value.parse() {
        Ok(value) => Some(value),
        Err(_) => invalid(command, "整数"),
    }
}

pub fn float(command: &Command) -> Option<f32> {
    match command.value.parse() {
        Ok(value) => Some(value),
        Err(_) => invalid(command, "浮点数"),
    }
}

pub fn boolean(command: &Command) -> Option<bool> {
    match command.value.as_str() {
        "true" => Some(true),
        "false" => Some(false),
        _ => invalid(command, "true/false"),
    }
}

/// 支持 `0.3,0,0.2` 与 `0.3 0 0.2` 两种写法。
pub fn floats(command: &Command) -> Vec<f32> {
    command
        .value
        .split([',', ' '])
        .filter(|item| !item.is_empty())
        .filter_map(|item| item.parse().ok())
        .collect()
}

pub fn print_usage(example: &str, keys: &[&str]) {
    println!("用法：{example} --<命令>[=参数]，可用命令：");
    for key in keys {
        println!("  --{key}");
    }
}

fn invalid<T>(command: &Command, expected: &str) -> Option<T> {
    eprintln!(
        "invalid argument for [{}]: [{}]，期望 {expected}",
        command.key, command.value
    );
    None
}
