//! 命令菜单示例的共用辅助：后台读取标准输入并按名称或编号选择指令。
//!
//! 上游菜单示例都在 50 Hz 控制循环里同步读取标准输入，读取时会阻塞循环；
//! 这里把读取放到独立线程，循环只做非阻塞轮询，节奏与原意相同。
//! 该模块被多个示例二进制共用，个别函数在单个示例中未使用属正常情况。

#![allow(dead_code)]

use std::sync::mpsc::Receiver;
use std::sync::mpsc::TryRecvError;

pub fn spawn_input() -> Receiver<String> {
    let (sender, receiver) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let stdin = std::io::stdin();
        let mut line = String::new();
        loop {
            line.clear();
            if stdin.read_line(&mut line).is_err() || sender.send(line.trim().to_owned()).is_err() {
                break;
            }
        }
    });
    receiver
}

pub fn poll_input(input: &Receiver<String>) -> Option<String> {
    match input.try_recv() {
        Ok(line) => Some(line),
        Err(TryRecvError::Empty) | Err(TryRecvError::Disconnected) => None,
    }
}

/// 按名称或编号匹配菜单项，返回对应 id。
pub fn find_id(options: &[(&'static str, i32)], line: &str) -> Option<i32> {
    let parsed = line.parse::<i32>().ok();
    options
        .iter()
        .find(|(name, id)| *name == line || parsed == Some(*id))
        .map(|(_, id)| *id)
}

pub fn name_of(options: &[(&'static str, i32)], id: i32) -> &'static str {
    options
        .iter()
        .find(|(_, option)| *option == id)
        .map_or("unknown", |(name, _)| *name)
}

pub fn print_options(options: &[(&str, i32)]) {
    for (name, id) in options {
        println!("{name}, id: {id}");
    }
}
