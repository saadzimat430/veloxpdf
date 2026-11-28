//! End-to-end engine throughput and tail latency. Set the run count on the CLI.
use std::{
    env, fs,
    hint::black_box,
    io, thread,
    time::{Duration, Instant},
};

use veloxpdf::{DirectoryLoader, PdfEngine, PdfOptions};

fn percentile(ordered: &[Duration], fraction: f64) -> Duration {
    let rank = (ordered.len() as f64 * fraction).ceil() as usize;
    ordered[rank.saturating_sub(1).min(ordered.len() - 1)]
}

fn main() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let path = env::args()
        .nth(1)
        .unwrap_or_else(|| "examples/invoice.html".into());
    let samples: usize = env::args().nth(2).map_or(Ok(40), |v| v.parse())?;
    let workers: usize = env::args().nth(3).map_or(Ok(4), |v| v.parse())?;
    if samples == 0 || workers == 0 {
        return Err(io::Error::new(io::ErrorKind::InvalidInput, "counts must be positive").into());
    }
    let html = fs::read_to_string(&path)?;
    let base = std::path::Path::new(&path)
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or_else(|| ".".as_ref());
    let options = PdfOptions::default();
    let start = Instant::now();
    let engine = PdfEngine::builder()
        .system_fonts(false)
        .resource_loader(std::sync::Arc::new(DirectoryLoader::new(base)?))
        .build()?;
    let pdf_bytes = engine.render_html(&html, &options)?.len();
    let cold = start.elapsed();
    println!(
        "{path} | {pdf_bytes} bytes | initialization and first render {:.3} ms",
        cold.as_secs_f64() * 1_000.0
    );
    for threads in [1, workers] {
        let start = Instant::now();
        let mut times = thread::scope(
            |scope| -> Result<Vec<Duration>, Box<dyn std::error::Error + Send + Sync>> {
                let handles: Vec<_> = (0..threads)
                    .map(|worker| {
                        let (engine, html, options) = (&engine, &html, &options);
                        scope.spawn(move || {
                            let mut times = Vec::new();
                            for _ in (worker..samples).step_by(threads) {
                                let start = Instant::now();
                                black_box(engine.render_html(html, options)?);
                                times.push(start.elapsed());
                            }
                            Ok::<_, veloxpdf::Error>(times)
                        })
                    })
                    .collect();
                let mut times = Vec::with_capacity(samples);
                for handle in handles {
                    times.extend(
                        handle
                            .join()
                            .map_err(|_| io::Error::other("render worker panicked"))??,
                    );
                }
                Ok(times)
            },
        )?;
        let elapsed = start.elapsed();
        times.sort_unstable();
        let average = times.iter().map(Duration::as_secs_f64).sum::<f64>() / samples as f64;
        let milliseconds = |fraction| percentile(&times, fraction).as_secs_f64() * 1_000.0;
        println!(
            "{threads} worker(s), {samples} renders: mean {:.3} ms | p50 {:.3} ms | p95 {:.3} ms | p99 {:.3} ms | {:.2} documents/s",
            average * 1_000.0,
            milliseconds(0.5),
            milliseconds(0.95),
            milliseconds(0.99),
            samples as f64 / elapsed.as_secs_f64()
        );
        if workers == 1 {
            break;
        }
    }
    Ok(())
}
