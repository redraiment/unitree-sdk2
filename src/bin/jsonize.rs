//! 对应 `example/jsonize/test_jsonize.cpp`：验证与上游 `Jsonize` 等价的序列化。
//!
//! 上游以 C++ `Jsonize` 在结构体、结构体数组与字符串映射之间往返。
//! Rust 侧由 `serde` 承担同一职责，输出字段名与顺序保持一致。
//!
//! 该示例不访问 DDS，可在任意机器上直接运行：`cargo run --bin jsonize`。

use serde::Deserialize;
use serde::Serialize;
use std::collections::BTreeMap;
use unitree_sdk2::Result;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
struct Test {
    x: i32,
    y: i32,
    z: i32,
}

fn main() -> Result<()> {
    let values = vec![
        Test { x: 1, y: 2, z: 3 },
        Test {
            x: 10,
            y: 20,
            z: 30,
        },
        Test {
            x: 100,
            y: 200,
            z: 300,
        },
    ];

    let text = serde_json::to_string(&values)?;
    println!("s={text}");

    let decoded: Vec<Test> = serde_json::from_str(&text)?;
    for value in &decoded {
        println!("t.x={}, t.y={}, t.z={}", value.x, value.y, value.z);
    }

    let mut map = BTreeMap::new();
    map.insert("abc", "a1b1c1");
    map.insert("xyz", "x1y1z1");
    println!("{}", serde_json::to_string(&map)?);

    Ok(())
}
