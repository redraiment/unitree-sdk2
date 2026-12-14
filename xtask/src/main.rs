//! 仓库维护任务入口。
//!
//! 用法：`cargo xtask check` 运行完整检查，`cargo xtask generate-idl [参数]` 重新生成消息绑定。
//! 两个任务都从仓库根目录执行，因此可从任意位置调用。

use std::env;
use std::path::Path;
use std::path::PathBuf;
use std::process::ExitCode;

mod check;
mod generate;

fn main() -> ExitCode {
    let root = repository_root();
    let mut arguments = env::args().skip(1);
    let Some(task) = arguments.next() else {
        return usage();
    };
    match task.as_str() {
        "check" => check::run(&root),
        "generate-idl" => match generate::run(&root, &arguments.collect::<Vec<String>>()) {
            Ok(()) => ExitCode::SUCCESS,
            Err(error) => {
                eprintln!("{error}");
                ExitCode::FAILURE
            }
        },
        _ => usage(),
    }
}

fn usage() -> ExitCode {
    eprintln!("用法：cargo xtask <check|generate-idl> [参数]");
    ExitCode::from(2)
}

/// 由编译期记录的清单目录反推仓库根目录，不依赖调用时的当前目录。
fn repository_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("xtask 位于仓库根目录下一级")
        .to_path_buf()
}
