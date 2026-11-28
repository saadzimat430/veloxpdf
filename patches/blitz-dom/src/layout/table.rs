use std::{ops::Range, sync::Arc};

use markup5ever::local_name;
use style::Atom;
use style::computed_values::border_collapse::T as BorderCollapse;
use style::computed_values::table_layout::T as TableLayout;
use style::values::computed::table::CaptionSide;
use style::values::specified::box_::{DisplayInside, DisplayOutside};
use taffy::{
    AlignSelf, CompactLength, Dimension, GridPlacement, LayoutPartialTree as _, ResolveOrZero,
    TrackSizingFunction, compute_leaf_layout, style_helpers,
};

use crate::BaseDocument;

use super::resolve_calc_value;

// Taffy grid lines use i16. Its grid implementation also has a dense occupancy map.
const MAX_ROWS: usize = 16_000;
const MAX_COLUMNS: usize = 256;
const MAX_GRID_SLOTS: usize = 2_000_000;

pub struct TableTreeWrapper<'doc> {
    pub(crate) doc: &'doc mut BaseDocument,
    pub(crate) ctx: Arc<TableContext>,
}

#[derive(Debug, Clone)]
pub struct TableContext {
    style: taffy::Style<Atom>,
    items: Vec<TableItem>,
    pub(crate) limits_exceeded: bool,
}

#[derive(Debug, Clone)]
struct TableItem {
    overlay: bool,
    node_id: usize,
    style: taffy::Style<Atom>,
}

#[derive(Default)]
struct TableStructure {
    groups: Vec<RowGroup>,
    columns: Vec<Dimension>,
    top_captions: Vec<usize>,
    bottom_captions: Vec<usize>,
    limits_exceeded: bool,
}

#[derive(Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord)]
enum GroupKind {
    Header,
    #[default]
    Body,
    Footer,
}

#[derive(Default)]
struct RowGroup {
    node_id: Option<usize>,
    kind: GroupKind,
    rows: Vec<usize>,
}

#[derive(Default)]
struct Occupancy {
    // Each column records the exclusive end row of its most recent cell.
    // This is sufficient because placement only advances through the rows.
    occupied_until: Vec<usize>,
    width: usize,
}

impl Occupancy {
    fn place(
        &mut self,
        mut start: usize,
        row: usize,
        colspan: usize,
        rowspan: usize,
    ) -> Option<usize> {
        while start <= MAX_COLUMNS.saturating_sub(colspan) {
            let end = start + colspan;
            if end > MAX_COLUMNS {
                return None;
            }

            // Find the blocking slot furthest to the right, then jump past it.
            let blocked = self
                .occupied_until
                .get(start..end.min(self.occupied_until.len()))
                .and_then(|slots| slots.iter().rposition(|end_row| *end_row > row));
            if let Some(blocked) = blocked {
                start += blocked + 1;
                continue;
            }

            if self.occupied_until.len() < end {
                self.occupied_until.resize(end, 0);
            }
            self.occupied_until[start..end].fill(row + rowspan);
            self.width = self.width.max(end);
            return Some(start);
        }
        None
    }
}

pub(crate) fn build_table_context(
    doc: &mut BaseDocument,
    table_root_node_id: usize,
) -> (TableContext, Vec<usize>) {
    let root = &doc.nodes[table_root_node_id];
    let Some(stylo_styles) = root.primary_styles() else {
        return (
            TableContext {
                style: root.style.clone(),
                items: Vec::new(),
                limits_exceeded: false,
            },
            Vec::new(),
        );
    };

    let mut style = stylo_taffy::to_taffy_style(&stylo_styles);
    style.grid_auto_columns.clear();
    style.grid_auto_rows.clear();
    let inherited = stylo_styles.get_inherited_table();
    if inherited.border_collapse == BorderCollapse::Separate {
        let spacing = &inherited.border_spacing.0;
        style.gap = taffy::Size {
            width: style_helpers::length(spacing.width.px()),
            height: style_helpers::length(spacing.height.px()),
        };
    } else {
        style.gap = taffy::Size::zero();
    }
    let is_fixed = stylo_styles.clone_table_layout() == TableLayout::Fixed
        && style.size.width.tag() != CompactLength::AUTO_TAG;
    drop(stylo_styles);

    let mut structure = TableStructure::default();
    for &child in &root.children {
        collect_table_structure(doc, child, &mut structure);
    }

    let TableStructure {
        mut groups,
        mut columns,
        top_captions,
        bottom_captions,
        mut limits_exceeded,
    } = structure;
    groups.sort_by_key(|group| group.kind);
    let row_count = groups.iter().map(|group| group.rows.len()).sum::<usize>();
    let track_rows = top_captions.len() + row_count + bottom_captions.len();
    if track_rows > MAX_ROWS || limits_exceeded {
        return over_limit(style);
    }

    let explicit_columns = columns.len();
    let mut backgrounds = Vec::new();
    let mut cells = Vec::new();
    let mut row_index = top_captions.len();
    let mut table_width = explicit_columns;
    for group in &groups {
        if group.rows.is_empty() {
            continue;
        }
        if let Some(group_id) = group.node_id {
            backgrounds.push(table_band(doc, group_id, row_index, group.rows.len(), true));
        }
        let mut occupancy = Occupancy::default();
        let group_end = row_index + group.rows.len();
        for &row_id in &group.rows {
            backgrounds.push(table_band(doc, row_id, row_index, 1, true));

            let mut row_cells = Vec::new();
            collect_table_cells(doc, &doc.nodes[row_id].children, &mut row_cells);
            let mut start = 0;
            for cell_id in row_cells {
                let cell = &doc.nodes[cell_id];
                let colspan = positive_span(cell.attr(local_name!("colspan")));
                let remaining = group_end - row_index;
                let rowspan = match nonnegative_integer(cell.attr(local_name!("rowspan"))) {
                    Some(0) => remaining,
                    Some(span) => span.min(remaining),
                    None => 1,
                };

                let Some(column) = occupancy.place(start, row_index, colspan, rowspan) else {
                    limits_exceeded = true;
                    break;
                };
                start = column + colspan;
                if track_rows * occupancy.width.max(table_width) > MAX_GRID_SLOTS {
                    return over_limit(style);
                }
                let mut cell_style = style_for(doc, cell_id);
                let is_first_row = row_index == top_captions.len();
                if (!is_fixed || is_first_row) && (colspan == 1 || is_first_row) {
                    let minimum = if cell_style.size.width.tag() == CompactLength::LENGTH_TAG {
                        let padding = cell_style.padding.resolve_or_zero(None, resolve_calc_value);
                        let border = cell_style.border.resolve_or_zero(None, resolve_calc_value);
                        let insets = padding.left + padding.right + border.left + border.right;
                        let width = cell_style.size.width.value();
                        let border_width = match cell_style.box_sizing {
                            taffy::BoxSizing::ContentBox => width + insets,
                            taffy::BoxSizing::BorderBox => width.max(insets),
                        };
                        style_helpers::length(border_width)
                    } else {
                        cell_style.size.width
                    };
                    columns.resize(start.max(columns.len()), Dimension::auto());
                    for (index, width) in columns.iter_mut().enumerate().take(start).skip(column) {
                        if !is_fixed
                            || index >= explicit_columns
                            || width.tag() == CompactLength::AUTO_TAG
                        {
                            merge_column_width(width, minimum, colspan);
                        }
                    }
                }

                cell_style.grid_column = grid_span(column, colspan);
                cell_style.grid_row = grid_span(row_index, rowspan);
                cell_style.size.width = Dimension::auto();
                cells.push(TableItem {
                    overlay: false,
                    node_id: cell_id,
                    style: cell_style,
                });
            }
            if limits_exceeded {
                return over_limit(style);
            }
            row_index += 1;
        }
        table_width = table_width.max(occupancy.width);
    }

    let track_columns = table_width.max(1);
    if track_rows * track_columns > MAX_GRID_SLOTS {
        return over_limit(style);
    }
    columns.resize(track_columns, Dimension::auto());
    style.grid_template_columns = columns
        .into_iter()
        .map(|width| {
            let track: TrackSizingFunction = if is_fixed {
                if width.tag() == CompactLength::AUTO_TAG {
                    style_helpers::flex(1.0_f32)
                } else {
                    width.into()
                }
            } else {
                style_helpers::minmax(width.into(), style_helpers::auto())
            };
            track.into()
        })
        .collect();
    style.grid_template_rows = vec![style_helpers::auto(); track_rows];

    let captions = top_captions.into_iter().enumerate().chain(
        bottom_captions
            .into_iter()
            .enumerate()
            .map(|(index, id)| (row_index + index, id)),
    );
    for (row, id) in captions {
        backgrounds.push(table_band(doc, id, row, 1, false));
    }

    // Painting traverses these flat layout children in order. Draw row-group and
    // row decorations before cells so an overlapping row cannot hide a span.
    backgrounds.extend(cells);
    let layout_children = backgrounds.iter().map(|item| item.node_id).collect();
    (
        TableContext {
            style,
            items: backgrounds,
            limits_exceeded: false,
        },
        layout_children,
    )
}

fn over_limit(style: taffy::Style<Atom>) -> (TableContext, Vec<usize>) {
    (
        TableContext {
            style,
            items: Vec::new(),
            limits_exceeded: true,
        },
        Vec::new(),
    )
}

fn collect_table_structure(doc: &BaseDocument, id: usize, structure: &mut TableStructure) {
    let node = &doc.nodes[id];
    let Some(display) = node.display_style() else {
        return;
    };
    if display.outside() == DisplayOutside::None {
        return;
    }
    if display.outside() == DisplayOutside::TableCaption {
        let caption_side = node
            .primary_styles()
            .map(|style| style.get_inherited_table().caption_side);
        if caption_side == Some(CaptionSide::Bottom) {
            structure.bottom_captions.push(id);
        } else {
            structure.top_captions.push(id);
        }
        return;
    }

    match display.inside() {
        DisplayInside::Contents => {
            for &child in &node.children {
                collect_table_structure(doc, child, structure);
            }
        }
        DisplayInside::TableHeaderGroup
        | DisplayInside::TableRowGroup
        | DisplayInside::TableFooterGroup => {
            let kind = match display.inside() {
                DisplayInside::TableHeaderGroup => GroupKind::Header,
                DisplayInside::TableFooterGroup => GroupKind::Footer,
                _ => GroupKind::Body,
            };
            let mut rows = Vec::new();
            collect_group_rows(doc, &node.children, &mut rows);
            structure.groups.push(RowGroup {
                node_id: Some(id),
                kind,
                rows,
            });
        }
        DisplayInside::TableRow => {
            if let Some(group) = structure
                .groups
                .last_mut()
                .filter(|group| group.node_id.is_none())
            {
                group.rows.push(id);
            } else {
                structure.groups.push(RowGroup {
                    rows: vec![id],
                    ..RowGroup::default()
                });
            }
        }
        DisplayInside::TableColumnGroup => {
            let width = column_width(doc, id);
            let mut has_columns = false;
            for &child in &node.children {
                if doc.nodes[child]
                    .display_style()
                    .is_some_and(|display| display.inside() == DisplayInside::TableColumn)
                {
                    let own_width = column_width(doc, child);
                    let width = if own_width.tag() == CompactLength::AUTO_TAG {
                        width
                    } else {
                        own_width
                    };
                    add_columns(doc, child, structure, width);
                    has_columns = true;
                }
            }
            if !has_columns {
                add_columns(doc, id, structure, width);
            }
        }
        DisplayInside::TableColumn => add_columns(doc, id, structure, column_width(doc, id)),
        _ => {}
    }
}

fn collect_group_rows(doc: &BaseDocument, children: &[usize], rows: &mut Vec<usize>) {
    for &id in children {
        let Some(display) = doc.nodes[id].display_style() else {
            continue;
        };
        if display.outside() == DisplayOutside::None {
            continue;
        }
        match display.inside() {
            DisplayInside::TableRow => rows.push(id),
            DisplayInside::Contents => collect_group_rows(doc, &doc.nodes[id].children, rows),
            _ => {}
        }
    }
}

fn collect_table_cells(doc: &BaseDocument, children: &[usize], cells: &mut Vec<usize>) {
    for &id in children {
        let Some(display) = doc.nodes[id].display_style() else {
            continue;
        };
        if display.outside() == DisplayOutside::None {
            continue;
        }
        match display.inside() {
            DisplayInside::TableCell => cells.push(id),
            DisplayInside::Contents => collect_table_cells(doc, &doc.nodes[id].children, cells),
            _ => {}
        }
    }
}

fn add_columns(doc: &BaseDocument, id: usize, structure: &mut TableStructure, width: Dimension) {
    let span = positive_span(doc.nodes[id].attr(local_name!("span")));
    if span > MAX_COLUMNS - structure.columns.len() {
        structure.limits_exceeded = true;
        return;
    }
    structure
        .columns
        .resize(structure.columns.len() + span, width);
}

fn column_width(doc: &BaseDocument, id: usize) -> Dimension {
    let width = style_for(doc, id).size.width;
    if width.tag() != CompactLength::AUTO_TAG {
        return width;
    }
    let Some(attr) = doc.nodes[id].attr(local_name!("width")) else {
        return width;
    };
    let attr = attr.trim();
    let (number, percent) = attr
        .strip_suffix('%')
        .map_or((attr, false), |value| (value, true));
    match number.parse::<f32>() {
        Ok(value) if value.is_finite() && value >= 0.0 => {
            if percent {
                style_helpers::percent(value / 100.0)
            } else {
                style_helpers::length(value)
            }
        }
        _ => width,
    }
}

fn merge_column_width(current: &mut Dimension, incoming: Dimension, span: usize) {
    let span = span as f32;
    match incoming.tag() {
        CompactLength::LENGTH_TAG => {
            let minimum = incoming.value() / span;
            if current.tag() == CompactLength::AUTO_TAG
                || (current.tag() == CompactLength::LENGTH_TAG && current.value() < minimum)
            {
                *current = style_helpers::length(minimum);
            }
        }
        CompactLength::PERCENT_TAG => {
            let minimum = incoming.value() / span;
            if current.tag() == CompactLength::AUTO_TAG
                || current.tag() == CompactLength::LENGTH_TAG
                || (current.tag() == CompactLength::PERCENT_TAG && current.value() < minimum)
            {
                *current = style_helpers::percent(minimum);
            }
        }
        _ => {}
    }
}

fn table_band(doc: &BaseDocument, id: usize, row: usize, rows: usize, overlay: bool) -> TableItem {
    let mut style = style_for(doc, id);
    style.grid_column = taffy::Line {
        start: style_helpers::line(1),
        end: style_helpers::line(-1),
    };
    style.grid_row = grid_span(row, rows);
    style.justify_self = Some(AlignSelf::Stretch);
    style.align_self = Some(AlignSelf::Stretch);
    TableItem {
        overlay,
        node_id: id,
        style,
    }
}

fn style_for(doc: &BaseDocument, id: usize) -> taffy::Style<Atom> {
    doc.nodes[id]
        .primary_styles()
        .as_deref()
        .map(stylo_taffy::to_taffy_style)
        .unwrap_or_default()
}

fn grid_span(start: usize, span: usize) -> taffy::Line<GridPlacement<Atom>> {
    taffy::Line {
        start: style_helpers::line((start + 1) as i16),
        end: style_helpers::span(span as u16),
    }
}

fn positive_span(value: Option<&str>) -> usize {
    nonnegative_integer(value).unwrap_or(1).max(1)
}

fn nonnegative_integer(value: Option<&str>) -> Option<usize> {
    let value = value?.trim_start();
    let value = value.strip_prefix('+').unwrap_or(value);
    let digits = value.bytes().take_while(u8::is_ascii_digit);
    if !value.starts_with(|ch: char| ch.is_ascii_digit()) {
        return None;
    }
    Some(digits.fold(0usize, |number, digit| {
        number
            .saturating_mul(10)
            .saturating_add(usize::from(digit - b'0'))
    }))
}

pub struct RangeIter(Range<usize>);

impl Iterator for RangeIter {
    type Item = taffy::NodeId;

    fn next(&mut self) -> Option<Self::Item> {
        self.0.next().map(taffy::NodeId::from)
    }
}

impl taffy::TraversePartialTree for TableTreeWrapper<'_> {
    type ChildIter<'a>
        = RangeIter
    where
        Self: 'a;

    #[inline(always)]
    fn child_ids(&self, _node_id: taffy::NodeId) -> Self::ChildIter<'_> {
        RangeIter(0..self.ctx.items.len())
    }

    #[inline(always)]
    fn child_count(&self, _node_id: taffy::NodeId) -> usize {
        self.ctx.items.len()
    }

    #[inline(always)]
    fn get_child_id(&self, _node_id: taffy::NodeId, index: usize) -> taffy::NodeId {
        index.into()
    }
}
impl taffy::TraverseTree for TableTreeWrapper<'_> {}

impl taffy::LayoutPartialTree for TableTreeWrapper<'_> {
    type CoreContainerStyle<'a>
        = &'a taffy::Style<Atom>
    where
        Self: 'a;

    type CustomIdent = Atom;

    fn get_core_container_style(&self, _node_id: taffy::NodeId) -> &taffy::Style<Atom> {
        &self.ctx.style
    }

    fn resolve_calc_value(&self, calc_ptr: *const (), parent_size: f32) -> f32 {
        resolve_calc_value(calc_ptr, parent_size)
    }

    fn set_unrounded_layout(&mut self, node_id: taffy::NodeId, layout: &taffy::Layout) {
        let node_id = taffy::NodeId::from(self.ctx.items[usize::from(node_id)].node_id);
        self.doc.set_unrounded_layout(node_id, layout)
    }

    fn compute_child_layout(
        &mut self,
        node_id: taffy::NodeId,
        inputs: taffy::tree::LayoutInput,
    ) -> taffy::LayoutOutput {
        let cell = &self.ctx.items[usize::from(node_id)];
        match cell.overlay {
            true => compute_leaf_layout(inputs, &cell.style, resolve_calc_value, |_, _| {
                taffy::Size::ZERO
            }),
            false => {
                let node_id = taffy::NodeId::from(cell.node_id);
                self.doc.compute_child_layout(node_id, inputs)
            }
        }
    }
}

impl taffy::LayoutGridContainer for TableTreeWrapper<'_> {
    type GridContainerStyle<'a>
        = &'a taffy::Style<Atom>
    where
        Self: 'a;

    type GridItemStyle<'a>
        = &'a taffy::Style<Atom>
    where
        Self: 'a;

    fn get_grid_container_style(&self, node_id: taffy::NodeId) -> Self::GridContainerStyle<'_> {
        self.get_core_container_style(node_id)
    }

    fn get_grid_child_style(&self, child_node_id: taffy::NodeId) -> Self::GridItemStyle<'_> {
        &self.ctx.items[usize::from(child_node_id)].style
    }
}
