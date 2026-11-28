use std::{sync::Arc, thread, time::Duration};
use veloxpdf::{CancellationToken, Error, PdfEngine, PdfOptions, ResourceLimits};

fn engine() -> PdfEngine {
    PdfEngine::builder()
        .system_fonts(false)
        .build()
        .expect("engine")
}

fn options() -> PdfOptions {
    PdfOptions::builder()
        .compress(false)
        .build()
        .expect("page options")
}

fn page_count(bytes: &[u8], expected: usize) {
    let pdf = String::from_utf8_lossy(bytes);
    let count = format!("/Count {expected}");
    assert!(
        pdf.contains(&count),
        "expected a page tree with {expected} pages"
    );
}

#[test]
fn render_recovers_html_and_uses_vector_embedded_text() {
    let out = engine().render_html_with_diagnostics(
        "<!doctype html><title>Late invoice</title><h1>Invoice &amp; café</h1><p>Échéance <strong>vendredi",
        &options(),
    ).expect("render");
    assert!(out.diagnostics.is_empty(), "{:?}", out.diagnostics);
    assert!(out.pdf.starts_with(b"%PDF-"));
    let pdf = String::from_utf8_lossy(&out.pdf);
    assert!(pdf.contains("/ToUnicode"));
    assert!(pdf.contains("/FontFile2"));
    assert!(pdf.contains("Late invoice"));
    page_count(&out.pdf, 1);
}

#[test]
fn page_size_print_rules_and_forced_breaks_are_applied() {
    let html = r#"
        <style>
          @page { size: A5 landscape; margin: 10mm; }
          @media screen { section { break-before: page; } }
          @media print { section + section { page-break-before: always; } }
        </style>
        <section>One</section><section>Two</section><section>Three</section>
    "#;
    let pdf = engine().render_html(html, &options()).expect("render");
    page_count(&pdf, 3);
}

#[test]
fn long_documents_stop_at_page_limit() {
    let limits = ResourceLimits {
        max_pages: 2,
        ..ResourceLimits::default()
    };
    let engine = PdfEngine::builder().limits(limits).build().expect("engine");
    let html = "<p>A line with enough room to shape.</p>".repeat(120);
    assert!(matches!(
        engine.render_html(&html, &options()),
        Err(Error::Limit("page count"))
    ));
}

#[test]
fn bounded_resources_are_denied_by_default() {
    let html = r#"<link rel=stylesheet href="https://example.com/remote.css">
        <img src="file:///etc/passwd"><p>Safe text</p>"#;
    let output = engine()
        .render_html_with_diagnostics(html, &options())
        .expect("render");
    assert_eq!(output.diagnostics.len(), 2, "{:?}", output.diagnostics);
    assert!(
        output
            .diagnostics
            .iter()
            .all(|e| e.contains("no resource loader configured"))
    );
}

#[test]
fn css_and_dom_limits_fail_with_typed_errors() {
    let limits = ResourceLimits {
        max_depth: 8,
        max_stylesheet_bytes: 200,
        ..ResourceLimits::default()
    };
    let engine = PdfEngine::builder().limits(limits).build().expect("engine");
    let deep = "<div>".repeat(20);
    assert!(matches!(
        engine.render_html(&deep, &options()),
        Err(Error::Limit("DOM depth"))
    ));
    let css = format!("<style>p{{color:red;}}{}</style>", "x".repeat(210));
    assert!(matches!(
        engine.render_html(&css, &options()),
        Err(Error::Limit("stylesheet bytes"))
    ));
}

#[test]
fn cancellation_and_timeout_are_checked_before_work() {
    let token = CancellationToken::default();
    token.cancel();
    assert!(matches!(
        engine().render_html_cancellable("<p>Some text</p>", &options(), Some(&token)),
        Err(Error::Cancelled)
    ));
    let limits = ResourceLimits {
        timeout: Some(Duration::ZERO),
        ..ResourceLimits::default()
    };
    let engine = PdfEngine::builder().limits(limits).build().expect("engine");
    assert!(matches!(
        engine.render_html("<p>Some text</p>", &options()),
        Err(Error::Timeout)
    ));
}

#[test]
fn concurrent_renders_equal_a_sequential_render() {
    let engine = Arc::new(engine());
    let html = "<style>.box{display:flex;gap:1em}.item{width:10em}</style><div class=box><p class=item>One <strong>café</strong><p>Two</div>";
    let expected = engine.render_html(html, &options()).expect("render");
    thread::scope(|scope| {
        let jobs: Vec<_> = (0..4)
            .map(|_| scope.spawn(|| engine.render_html(html, &options()).expect("thread render")))
            .collect();
        for job in jobs {
            assert_eq!(job.join().expect("join"), expected);
        }
    });
}
