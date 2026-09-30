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

截图方法返回 Base64 字符串，调用方负责解码为图像字节。

## API

浏览器实例。

| 方法 | 作用 |
| --- | --- |
| `Browser::new()` | 无头、自动查找浏览器 |
| `Browser::new_with_path(path)` | 指定浏览器可执行文件 |
| `Browser::new_with_head()` | 显示窗口（非无头） |
| `Browser::launch_with(LaunchOptions)` | 显式传入启动选项 |
| `Browser::instance()` | 进程级共享实例；结束时调用 `shutdown_global()` |

截图方法。

| 方法 | 作用 |
| --- | --- |
| `capture_html(html, selector)` | 截取选择器对应元素，返回 Base64；默认 JPEG |
| `capture_html_with_options(html, selector, opts)` | 用 `CaptureOptions` 控制格式、质量、视口、全页、透明背景、裁剪 |
| `capture_html_hidpi(html, selector, scale)` | 设置 `device_scale_factor` 截图 |

`CaptureOptions`。

| 方法 | 作用 | 默认值 |
| --- | --- | --- |
| `with_format(ImageFormat)` | 输出格式 | `Jpeg`（可选 `Png` / `WebP`） |
| `with_quality(u8)` | JPEG / WebP 质量，超过 100 截断 | JPEG / WebP 未设时取 90 |
| `with_viewport(Viewport)` | 视口尺寸与设备模拟 | 无 |
| `with_full_page(bool)` | 全页截图 | `false` |
| `with_omit_background(bool)` | PNG 透明背景 | `false` |
| `with_clip(ClipRegion)` | 矩形裁剪 | 无 |

便捷预设：`raw_png()`、`high_quality_jpeg()`（质量 95）、`hidpi()`（缩放 2.0）、`ultra_hidpi()`（缩放 3.0）。`Viewport` 默认宽 800、高 600，`device_scale_factor` 为 1.0，`is_mobile` / `has_touch` / `is_landscape` 均为 `false`。

`LaunchOptions`。

| 方法 | 作用 | 默认值 |
| --- | --- | --- |
| `headless(bool)` | 无头模式 | `true` |
| `path(path)` | 指定浏览器可执行文件 | 自动查找 |
| `user_agent(string)` | 覆盖 User-Agent | 浏览器对应版本的桌面 UA（去掉 Headless 标记） |
| `arg(string)` / `args(iter)` | 追加 Chromium 启动参数 | 无 |
| `user_data_root(path)` | 临时 profile 目录 | 系统临时目录 |

调用方提供的 `--disable-features` 会与内置项合并，且排在最后，可覆盖任意内置开关。

## 限制 / 风险

运行时依赖 Chrome / Chromium / Edge，需本机已安装或显式指定。

每次启动在系统临时目录创建独立的 `cdp-shot_*` profile，正常析构时删除。Unix 下进程锁清理异常退出的遗留 profile，浏览器随宿主进程退出；Windows 仅在正常析构时清理目录。

库默认关闭 `OptimizationGuideModelDownloading`，避免一次性临时 profile 重复下载约 2.8 GB 的端侧优化模型；调用方提供的 `--disable-features` 与该选项合并，不会重新打开下载。

Android 默认关闭 GPU 并用 SwiftShader 软件渲染（`--disable-gpu` / `--enable-unsafe-swiftshader`），必要时可用启动参数覆盖。

## 必要链接

- [crates.io](https://crates.io/crates/cdp-html-shot)
- [docs.rs 文档](https://docs.rs/cdp-html-shot)
- [MIT](LICENSE-MIT) / [Apache-2.0](LICENSE-APACHE)
