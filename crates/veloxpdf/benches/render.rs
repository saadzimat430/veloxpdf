use criterion::{BenchmarkId, Criterion, criterion_group, criterion_main};
use std::{hint::black_box, path::Path, sync::Arc};
use veloxpdf::{DirectoryLoader, PdfEngine, PdfOptions};

fn contract(pages: usize) -> String {
    let mut html = String::from("<style>section + section { break-before: page }</style>");
    for page in 1..=pages {
        html.push_str(&format!("<section><h2>Schedule {page}</h2>"));
        for n in 1..=12 {
            html.push_str(&format!("<p>Clause {n}. The parties will retain the supporting records and provide written notice of any material changes.</p>"));
        }
        html.push_str("</section>");
    }
    html
}

fn table(rows: usize) -> String {
    let mut html = String::from(
        "<style>table { width:100%; } td { padding: 2px; }</style><table><thead><tr><th>Account</th><th>Balance</th><th>Currency</th></tr></thead><tbody>",
    );
    for row in 0..rows {
        html.push_str(&format!(
            "<tr><td>Account {row:04}</td><td>{}.38</td><td>EUR</td></tr>",
            row * 93
        ));
    }
    html.push_str("</tbody></table>");
    html
}

fn render(c: &mut Criterion) {
    let fixture_base = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples");
    let loader = DirectoryLoader::new(fixture_base).expect("example assets");
    let engine = PdfEngine::builder()
        .system_fonts(false)
        .resource_loader(Arc::new(loader))
        .register_font(include_bytes!("../../../examples/assets/NotoSansArabic.ttf").to_vec())
        .register_font(
            include_bytes!("../../../examples/assets/VeloxPDFExampleSansSC-Regular.otf").to_vec(),
        )
        .register_font(
            include_bytes!("../../../examples/assets/VeloxPDFExampleSansJP-Regular.otf").to_vec(),
        )
        .build()
        .expect("font context");
    let options = PdfOptions::default();
    let scenarios = [
        ("invoice", table(8)),
        ("contract", contract(10)),
        ("report", contract(100)),
        ("financial-table", table(1500)),
        ("flex", format!("<div style='display:flex;flex-wrap:wrap;gap:12px'>{}</div>", "<section style='width:27%'><strong>Revenue</strong><p>Quarterly adjusted total</p></section>".repeat(36))),
        ("grid", format!("<div style='display:grid;grid-template-columns:repeat(3,1fr);gap:12px'>{}</div>", "<section><strong>Revenue</strong><p>Quarterly adjusted total</p></section>".repeat(36))),
        ("image-heavy", "<figure><img src='assets/revenue.png' width='410' alt='Revenue chart'><figcaption>Monthly revenue</figcaption></figure>".repeat(18)),
        ("multilingual", include_str!("../../../examples/multilingual.html").to_owned()),
    ];
    let mut group = c.benchmark_group("html-to-pdf");
    group.sample_size(10);
    for (name, html) in scenarios {
        group.throughput(criterion::Throughput::Bytes(html.len() as u64));
        group.bench_with_input(BenchmarkId::from_parameter(name), &html, |b, html| {
            b.iter(|| {
                engine
                    .render_html(black_box(html), &options)
                    .expect("benchmark document renders")
            });
        });
    }
    group.finish();
}

criterion_group!(benches, render);
criterion_main!(benches);
