use std::io::Write;
use std::process::{Command, Output, Stdio};

fn render_from_stdin(html: &[u8], args: &[&str]) -> Output {
    let mut process = Command::new(env!("CARGO_BIN_EXE_veloxpdf"))
        .arg("-")
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    process.stdin.take().unwrap().write_all(html).unwrap();
    process.wait_with_output().unwrap()
}

#[test]
fn writes_pdf_bytes_to_stdout() {
    let output = render_from_stdin(
        b"<h1>Native PDF</h1>",
        &[
            "--page-size",
            "Letter",
            "--orientation",
            "landscape",
            "--margin",
            "12mm",
        ],
    );
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(output.stdout.starts_with(b"%PDF-"));
}

#[test]
fn routes_rendering_diagnostics_away_from_pdf_bytes() {
    let html = br#"<p>Native PDF</p><img src="https://example.invalid/image.png">"#;
    let output = render_from_stdin(html, &["--verbose"]);
    assert!(output.status.success());
    assert!(output.stdout.starts_with(b"%PDF-"));
    assert!(String::from_utf8_lossy(&output.stderr).contains("no resource loader configured"));

    let output = render_from_stdin(html, &["--strict"]);
    assert_eq!(output.status.code(), Some(1));
    assert!(output.stdout.is_empty());
    assert!(String::from_utf8_lossy(&output.stderr).contains("strict mode rejected"));
}

#[test]
fn invalid_options_return_usage_error() {
    let output = Command::new(env!("CARGO_BIN_EXE_veloxpdf"))
        .args(["-", "--page-size", "fish"])
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(2));
    assert!(output.stdout.is_empty());
    assert!(String::from_utf8_lossy(&output.stderr).contains("unknown page size"));
}
