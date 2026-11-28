use blitz_dom::{BaseDocument, DocumentConfig, Node, local_name};
use blitz_html::HtmlDocument;
use blitz_traits::shell::{ColorScheme, Viewport};

fn layout(html: &str) -> BaseDocument {
    let mut doc = HtmlDocument::from_html(
        html,
        DocumentConfig {
            viewport: Some(Viewport::new(500, 800, 1.0, ColorScheme::Light)),
            ..Default::default()
        },
    )
    .into_inner();
    doc.resolve(0.0);
    doc
}

fn id<'a>(doc: &'a BaseDocument, name: &str) -> &'a Node {
    doc.tree()
        .iter()
        .map(|(_, node)| node)
        .find(|node| node.attr(local_name!("id")) == Some(name))
        .unwrap_or_else(|| panic!("missing #{name}"))
}

fn close(first: f32, second: f32) {
    assert!((first - second).abs() < 1.1, "{first} != {second}");
}

#[test]
fn spans_skip_occupied_columns_and_rowspan_zero_stops_at_its_group() {
    let doc = layout(
        r#"<table style="width:300px; border-spacing:0">
        <thead id="head"><tr id="header" style="height:20px"><th colspan=3></thead>
        <tbody id="body"><tr id="first" style="height:24px">
          <td id="pad" rowspan="0"></td><td id="merged" colspan="2"></td>
        <tr id="second" style="height:32px">
          <td id="next"></td><td id="right"></td>
        <tbody id="last"><tr style="height:18px"><td id="new"> </td></tbody>
        </table>"#,
    );
    let layout = |name| id(&doc, name).final_layout;
    assert!(!doc.table_limits_exceeded());
    close(layout("pad").location.x, layout("new").location.x);
    close(layout("merged").location.x, layout("next").location.x);
    assert!(layout("next").location.x > layout("pad").location.x);
    assert!(layout("right").location.x > layout("next").location.x);
    assert!(layout("merged").size.width > layout("next").size.width);
    close(layout("pad").size.height, layout("body").size.height);
    close(layout("header").size.height, layout("head").size.height);
    close(layout("first").location.y, layout("body").location.y);
    close(
        layout("second").location.y + layout("second").size.height,
        layout("last").location.y,
    );

    let pad = id(&doc, "pad");
    assert_eq!(pad.parent, Some(id(&doc, "first").id));
    assert_eq!(
        pad.layout_parent.get(),
        id(&doc, "first").layout_parent.get()
    );
}

#[test]
fn columns_caption_spacing_and_nested_layout_have_geometry() {
    let doc = layout(
        r#"<table id="table" style="width:300px; table-layout:fixed; border-spacing:8px 4px">
        <caption id="caption" style="caption-side:bottom; height:20px"></caption>
        <colgroup><col style="width:30%"><col></colgroup>
        <tbody><tr style="height:40px">
          <td id="left"><div style="display:flex"><div id="flex" style="width:12px;height:8px"></div></div></td>
          <td id="right"><table id="nested" style="width:50px"><tr><td style="height:10px"></td></tr></table></td>
        </tr></tbody></table>"#,
    );
    let layout = |name| id(&doc, name).final_layout;
    assert!(!doc.table_limits_exceeded());
    close(layout("left").size.width, 90.0);
    close(
        layout("right").location.x - layout("left").location.x - layout("left").size.width,
        8.0,
    );
    close(layout("flex").size.width, 12.0);
    close(layout("nested").size.width, 50.0);
    assert!(layout("caption").location.y >= layout("left").location.y + 40.0);
    assert!(layout("table").size.height >= layout("caption").location.y + 20.0);
}

#[test]
fn malformed_and_overlapping_spans_are_bounded() {
    let doc = layout(
        r#"<table style="width:300px; border-spacing:0">
        <tr><td style="height:20px"><td id="middle" rowspan=5><td>
        <tr><td id="overlap" colspan=2 style="height:20px">
        <tr><td id="first" colspan=-42 rowspan=not-an-integer style="height:20px">
        </table>"#,
    );
    assert!(!doc.table_limits_exceeded());
    let middle = id(&doc, "middle").final_layout;
    let overlap = id(&doc, "overlap").final_layout;
    let first = id(&doc, "first").final_layout;
    assert!(overlap.location.x >= middle.location.x + middle.size.width - 1.0);
    assert!(first.location.x < middle.location.x);

    for invalid in [
        r#"<table><tr><td colspan="999999999999999999999999999">oversized</table>"#,
        r#"<table><colgroup span="257"><tr><td>oversized</table>"#,
    ] {
        assert!(layout(invalid).table_limits_exceeded(), "{invalid}");
    }
}

#[test]
fn a_large_table_keeps_the_final_row() {
    let mut html =
        String::from("<style>td{padding:0}</style><table style='width:100px;border-spacing:0'>");
    html.push_str(&"<tr><td style='height:12px'></td><td></td></tr>".repeat(999));
    html.push_str("<tr id='last'><td style='height:12px'></td><td></td></tr></table>");
    let doc = layout(&html);
    assert!(!doc.table_limits_exceeded());
    close(id(&doc, "last").final_layout.location.y, 999.0 * 12.0);
}
