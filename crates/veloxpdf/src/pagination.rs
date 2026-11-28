use std::collections::BTreeMap;

use blitz_dom::{BaseDocument, Node, local_name};

use crate::{Budget, Error, PdfOptions, ResourceLimits, Result, options::Geometry};

const EPSILON: f32 = 0.05;

#[derive(Clone, Copy, Debug)]
pub(crate) struct Band {
    pub from: f32,
    pub to: f32,
}
impl Band {
    pub fn height(self) -> f32 {
        self.to - self.from
    }
}

#[derive(Debug)]
pub(crate) struct PageFragment {
    pub body: Band,
    pub header: Option<Band>,
    pub footer: Option<Band>,
}

#[derive(Default)]
struct Table {
    rect: Option<Band>,
    header: Option<Band>,
    footer: Option<Band>,
}

pub(crate) fn paginate(
    doc: &BaseDocument,
    geometry: Geometry,
    options: &PdfOptions,
    limits: &ResourceLimits,
    budget: &Budget,
) -> Result<Vec<PageFragment>> {
    let mut extent = 0.0f32;
    let mut forced = Vec::new();
    let mut protected = Vec::new();
    let mut tables = BTreeMap::<usize, Table>::new();
    let page_height = geometry.content_height;

    for (id, node) in doc.tree().iter() {
        if id % 1024 == 0 {
            budget.check()?;
        }
        if node.layout_parent.get().is_none() && id != doc.root_element().id {
            continue;
        }
        let layout = node.final_layout;
        if !layout.size.height.is_finite() {
            return Err(Error::Limit("non-finite layout geometry"));
        }
        if layout.size.height <= EPSILON {
            continue;
        }
        let y = node.absolute_position(0.0, 0.0).y;
        let band = Band {
            from: y,
            to: y + layout.size.height,
        };
        if !band.to.is_finite() {
            return Err(Error::Limit("non-finite layout geometry"));
        }
        extent = extent.max(band.to);
        let before = directive(node, "veloxpdf-break-before");
        let after = directive(node, "veloxpdf-break-after");
        if before.as_deref().is_some_and(is_forced) {
            forced.push(band.from);
        }
        if after.as_deref().is_some_and(is_forced) {
            forced.push(band.to);
        }
        if matches!(
            directive(node, "veloxpdf-break-inside").as_deref(),
            Some("avoid" | "avoid-page")
        ) || is_tag(node, "tr")
            || is_tag(node, "img")
            || is_tag(node, "svg")
        {
            protect(&mut protected, band, page_height);
        }
        if is_tag(node, "table") {
            tables.entry(id).or_default().rect = Some(band);
        } else if (is_tag(node, "thead") || is_tag(node, "tfoot"))
            && let Some(table) = nearest_table(doc, node)
        {
            let data = tables.entry(table).or_default();
            if is_tag(node, "thead") {
                data.header = Some(band);
            } else {
                data.footer = Some(band);
            }
            protect(&mut protected, band, page_height);
        }
        if let Some(text) = node
            .element_data()
            .and_then(|data| data.inline_layout_data.as_ref())
        {
            let top = y + layout.border.top + layout.padding.top;
            let lines: Vec<_> = text
                .layout
                .lines()
                .map(|line| {
                    let m = line.metrics();
                    Band {
                        from: top + m.min_coord,
                        to: top + m.max_coord,
                    }
                })
                .collect();
            for &line in &lines {
                extent = extent.max(line.to);
                protect(&mut protected, line, page_height);
            }
            if lines.len() >= 2 {
                let orphans = line_count_directive(node, "veloxpdf-orphans").min(lines.len());
                let widows = line_count_directive(node, "veloxpdf-widows").min(lines.len());
                protect(
                    &mut protected,
                    Band {
                        from: lines[0].from,
                        to: lines[orphans - 1].to,
                    },
                    page_height,
                );
                protect(
                    &mut protected,
                    Band {
                        from: lines[lines.len() - widows].from,
                        to: lines[lines.len() - 1].to,
                    },
                    page_height,
                );
            }
        }
    }

    forced.sort_by(f32::total_cmp);
    protected.sort_by(|a, b| a.from.total_cmp(&b.from));
    let mut pages = Vec::new();
    let mut start = 0.0;
    loop {
        budget.check()?;
        if pages.len() >= limits.max_pages {
            return Err(Error::Limit("page count"));
        }
        let active = tables
            .values()
            .filter(|table| {
                table
                    .rect
                    .is_some_and(|table| table.from < start - EPSILON && start < table.to - EPSILON)
            })
            .filter(|table| {
                table
                    .header
                    .is_some_and(|header| header.to <= start + EPSILON)
            })
            .max_by(|a, b| {
                a.rect
                    .map_or(0.0, Band::height)
                    .total_cmp(&b.rect.map_or(0.0, Band::height))
            });
        let header = active
            .and_then(|t| t.header)
            .filter(|h| h.height() <= page_height * 0.35);
        let mut available = page_height - header.map_or(0.0, Band::height);
        let footer = if options.repeat_table_footers {
            tables
                .values()
                .filter_map(|t| Some((t.rect?, t.footer?)))
                .find_map(|(table, footer)| {
                    (table.from <= start + available
                        && footer.from > start + available
                        && table.to > start + available
                        && footer.height() <= available * 0.25)
                        .then_some(footer)
                })
        } else {
            None
        };
        available -= footer.map_or(0.0, Band::height);
        let natural = (start + available).min(extent);
        let next_forced = forced.partition_point(|position| *position <= start + EPSILON);
        let end = forced
            .get(next_forced)
            .copied()
            .filter(|position| *position < natural)
            .unwrap_or_else(|| {
                if natural >= extent {
                    return natural;
                }
                choose_break(start, natural, available, &protected)
            });
        pages.push(PageFragment {
            body: Band {
                from: start,
                to: end,
            },
            header,
            footer,
        });
        if end >= extent - EPSILON {
            break;
        }
        start = end;
    }
    Ok(pages)
}

fn choose_break(start: f32, limit: f32, capacity: f32, protected: &[Band]) -> f32 {
    let mut end = limit;
    let mut cursor = protected.partition_point(|range| range.from < limit - EPSILON);
    while cursor > 0 {
        cursor -= 1;
        let range = protected[cursor];
        if range.from < start + EPSILON {
            break;
        }
        if range.from < end - EPSILON && range.to > end + EPSILON && range.height() <= capacity {
            end = range.from;
        }
    }
    end
}

fn protect(target: &mut Vec<Band>, band: Band, capacity: f32) {
    if band.height() > EPSILON && band.height() <= capacity {
        target.push(band);
    }
}

fn directive(node: &Node, name: &str) -> Option<String> {
    use style_traits::ToCss;
    let style = node.primary_styles()?;
    style
        .custom_properties()
        .inherited
        .get(&style::Atom::from(name))
        .map(|value| value.to_css_string().trim().to_ascii_lowercase())
}

fn line_count_directive(node: &Node, name: &str) -> usize {
    directive(node, name)
        .and_then(|value| value.parse::<usize>().ok())
        .filter(|&n| n > 0)
        .unwrap_or(2)
}

fn is_forced(value: &str) -> bool {
    matches!(
        value,
        "page" | "always" | "left" | "right" | "recto" | "verso"
    )
}

fn is_tag(node: &Node, tag: &str) -> bool {
    node.element_data()
        .is_some_and(|data| data.name.local.as_ref() == tag)
}

fn nearest_table(doc: &BaseDocument, node: &Node) -> Option<usize> {
    let mut parent = node.parent;
    while let Some(node) = parent.and_then(|id| doc.get_node(id)) {
        if node.data.is_element_with_tag_name(&local_name!("table")) {
            return Some(node.id);
        }
        parent = node.parent;
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn avoids_cutting_a_row_and_guarantees_progress() {
        let rows = [
            Band {
                from: 0.0,
                to: 30.0,
            },
            Band {
                from: 30.0,
                to: 60.0,
            },
        ];
        assert_eq!(choose_break(0.0, 45.0, 45.0, &rows), 30.0);
        assert_eq!(choose_break(30.0, 45.0, 15.0, &rows), 45.0);
    }
}
