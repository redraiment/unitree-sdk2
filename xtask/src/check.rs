//! `check` 任务：格式、静态检查、两种 feature 组合的测试与逐设备 feature 编译检查。

use std::fs;
use std::path::Path;
use std::process::Command;
use std::process::ExitCode;

/// 测试使用的 CycloneDDS 回环配置，避免自动绑定真实机器人网卡。
const LOOPBACK_CONFIG: &str = "tests/fixtures/cyclonedds-loopback.xml";

/// 需要独立编译检查的设备 feature。
const DEVICES: [&str; 12] = [
    "go2", "go2w", "b2", "b2w", "g1", "g1d", "h1", "h2", "h2x", "r1", "a2", "as2",
];

/// 完整检查序列：格式、静态检查与两种 feature 组合的测试。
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

pub(crate) fn run(root: &Path) -> ExitCode {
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
