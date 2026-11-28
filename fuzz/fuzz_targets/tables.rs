#![no_main]

use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let mut html =
        String::from("<table style='width:100%'><thead><tr><th>Heading</th></tr></thead><tbody>");
    for row in data.chunks(12).take(32) {
        html.push_str("<tr>");
        for cell in row.chunks_exact(4) {
            let columns = u16::from_le_bytes([cell[0], cell[1]]);
            let rows = u16::from_le_bytes([cell[2], cell[3]]);
            html.push_str(&format!("<td colspan={columns} rowspan={rows}>Value</td>"));
        }
        html.push_str("</tr>");
    }
    html.push_str("</tbody></table>");
    veloxpdf_fuzz::render(&html);
});
