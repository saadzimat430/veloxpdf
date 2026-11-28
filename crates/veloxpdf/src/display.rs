use std::{collections::HashMap, ops::Range, sync::Arc};

use anyrender::{Glyph, NormalizedCoord, Paint, PaintRef, PaintScene};
use blitz_dom::{BaseDocument, local_name, node::TextBrush};
use blitz_paint::DocumentScene;
use krilla::{
    Document, SerializeSettings,
    action::LinkAction,
    annotation::{LinkAnnotation, Target},
    color::rgb,
    geom::{Path, PathBuilder, Point, Rect, Size, Transform},
    image::Image,
    metadata::Metadata,
    num::NormalizedF32,
    page::PageSettings,
    paint::{
        Fill, FillRule, LinearGradient, Paint as PdfPaint, RadialGradient, SpreadMethod, Stop,
        Stroke,
    },
    surface::Surface,
    text::{Font, GlyphId, KrillaGlyph, TextDirection},
};
use kurbo::{Affine, PathEl, Shape};
use parley::layout::GlyphRun;
use peniko::{BlendMode, Color, FontData, GradientKind, StyleRef};

use crate::{
    Budget, Error, PdfOptions, Result,
    options::{Geometry, PT_PER_PX, PX_PER_MM},
    pagination::{Band, PageFragment},
};

enum Brush {
    Ink(PdfPaint, NormalizedF32),
    Image(Image, Size, Affine),
}

enum Item {
    Path {
        bounds: kurbo::Rect,
        transform: Affine,
        path: Path,
        fill: FillRule,
        stroke: Option<kurbo::Stroke>,
        brush: Brush,
    },
    Text {
        bounds: kurbo::Rect,
        transform: Affine,
        text: String,
        glyphs: Vec<KrillaGlyph>,
        marks: Vec<KrillaGlyph>,
        font: Font,
        size: f32,
        origin: Point,
        color: Color,
        anchor: Option<usize>,
    },
    Layer {
        bounds: kurbo::Rect,
        clip: Option<Path>,
        opacity: NormalizedF32,
        children: Vec<Item>,
    },
}

#[derive(Default)]
struct Layer {
    clip: Option<Path>,
    opacity: Option<NormalizedF32>,
    children: Vec<Item>,
    bounds: Option<kurbo::Rect>,
}

#[derive(Default)]
struct DisplayList {
    stack: Vec<Layer>,
    fonts: HashMap<(u64, u32), Option<Font>>,
    images: HashMap<u64, Image>,
    unsupported_paint: bool,
    missing_glyph: bool,
    missing_font: bool,
}

impl DisplayList {
    fn push(&mut self, bounds: kurbo::Rect, item: Item) {
        if let Some(layer) = self.stack.last_mut() {
            layer.bounds = Some(
                layer
                    .bounds
                    .map_or(bounds, |existing| existing.union(bounds)),
            );
            layer.children.push(item);
        }
    }

    fn brush(&mut self, paint: PaintRef<'_>, transform: Option<Affine>) -> Option<Brush> {
        match paint {
            Paint::Solid(color) => {
                let (paint, alpha) = solid(color);
                (alpha.get() > 0.0).then_some(Brush::Ink(paint, alpha))
            }
            Paint::Gradient(gradient) => {
                let spread = match gradient.extend {
                    peniko::Extend::Pad => SpreadMethod::Pad,
                    peniko::Extend::Repeat => SpreadMethod::Repeat,
                    peniko::Extend::Reflect => SpreadMethod::Reflect,
                };
                let starts: Vec<_> = gradient
                    .stops
                    .0
                    .iter()
                    .map(|stop| {
                        let color = stop.color.to_alpha_color::<peniko::color::Srgb>();
                        let [r, g, b, a] = color.to_rgba8().to_u8_array();
                        Stop {
                            offset: unit(stop.offset),
                            color: rgb::Color::new(r, g, b).into(),
                            opacity: unit(f32::from(a) / 255.0),
                        }
                    })
                    .collect();
                if starts.len() < 2 {
                    return None;
                }
                let transform = self::transform(transform.unwrap_or_default());
                let paint = match gradient.kind {
                    GradientKind::Linear(p) => LinearGradient {
                        x1: p.start.x as f32,
                        y1: p.start.y as f32,
                        x2: p.end.x as f32,
                        y2: p.end.y as f32,
                        transform,
                        spread_method: spread,
                        stops: starts,
                        anti_alias: true,
                    }
                    .into(),
                    GradientKind::Radial(p) => RadialGradient {
                        fx: p.start_center.x as f32,
                        fy: p.start_center.y as f32,
                        fr: p.start_radius,
                        cx: p.end_center.x as f32,
                        cy: p.end_center.y as f32,
                        cr: p.end_radius,
                        transform,
                        spread_method: spread,
                        stops: starts,
                        anti_alias: true,
                    }
                    .into(),
                    _ => {
                        self.unsupported_paint = true;
                        return None;
                    }
                };
                Some(Brush::Ink(paint, NormalizedF32::ONE))
            }
            Paint::Image(image) => {
                let source = image.image;
                let size = Size::from_wh(source.width as f32, source.height as f32)?;
                let id = source.data.id();
                if let Some(cached) = self.images.get(&id) {
                    return Some(Brush::Image(
                        cached.clone(),
                        size,
                        transform.unwrap_or_default(),
                    ));
                }
                let len = (source.width as usize)
                    .checked_mul(source.height as usize)?
                    .checked_mul(4)?;
                if !matches!(source.format, peniko::ImageFormat::Rgba8)
                    || len != source.data.data().len()
                {
                    self.unsupported_paint = true;
                    return None;
                }
                let pdf_image =
                    Image::from_rgba8(source.data.data().to_vec(), source.width, source.height);
                self.images.insert(id, pdf_image.clone());
                Some(Brush::Image(pdf_image, size, transform.unwrap_or_default()))
            }
            Paint::Custom(_) => {
                self.unsupported_paint = true;
                None
            }
        }
    }

    fn path(
        &mut self,
        rule: FillRule,
        stroke: Option<&kurbo::Stroke>,
        transform: Affine,
        paint: PaintRef<'_>,
        brush_transform: Option<Affine>,
        shape: &impl Shape,
    ) {
        let Some(path) = path(shape, Affine::IDENTITY) else {
            return;
        };
        let local = shape.bounding_box();
        let bounds = transform.transform_rect_bbox(match stroke {
            Some(stroke) => local.inflate(stroke.width, stroke.width),
            None => local,
        });
        let Some(brush) = self.brush(paint, brush_transform) else {
            return;
        };
        self.push(
            bounds,
            Item::Path {
                bounds,
                transform,
                path,
                fill: rule,
                stroke: stroke.cloned(),
                brush,
            },
        );
    }

    fn font(&mut self, original: &FontData) -> Option<Font> {
        let key = (original.data.id(), original.index);
        self.fonts
            .entry(key)
            .or_insert_with(|| {
                let face = ttf_parser::Face::parse(original.data.data(), original.index).ok()?;
                if face.permissions() == Some(ttf_parser::Permissions::Restricted)
                    || !face.is_subsetting_allowed()
                    || !face.is_outline_embedding_allowed()
                {
                    return None;
                }
                Font::new(
                    krilla::Data::from(
                        Arc::new(original.data.clone()) as Arc<dyn AsRef<[u8]> + Send + Sync>
                    ),
                    original.index,
                )
            })
            .clone()
    }
}

impl PaintScene for DisplayList {
    fn reset(&mut self) {
        self.stack.clear();
        self.stack.push(Layer::default());
    }

    fn push_layer(
        &mut self,
        _: impl Into<BlendMode>,
        alpha: f32,
        transform: Affine,
        clip: &impl Shape,
    ) {
        self.stack.push(Layer {
            clip: path(clip, transform),
            opacity: Some(unit(alpha)),
            ..Layer::default()
        });
    }

    fn pop_layer(&mut self) {
        if self.stack.len() <= 1 {
            return;
        }
        if let Some(Layer {
            clip,
            opacity,
            children,
            bounds: Some(bounds),
        }) = self.stack.pop()
        {
            self.push(
                bounds,
                Item::Layer {
                    bounds,
                    clip,
                    opacity: opacity.unwrap_or(NormalizedF32::ONE),
                    children,
                },
            );
        }
    }

    fn stroke<'a>(
        &mut self,
        style: &kurbo::Stroke,
        transform: Affine,
        paint: impl Into<PaintRef<'a>>,
        brush_transform: Option<Affine>,
        shape: &impl Shape,
    ) {
        if style.width.is_finite() && style.width > 0.0 {
            self.path(
                FillRule::NonZero,
                Some(style),
                transform,
                paint.into(),
                brush_transform,
                shape,
            );
        }
    }

    fn fill<'a>(
        &mut self,
        rule: peniko::Fill,
        transform: Affine,
        paint: impl Into<PaintRef<'a>>,
        brush_transform: Option<Affine>,
        shape: &impl Shape,
    ) {
        self.path(
            match rule {
                peniko::Fill::NonZero => FillRule::NonZero,
                peniko::Fill::EvenOdd => FillRule::EvenOdd,
            },
            None,
            transform,
            paint.into(),
            brush_transform,
            shape,
        );
    }

    fn draw_glyphs<'a, 's: 'a>(
        &'s mut self,
        _: &'a FontData,
        _: f32,
        _: bool,
        _: &'a [NormalizedCoord],
        _: impl Into<StyleRef<'a>>,
        _: impl Into<PaintRef<'a>>,
        _: f32,
        _: Affine,
        _: Option<Affine>,
        _: impl Iterator<Item = Glyph>,
    ) {
        // HTML glyph runs enter through DocumentScene with their source ranges.
        self.unsupported_paint = true;
    }

    fn draw_box_shadow(&mut self, _: Affine, _: kurbo::Rect, _: Color, _: f64, _: f64) {
        self.unsupported_paint = true;
    }
}

impl DocumentScene for DisplayList {
    fn draw_text_run(
        &mut self,
        glyph_run: &GlyphRun<'_, TextBrush>,
        text: &str,
        glyph_start: usize,
        color: Color,
        transform: Affine,
        skew: Option<Affine>,
    ) {
        let run = glyph_run.run();
        let size = run.font_size();
        if size <= 0.0 || !size.is_finite() || solid(color).1.get() == 0.0 {
            return;
        }
        let Some(font) = self.font(run.font()) else {
            self.missing_font = true;
            return;
        };
        let baseline = glyph_run.baseline();
        let offset = glyph_run.offset();
        let glyph_count = glyph_run.glyphs().count();
        let ranges = run
            .visual_clusters()
            .flat_map(|cluster| {
                let mut text_range = cluster.text_range();
                if cluster.is_ligature_start() {
                    let mut next = cluster.next_logical();
                    while let Some(component) = next.filter(|c| c.is_ligature_continuation()) {
                        text_range.end = text_range.end.max(component.text_range().end);
                        next = component.next_logical();
                    }
                }
                cluster
                    .glyphs()
                    .map(move |glyph| (glyph, text_range.clone()))
            })
            .skip(glyph_start)
            .take(glyph_count);
        let (mut start, mut end) = (usize::MAX, 0);
        let mut glyphs = Vec::with_capacity(glyph_count);
        for (g, range) in ranges {
            if g.id == 0 {
                self.missing_glyph = true;
            }
            start = start.min(range.start);
            end = end.max(range.end);
            glyphs.push(KrillaGlyph::new(
                GlyphId::new(g.id),
                g.advance / size,
                g.x / size,
                g.y / size,
                0.0,
                range,
                None,
            ));
        }
        if glyphs.is_empty() {
            return;
        }
        let origin = Point::from_xy(offset, baseline);
        let local_bounds = kurbo::Rect::new(
            offset.into(),
            (baseline - size).into(),
            (offset + glyph_run.advance()).into(),
            (baseline + size * 0.3).into(),
        );
        let bounds = transform.transform_rect_bbox(local_bounds);
        let transform = skew.map_or(transform, |shear| {
            transform
                * Affine::translate((0.0, baseline.into()))
                * shear
                * Affine::translate((0.0, -f64::from(baseline)))
        });
        let mut marks = Vec::new();
        let original = if let Some(source) = text.get(start..end) {
            for glyph in &mut glyphs {
                glyph.text_range.start -= start;
                glyph.text_range.end -= start;
            }
            detach_marks(&mut glyphs, &mut marks);
            source.to_owned()
        } else {
            for glyph in &mut glyphs {
                glyph.text_range = Range { start: 0, end: 0 };
            }
            String::new()
        };
        self.push(
            bounds,
            Item::Text {
                bounds,
                transform,
                glyphs,
                marks,
                font,
                size,
                origin,
                color,
                text: original,
                anchor: Some(glyph_run.style().brush.id),
            },
        );
    }
}

// PDF extractors often ignore ActualText on multi-glyph clusters. Preserve a
// single Unicode mapping on the advancing glyph when the remaining glyphs
// are zero-width marks, and paint those marks at their shaped positions.
fn detach_marks(glyphs: &mut Vec<KrillaGlyph>, marks: &mut Vec<KrillaGlyph>) {
    let mut pen = 0.0;
    let mut keep = Vec::with_capacity(glyphs.len());
    for cluster in glyphs.chunk_by(|a, b| a.text_range == b.text_range) {
        let detachable =
            cluster.len() > 1 && cluster.iter().filter(|g| g.x_advance != 0.0).count() == 1;
        for glyph in cluster {
            let mut glyph = glyph.clone();
            if detachable && glyph.x_advance == 0.0 {
                glyph.x_offset += pen;
                glyph.text_range = 0..0;
                marks.push(glyph);
            } else {
                pen += glyph.x_advance;
                keep.push(glyph);
            }
        }
    }
    *glyphs = keep;
}

fn path(shape: &impl Shape, transform: Affine) -> Option<Path> {
    let mut builder = PathBuilder::new();
    let f = |point: kurbo::Point| {
        let p = transform * point;
        (p.x as f32, p.y as f32)
    };
    for segment in shape.path_elements(0.1) {
        match segment {
            PathEl::MoveTo(a) => {
                let (x, y) = f(a);
                builder.move_to(x, y);
            }
            PathEl::LineTo(a) => {
                let (x, y) = f(a);
                builder.line_to(x, y);
            }
            PathEl::QuadTo(a, b) => {
                let (x, y) = f(a);
                let (u, v) = f(b);
                builder.quad_to(x, y, u, v);
            }
            PathEl::CurveTo(a, b, c) => {
                let (x, y) = f(a);
                let (u, v) = f(b);
                let (m, n) = f(c);
                builder.cubic_to(x, y, u, v, m, n);
            }
            PathEl::ClosePath => builder.close(),
        }
    }
    builder.finish()
}

fn transform(affine: Affine) -> Transform {
    let [a, b, c, d, e, f] = affine.as_coeffs().map(|v| v as f32);
    Transform::from_row(a, b, c, d, e, f)
}

fn unit(n: f32) -> NormalizedF32 {
    NormalizedF32::new(n.clamp(0.0, 1.0)).unwrap_or(NormalizedF32::ZERO)
}

fn solid(color: Color) -> (PdfPaint, NormalizedF32) {
    let [r, g, b, a] = color.to_rgba8().to_u8_array();
    (rgb::Color::new(r, g, b).into(), unit(f32::from(a) / 255.0))
}

fn intersection(bounds: kurbo::Rect, band: Band) -> bool {
    bounds.y0 < f64::from(band.to) && bounds.y1 > f64::from(band.from)
}

fn replay(
    items: &[Item],
    surface: &mut Surface<'_>,
    band: Band,
    links: &mut Vec<(usize, kurbo::Rect)>,
) {
    for item in items {
        match item {
            Item::Layer {
                bounds,
                clip,
                opacity,
                children,
            } if intersection(*bounds, band) => {
                if let Some(clip) = clip {
                    surface.push_clip_path(clip, &FillRule::NonZero);
                }
                if *opacity != NormalizedF32::ONE {
                    surface.push_opacity(*opacity);
                }
                replay(children, surface, band, links);
                if *opacity != NormalizedF32::ONE {
                    surface.pop();
                }
                if clip.is_some() {
                    surface.pop();
                }
            }
            Item::Path {
                bounds,
                transform: xform,
                path,
                fill,
                stroke,
                brush,
            } if intersection(*bounds, band) => {
                surface.push_transform(&transform(*xform));
                match brush {
                    Brush::Ink(paint, opacity) => {
                        if let Some(style) = stroke {
                            surface.set_fill(None);
                            surface.set_stroke(Some(Stroke {
                                paint: paint.clone(),
                                opacity: *opacity,
                                width: style.width as f32,
                                miter_limit: style.miter_limit as f32,
                                dash: (!style.dash_pattern.is_empty()).then(|| {
                                    krilla::paint::StrokeDash {
                                        array: style
                                            .dash_pattern
                                            .iter()
                                            .map(|value| *value as f32)
                                            .collect(),
                                        offset: style.dash_offset as f32,
                                    }
                                }),
                                line_cap: match style.start_cap {
                                    kurbo::Cap::Butt => krilla::paint::LineCap::Butt,
                                    kurbo::Cap::Square => krilla::paint::LineCap::Square,
                                    kurbo::Cap::Round => krilla::paint::LineCap::Round,
                                },
                                line_join: match style.join {
                                    kurbo::Join::Miter => krilla::paint::LineJoin::Miter,
                                    kurbo::Join::Round => krilla::paint::LineJoin::Round,
                                    kurbo::Join::Bevel => krilla::paint::LineJoin::Bevel,
                                },
                            }));
                        } else {
                            surface.set_stroke(None);
                            surface.set_fill(Some(Fill {
                                paint: paint.clone(),
                                opacity: *opacity,
                                rule: *fill,
                            }));
                        }
                        surface.draw_path(path);
                    }
                    Brush::Image(image, size, xform) => {
                        surface.push_clip_path(path, fill);
                        surface.push_transform(&transform(*xform));
                        surface.draw_image(image.clone(), *size);
                        surface.pop();
                        surface.pop();
                    }
                }
                surface.pop();
            }
            Item::Text {
                bounds,
                transform: xform,
                text,
                glyphs,
                marks,
                font,
                size,
                origin,
                color,
                anchor,
            } if intersection(*bounds, band) => {
                let baseline = (*xform * kurbo::Point::new(origin.x.into(), origin.y.into())).y;
                if baseline < f64::from(band.from) || baseline >= f64::from(band.to) {
                    continue;
                }
                let (paint, opacity) = solid(*color);
                surface.set_stroke(None);
                surface.set_fill(Some(Fill {
                    paint,
                    opacity,
                    rule: FillRule::NonZero,
                }));
                surface.push_transform(&transform(*xform));
                surface.draw_glyphs(*origin, glyphs, font.clone(), text, *size, false);
                if !marks.is_empty() {
                    surface.draw_glyphs(*origin, marks, font.clone(), "", *size, true);
                }
                surface.pop();
                if let Some(anchor) = anchor {
                    links.push((*anchor, *bounds));
                }
            }
            _ => (),
        }
    }
}

pub(crate) fn render(
    doc: &BaseDocument,
    geometry: Geometry,
    options: &PdfOptions,
    fragments: &[PageFragment],
    budget: &Budget,
    diagnostics: &mut Vec<String>,
) -> Result<Vec<u8>> {
    let mut display = DisplayList::default();
    let height = fragments
        .last()
        .map_or(0.0, |last| last.body.to)
        .max(geometry.content_height);
    blitz_paint::paint_scene(
        &mut display,
        doc,
        1.0,
        geometry.content_width.ceil() as u32,
        height.ceil() as u32,
    );
    budget.check()?;
    if display.unsupported_paint {
        diagnostics.push(
            "a paint operation was omitted (unsupported brush, shadow, or SVG drawing)".to_string(),
        );
    }
    if display.missing_glyph {
        diagnostics.push("one or more characters have no glyph in the available fonts".to_string());
    }
    if display.missing_font {
        diagnostics.push("a font could not be embedded".to_string());
    }
    let items = display.stack.pop().unwrap_or_default().children;
    let settings = SerializeSettings {
        compress_content_streams: options.compress,
        ..SerializeSettings::default()
    };
    let mut pdf = Document::new_with(settings);
    let mut metadata = Metadata::new().creator(format!("veloxpdf {}", env!("CARGO_PKG_VERSION")));
    if let Some(title) = options
        .title
        .clone()
        .or_else(|| doc.find_title_node().map(|node| node.text_content()))
    {
        metadata = metadata.title(title);
    }
    if let Some(author) = &options.author {
        metadata = metadata.authors(vec![author.clone()]);
    }
    pdf.set_metadata(metadata);
    let page_settings =
        PageSettings::from_wh(geometry.width * PT_PER_PX, geometry.height * PT_PER_PX)
            .ok_or(Error::Options("invalid PDF media box"))?;
    let header_font = Font::new(crate::builtin_font().into(), 0);
    for (index, fragment) in fragments.iter().enumerate() {
        budget.check()?;
        let mut page = pdf.start_page_with(page_settings.clone());
        let mut surface = page.surface();
        let mut page_links = Vec::new();
        let mut top = geometry.top;
        for band in [fragment.header, Some(fragment.body), fragment.footer]
            .into_iter()
            .flatten()
        {
            if band.height() <= 0.0 {
                continue;
            }
            let clip = kurbo::Rect::from_origin_size(
                (f64::from(geometry.left), f64::from(top)),
                (f64::from(geometry.content_width), f64::from(band.height())),
            );
            if let Some(clip_path) = path(&clip, Affine::scale(f64::from(PT_PER_PX))) {
                surface.push_clip_path(&clip_path, &FillRule::NonZero);
                let offset = Affine::translate((geometry.left.into(), f64::from(top - band.from)));
                let mapping = Affine::scale(PT_PER_PX.into()) * offset;
                surface.push_transform(&transform(mapping));
                let mut links = Vec::new();
                replay(&items, &mut surface, band, &mut links);
                surface.pop();
                surface.pop();
                for (anchor, bounds) in links {
                    if let Some(url) = link_for(doc, anchor) {
                        let bounds = offset.transform_rect_bbox(bounds).intersect(clip);
                        let r = Affine::scale(PT_PER_PX.into()).transform_rect_bbox(bounds);
                        if let Some(rect) =
                            Rect::from_ltrb(r.x0 as f32, r.y0 as f32, r.x1 as f32, r.y1 as f32)
                        {
                            page_links.push(LinkAnnotation::new(
                                rect,
                                Target::Action(LinkAction::new(url).into()),
                            ));
                        }
                    }
                }
            }
            top += band.height();
        }
        if let Some(font) = &header_font {
            for (text, y) in [
                (
                    options.header.as_ref(),
                    geometry.top - options.header_spacing_mm * PX_PER_MM,
                ),
                (
                    options.footer.as_ref(),
                    geometry.top
                        + geometry.content_height
                        + options.footer_spacing_mm * PX_PER_MM
                        + 10.0,
                ),
            ] {
                if let Some(template) = text {
                    let text = template
                        .replace("{page}", &(index + 1).to_string())
                        .replace("{pages}", &fragments.len().to_string());
                    let (paint, opacity) = solid(Color::BLACK);
                    surface.set_fill(Some(Fill {
                        paint,
                        opacity,
                        rule: FillRule::NonZero,
                    }));
                    surface.set_stroke(None);
                    surface.draw_text(
                        Point::from_xy(geometry.left * PT_PER_PX, y * PT_PER_PX),
                        font.clone(),
                        9.0,
                        &text,
                        false,
                        TextDirection::Auto,
                    );
                }
            }
        }
        surface.finish();
        for link in page_links {
            page.add_annotation(link.into());
        }
        page.finish();
    }
    let result = pdf
        .finish()
        .map_err(|error| Error::Pdf(format!("{error:?}")))?;
    budget.check()?;
    Ok(result)
}

fn link_for(doc: &BaseDocument, id: usize) -> Option<String> {
    let mut next = doc.get_node(id);
    while let Some(node) = next {
        if node.data.is_element_with_tag_name(&local_name!("a")) {
            let url = crate::Url::parse(node.attr(local_name!("href"))?).ok()?;
            return matches!(url.scheme(), "http" | "https" | "mailto").then(|| url.to_string());
        }
        next = node.parent.and_then(|id| doc.get_node(id));
    }
    None
}
