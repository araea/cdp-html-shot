# API 参考

## 浏览器

| 方法 | 作用 |
| --- | --- |
| `Browser::new()` | 无头、自动查找浏览器 |
| `Browser::new_with_path(path)` | 指定浏览器可执行文件 |
| `Browser::new_with_head()` | 显示窗口（非无头） |
| `Browser::launch_with(LaunchOptions)` | 显式传入启动选项 |
| `Browser::instance()` | 进程级共享实例；结束时调用 `shutdown_global()` |

## 截图

| 方法 | 作用 |
| --- | --- |
| `capture_html(html, selector)` | 截取选择器对应元素，返回 Base64；默认 JPEG |
| `capture_html_with_options(html, selector, opts)` | 用 `CaptureOptions` 控制格式、质量、视口、全页、透明背景、裁剪 |
| `capture_html_hidpi(html, selector, scale)` | 设置 `device_scale_factor` 截图 |

高层 `capture_html*` 方法会复用同一个隐藏页面并串行化访问，避免连续截图反复创建
target。需要并行页面时，直接调用 `new_tab()`。

`CaptureOptions`：

| 方法 | 作用 | 默认值 |
| --- | --- | --- |
| `with_format(ImageFormat)` | 输出格式 | `Jpeg`（可选 `Png` / `WebP`） |
| `with_quality(u8)` | JPEG / WebP 质量，超过 100 截断 | JPEG / WebP 未设时取 90 |
| `with_viewport(Viewport)` | 视口尺寸与设备模拟 | 无 |
| `with_full_page(bool)` | 全页截图 | `false` |
| `with_omit_background(bool)` | PNG 透明背景 | `false` |
| `with_clip(ClipRegion)` | 矩形裁剪 | 无 |

便捷预设：`raw_png()`、`high_quality_jpeg()`（质量 95）、`hidpi()`（缩放 2.0）、`ultra_hidpi()`（缩放 3.0）。`Viewport` 默认宽 800、高 600，`device_scale_factor` 为 1.0，`is_mobile` / `has_touch` / `is_landscape` 均为 `false`。

## 启动选项

| 方法 | 作用 | 默认值 |
| --- | --- | --- |
| `headless(bool)` | 无头模式 | `true` |
| `path(path)` | 指定浏览器可执行文件 | 自动查找 |
| `user_agent(string)` | 覆盖 User-Agent | 浏览器对应版本的桌面 UA（去掉 Headless 标记） |
| `arg(string)` / `args(iter)` | 追加 Chromium 启动参数 | 无 |
| `user_data_root(path)` | 临时 profile 目录 | 系统临时目录 |

调用方提供的 `--disable-features` 会与内置项合并，且排在最后，可覆盖任意内置开关。

## 限制

每次启动在系统临时目录创建独立的 `cdp-shot_*` profile，正常析构时删除，浏览器随宿主进程退出。Windows 只在正常析构时清理目录。

库默认关闭 `OptimizationGuideModelDownloading`，避免一次性 profile 重复下载约 2.8 GB 的端侧优化模型。

Android 默认关闭 GPU 并用 SwiftShader 软件渲染（`--disable-gpu` / `--enable-unsafe-swiftshader`），必要时可用启动参数覆盖。Termux 下可执行 `pkg install chromium`。
