//! Small off-screen benchmark for the high-level capture path.
//!
//! Run with `cargo run --release --example bench_reuse`.  The first sample
//! includes browser/page warm-up.  Later samples exercise the reusable hidden
//! page and are the steady-state number that callers should budget for.

use anyhow::Result;
use cdp_html_shot::{Browser, CaptureOptions};
use std::time::Instant;

const HTML: &str = r#"<!doctype html><html><head><style>
*{box-sizing:border-box}body{margin:0;width:480px;padding:24px;background:#f7f8fc;color:#171d31;font:16px/1.6 system-ui,sans-serif}
.card{border:1px solid #e3e7f1;border-radius:20px;padding:24px;background:#fff}h1{margin:0 0 8px;font-size:28px}
</style></head><body><main id="card" class="card"><h1>离屏卡片</h1><p>Reusable CDP capture benchmark</p></main></body></html>"#;

#[tokio::main]
async fn main() -> Result<()> {
    let browser = Browser::new().await?;
    let opts = CaptureOptions::raw_png();
    let mut samples = Vec::new();
    for _ in 0..6 {
        let start = Instant::now();
        let image = browser
            .capture_html_with_options(HTML, "#card", opts.clone())
            .await?;
        samples.push((start.elapsed().as_secs_f64() * 1000.0, image.len()));
    }
    let steady = &samples[1..];
    let avg_ms = steady.iter().map(|(ms, _)| ms).sum::<f64>() / steady.len() as f64;
    println!(
        "{{\"warmup_ms\":{:.2},\"steady_avg_ms\":{:.2},\"samples\":{},\"bytes\":{}}}",
        samples[0].0,
        avg_ms,
        samples.len(),
        samples.last().map(|(_, bytes)| *bytes).unwrap_or_default()
    );
    browser.close_async().await?;
    Ok(())
}
