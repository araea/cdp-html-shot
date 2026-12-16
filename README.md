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

运行时需要 Chrome、Chromium 或 Edge。`Browser::new()` 自动查找浏览器，也可用 `CHROME` 环境变量指定，或 `new_with_path()` 传入路径。Termux 下可执行 `pkg install chromium`。

## 快速使用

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

截图方法返回 Base64 字符串，调用方负责解码为图像字节。浏览器启动、截图选项与完整方法见 [API 参考](docs/API.md)。

## 限制 / 风险

每次启动在系统临时目录创建独立的 `cdp-shot_*` profile，正常析构时删除，浏览器随宿主进程退出。Windows 只在正常析构时清理目录。

库默认关闭 `OptimizationGuideModelDownloading`，避免一次性 profile 重复下载约 2.8 GB 的端侧优化模型。调用方提供的 `--disable-features` 与该选项合并，不会重新打开下载。

Android 默认关闭 GPU 并用 SwiftShader 软件渲染（`--disable-gpu` / `--enable-unsafe-swiftshader`），必要时可用启动参数覆盖。

## 链接

- [API 参考](docs/API.md)
- [crates.io](https://crates.io/crates/cdp-html-shot)
- [docs.rs 文档](https://docs.rs/cdp-html-shot)
- [MIT](LICENSE-MIT) / [Apache-2.0](LICENSE-APACHE)
