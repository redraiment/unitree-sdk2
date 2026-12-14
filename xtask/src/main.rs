//! 仓库维护任务入口。
//!
//! 用法：`cargo xtask check` 运行完整检查，`cargo xtask generate-idl [参数]` 重新生成消息绑定。
//! 两个任务都会切换到仓库根目录执行，因此可从任意位置调用。

use std::env;
use std::fs;
use std::path::Path;
use std::path::PathBuf;
use std::process::Command;
use std::process::ExitCode;

/// 测试使用的 CycloneDDS 回环配置，避免自动绑定真实机器人网卡。
const LOOPBACK_CONFIG: &str = "tests/fixtures/cyclonedds-loopback.xml";

/// 需要独立编译检查的设备 feature。
const DEVICES: [&str; 12] = [
    "go2", "go2w", "b2", "b2w", "g1", "g1d", "h1", "h2", "h2x", "r1", "a2", "as2",
];

/// 完整检查序列：格式、静态检查、两种 feature 组合的测试与 12 个设备 feature 的编译检查。
const CHECK_STEPS: [&[&str]; 4] = [
    &["fmt", "--all", "--check"],
    &[
        "clippy",
        "--locked",
        "-p",
        "unitree-sdk2",
        "--all-targets",
        "--all-features",
        "--",
        "-D",
        "warnings",
    ],
    &["test", "--locked", "-p", "unitree-sdk2", "--all-features"],
    &[
        "test",
        "--locked",
        "-p",
        "unitree-sdk2",
        "--no-default-features",
    ],
];

fn main() -> ExitCode {
    let root = repository_root();
    let mut arguments = env::args().skip(1);
    let Some(task) = arguments.next() else {
        return usage();
    };
    match task.as_str() {
        "check" => check(&root),
        "generate-idl" => generate_idl(&root, &arguments.collect::<Vec<String>>()),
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

fn check(root: &Path) -> ExitCode {
    let loopback = match fs::read_to_string(root.join(LOOPBACK_CONFIG)) {
        Ok(content) => content,
        Err(error) => {
            eprintln!("无法读取 {LOOPBACK_CONFIG}：{error}");
            return ExitCode::FAILURE;
        }
    };

    for arguments in CHECK_STEPS {
        if !run_cargo(root, &loopback, arguments) {
            return ExitCode::FAILURE;
        }
    }

    for device in DEVICES {
        let arguments = [
            "check",
            "--locked",
            "-p",
            "unitree-sdk2",
            "--no-default-features",
            "--features",
            device,
            "--all-targets",
        ];
        if !run_cargo(root, &loopback, &arguments) {
            return ExitCode::FAILURE;
        }
    }

    println!("全部检查通过");
    ExitCode::SUCCESS
}

fn generate_idl(root: &Path, extra: &[String]) -> ExitCode {
    // 未显式 --cpp 时使用仓库内的 C++ 子模块，缺失应立即提示而不是让解析器报错。
    if !extra.iter().any(|argument| argument.starts_with("--cpp")) {
        let submodule = root.join("providers/unitree_sdk2/include/unitree/idl");
        if !submodule.is_dir() {
            eprintln!("缺少 C++ 子模块：先运行 git submodule update --init --recursive");
            return ExitCode::FAILURE;
        }
    }
    println!("python3 tools/generate_idl.py {}", extra.join(" "));
    let status = Command::new("python3")
        .arg("tools/generate_idl.py")
        .args(extra)
        .current_dir(root)
        .status();
    match status {
        Ok(status) if status.success() => ExitCode::SUCCESS,
        Ok(status) => {
            eprintln!("生成器失败：{status}");
            ExitCode::FAILURE
        }
        Err(error) => {
            eprintln!("无法启动 python3：{error}");
            ExitCode::FAILURE
        }
    }
}

/// 子进程注入回环 `CYCLONEDDS_URI` 并从仓库根目录执行，保证不绑定真实网卡。
fn run_cargo(root: &Path, loopback: &str, arguments: &[&str]) -> bool {
    println!("cargo {}", arguments.join(" "));
    let status = Command::new("cargo")
        .args(arguments)
        .current_dir(root)
        .env("CYCLONEDDS_URI", loopback)
        .status();
    match status {
        Ok(status) if status.success() => true,
        Ok(status) => {
            eprintln!("命令失败：{status}");
            false
        }
        Err(error) => {
            eprintln!("无法启动 cargo：{error}");
            false
        }
    }
}
