# 序列化与数据格式（serde 生态）

## 概念与用途

serde 提供与格式无关的 `Serialize` / `Deserialize` 派生宏，具体格式由后端 crate 实现。选型维度：人可读性、自描述/schema、速度与体积、`no_std` 支持、流式处理。本机 Rust 1.99.1 stable，示例使用 `edition = "2024"`；2018/2021 迁移要点见 [语言基础](language-basics.md)。依赖版本以 crates.io/docs.rs 当前版本为准，下文版本仅表示 major 线。

| crate | 格式 | 人可读 | 典型场景 |
|---|---|---|---|
| `serde_json` | JSON | 是 | HTTP API、日志、配置 |
| `toml` | TOML | 是 | Cargo 风格配置 |
| `serde_yaml` | YAML | 是 | 运维配置（维护状态待核实） |
| `ron` | RON | 是 | Rust 风格配置、枚举友好 |
| `bincode` | 二进制 | 否 | 紧凑 RPC、内部缓存 |
| `postcard` | 二进制 | 否 | `no_std`、嵌入式消息 |
| `rmp-serde` | MessagePack | 否 | 跨语言紧凑交换 |
| `csv` | CSV | 是 | 表格导入导出 |

## 核心 API/配置

- `#[serde(rename_all = "camelCase")]`：批量改字段名；`rename`、`skip`、`default`、`flatten` 处理兼容与嵌套。
- `#[serde(tag = "type")]` / `untagged` / `adjacently_tagged`：枚举表示方式，JSON 中不要用 `tag` + 新类型变体混搭。
- `serde_json::Value`：动态 JSON；`to_string` / `from_str` / `to_vec` / `from_slice` 为常用入口；流式用 `serde_json::Deserializer::from_reader`。
- `toml::to_string` / `toml::from_str`；TOML 顶层必须是 table。
- `bincode::serde::encode_to_vec` / `decode_from_slice`（bincode 2.x API；1.x 为 `serialize`/`deserialize`，调用前查 docs.rs 确认）。
- `postcard::to_allocvec` / `from_bytes`；`no_std` 时用 `to_slice` + 固定缓冲。

## Cargo.toml 依赖片段

```toml
[dependencies]
serde = { version = "1", features = ["derive"] }
serde_json = "1"
toml = "0.9"          # 版本以 docs.rs 为准
bincode = "1"
postcard = "1"
csv = "1"
ron = "0.8"
rmp-serde = "1"
# serde_yaml = "0.9"  # 归档/维护状态待核实，新项目可评估 serde_yml（待核实）
```

## 可运行示例（含自定义实现）

```rust
use serde::{Deserialize, Serialize, Deserializer, Serializer};
use serde::de::{self, Visitor};
use std::fmt;

#[derive(Debug, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
struct User {
    user_id: u64,
    #[serde(default)]
    tags: Vec<String>,
    kind: UserKind,
}

#[derive(Debug, Serialize, Deserialize, PartialEq)]
#[serde(tag = "type", content = "data")]
enum UserKind {
    Admin { level: u8 },
    Guest,
}

// 自定义序列化：把 u32 写成十六进制字符串
fn serialize_hex<S>(v: &u32, s: S) -> Result<S::Ok, S::Error>
where S: Serializer {
    s.serialize_str(&format!("{v:#x}"))
}

// 自定义反序列化：用 Visitor 校验字符串前缀
fn deserialize_hex<'de, D>(d: D) -> Result<u32, D::Error>
where D: Deserializer<'de> {
    struct HexVisitor;
    impl Visitor<'de> for HexVisitor {
        type Value = u32;
        fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result {
            f.write_str("a hex string like 0xff")
        }
        fn visit_str<E: de::Error>(self, s: &str) -> Result<u32, E> {
            u32::from_str_radix(s.strip_prefix("0x").ok_or_else(|| E::custom("missing 0x"))?, 16)
                .map_err(de::Error::custom)
        }
    }
    d.deserialize_str(HexVisitor)
}

#[derive(Debug, Serialize, Deserialize)]
struct Config {
    #[serde(serialize_with = "serialize_hex", deserialize_with = "deserialize_hex")]
    mask: u32,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let u = User { user_id: 1, tags: vec![], kind: UserKind::Admin { level: 3 } };
    let json = serde_json::to_string(&u)?;
    let back: User = serde_json::from_str(&json)?;
    assert_eq!(u, back);

    let cfg = Config { mask: 255 };
    let text = toml::to_string(&cfg)?;
    let cfg2: Config = toml::from_str(&text)?;
    assert_eq!(cfg.mask, cfg2.mask);

    let bytes = bincode::serialize(&u)?;
    let u2: User = bincode::deserialize(&bytes)?;
    assert_eq!(u, u2);
    println!("{json}");
    Ok(())
}
```

## 常见坑与修复

- `serde_json::from_str` 对未知字段默认忽略；需要严格校验时在结构体上加 `#[serde(deny_unknown_fields)]`。
- `toml` 处理 `None`：Option 字段序列化时会被省略，反序列化需 `#[serde(default)]`。
- `bincode` 无 schema、无自描述：结构体字段顺序/类型变化会静默读错数据；版本化数据用 postcard + 显式版本号，或改用 JSON。
- `serde_yaml` 对 YAML 1.1 的 `yes/no/on/off` 行为可能与预期不同；关键布尔值写成显式 `true/false`。
- `csv` 只适合扁平记录；嵌套结构需先展平。带 BOM 的 CSV 要手动剥离 UTF-8 BOM。
- 浮点 `NaN` 不能被 JSON 表示，序列化会得到 `null`；用 `Option<f64>` 或自定义序列化。

## 与其他方案对比

- `serde_json` vs `bincode/postcard`：前者可调试、可跨语言；后者体积小、快，但无自描述。内部服务间且两端同代码可用二进制。
- `postcard` vs `bincode`：`postcard` 面向 `no_std` 和嵌入式，varint 编码更省空间；`bincode` 固定宽度整数更利于随机访问（细节以文档为准）。
- `ron` vs `toml`：RON 能自然表达枚举与元组，适合 Rust 生态配置；TOML 对非 Rust 用户更友好。
- 手动实现 vs 派生：仅在需要别名、版本兼容或特殊表示时手写 `Serialize`/`Deserialize`，否则派生更少出错。

## 官方文档

- https://serde.rs/
- https://docs.rs/serde / https://docs.rs/serde_json
- https://docs.rs/toml / https://docs.rs/bincode / https://docs.rs/postcard
- https://docs.rs/csv / https://docs.rs/rmp-serde / https://docs.rs/ron
- 相关：[错误处理](error-handling.md)、[高级类型](advanced-types.md)、[代码示例规范](code-examples-guidelines.md)
