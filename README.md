# cdp-html-shot

基于 Chrome DevTools Protocol 的 Rust 库：把 HTML 或网页元素渲染并截图为 PNG、JPEG 或 WebP

[![GitHub](https://img.shields.io/badge/GitHub-araea%2Fcdp--html--shot-181717?logo=github&logoColor=white)](https://github.com/araea/cdp-html-shot)
[![crates.io](https://img.shields.io/crates/v/cdp-html-shot?logo=rust&logoColor=white&color=CC342D)](https://crates.io/crates/cdp-html-shot)
[![docs.rs](https://img.shields.io/docsrs/cdp-html-shot?logo=docs.rs&logoColor=white)](https://docs.rs/cdp-html-shot)

## 安装

```toml
[dependencies]
cdp-html-shot = "0.3"
```

运行时需要 Chrome、Chromium 或 Edge。`Browser::new()` 自动查找，也可用 `CHROME` 环境变量或 `new_with_path()` 指定。

`capture_html*` 会在同一个 `Browser` 内复用隐藏页面。连续出图不会为每张图片重新创建
Chromium target，因此适合卡片、缩略图等串行批量渲染。需要并行导航时，使用
`browser.new_tab()` 为每个任务创建独立页面。

## 使用

```rust
use anyhow::Result;
use base64::Engine;
use cdp_html_shot::Browser;

#[tokio::main]
async fn main() -> Result<()> {
    let browser = Browser::new().await?;
    let encoded = browser.capture_html("<h1 id=\"title\">Hello</h1>", "#title").await?;
    let image = base64::prelude::BASE64_STANDARD.decode(encoded)?;
    std::fs::write("screenshot.jpeg", image)?;
    browser.close_async().await
}
```

截图方法返回 Base64 字符串，调用方负责解码。

离屏性能检查可以运行 `cargo run --release --example bench_reuse`。输出会区分首次暖机
与复用页面后的平均耗时。

[API 与限制](docs/API.md) · [crates.io](https://crates.io/crates/cdp-html-shot) · [docs.rs](https://docs.rs/cdp-html-shot) · [MIT](LICENSE-MIT) / [Apache-2.0](LICENSE-APACHE)
