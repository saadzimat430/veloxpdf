use cssparser::{Parser, ParserInput, Token};

use crate::{
    Error, Margins, Orientation, PageSize, ResourceLimits, Result,
    options::{PX_PER_MM, PrintSettings},
};

pub(crate) fn validate_stylesheet(css: &str, limits: &ResourceLimits) -> Result<()> {
    if css.len() > limits.max_stylesheet_bytes {
        return Err(Error::Limit("stylesheet bytes"));
    }
    let mut input = ParserInput::new(css);
    let mut parser = Parser::new(&mut input);
    let mut count = 0;
    validate_tokens(&mut parser, limits, 0, &mut count)
        .map_err(|_| Error::Limit("CSS nesting or token complexity"))
}

fn validate_tokens<'i>(
    parser: &mut Parser<'i, '_>,
    limits: &ResourceLimits,
    depth: usize,
    count: &mut usize,
) -> std::result::Result<(), cssparser::ParseError<'i, ()>> {
    if depth > 48 {
        return Err(parser.new_custom_error(()));
    }
    let mut prelude = 0;
    while let Ok(token) = parser.next().cloned() {
        *count += 1;
        prelude += 1;
        if *count > limits.max_layout_nodes.saturating_mul(32) || prelude > 1024 {
            return Err(parser.new_custom_error(()));
        }
        match token {
            Token::CurlyBracketBlock
            | Token::SquareBracketBlock
            | Token::ParenthesisBlock
            | Token::Function(_) => {
                parser.parse_nested_block(|p| validate_tokens(p, limits, depth + 1, count))?;
                if token == Token::CurlyBracketBlock {
                    prelude = 0;
                }
            }
            Token::Semicolon | Token::Comma => prelude = 0,
            _ => (),
        }
    }
    Ok(())
}

pub(crate) fn page_rules(css: &str, settings: &mut PrintSettings) {
    let mut input = ParserInput::new(css);
    let mut parser = Parser::new(&mut input);
    let mut at_page = false;
    while let Ok(token) = parser.next().cloned() {
        match token {
            Token::AtKeyword(name) => at_page = name.eq_ignore_ascii_case("page"),
            Token::CurlyBracketBlock if at_page => {
                let result: std::result::Result<(), cssparser::ParseError<'_, ()>> = parser
                    .parse_nested_block(|body| {
                        page_declarations(body, settings);
                        Ok(())
                    });
                let _ = result;
                at_page = false;
            }
            _ => at_page = false,
        }
    }
}

fn page_declarations(parser: &mut Parser<'_, '_>, settings: &mut PrintSettings) {
    while !parser.is_exhausted() {
        let _: std::result::Result<(), cssparser::ParseError<'_, ()>> =
            parser.parse_until_after(cssparser::Delimiter::Semicolon, |property| {
                let name = property.expect_ident_cloned()?;
                property.expect_colon()?;
                let name = name.to_ascii_lowercase();
                if name == "size" {
                    let mut dimensions = Vec::new();
                    let mut size = None;
                    let mut orientation = None;
                    while let Ok(token) = property.next().cloned() {
                        match token {
                            Token::Ident(value) => match value.to_ascii_lowercase().as_str() {
                                "a3" => size = Some(PageSize::A3),
                                "a4" => size = Some(PageSize::A4),
                                "a5" => size = Some(PageSize::A5),
                                "letter" => size = Some(PageSize::Letter),
                                "legal" => size = Some(PageSize::Legal),
                                "portrait" => orientation = Some(Orientation::Portrait),
                                "landscape" => orientation = Some(Orientation::Landscape),
                                "auto" => (),
                                _ => return Ok(()),
                            },
                            length => {
                                let Some(mm) = length_mm(length) else {
                                    return Ok(());
                                };
                                dimensions.push(mm);
                            }
                        }
                    }
                    match dimensions.as_slice() {
                        [] => (),
                        [mm] => {
                            size = Some(PageSize::Custom {
                                width_mm: *mm,
                                height_mm: *mm,
                            })
                        }
                        [w, h] => {
                            size = Some(PageSize::Custom {
                                width_mm: *w,
                                height_mm: *h,
                            })
                        }
                        _ => return Ok(()),
                    }
                    settings.size = size;
                    settings.orientation = orientation;
                } else if matches!(
                    name.as_str(),
                    "margin" | "margin-top" | "margin-right" | "margin-bottom" | "margin-left"
                ) {
                    let mut values = Vec::new();
                    while let Ok(token) = property.next().cloned() {
                        let Some(mm) = length_mm(token) else {
                            return Ok(());
                        };
                        values.push(mm);
                    }
                    let mut margins = settings.margins.unwrap_or(Margins::all(15.0));
                    match (name.as_str(), values.as_slice()) {
                        ("margin", [a]) => margins = Margins::all(*a),
                        ("margin", [a, b]) => {
                            margins = Margins {
                                top: *a,
                                right: *b,
                                bottom: *a,
                                left: *b,
                            }
                        }
                        ("margin", [a, b, c]) => {
                            margins = Margins {
                                top: *a,
                                right: *b,
                                bottom: *c,
                                left: *b,
                            }
                        }
                        ("margin", [a, b, c, d]) => {
                            margins = Margins {
                                top: *a,
                                right: *b,
                                bottom: *c,
                                left: *d,
                            }
                        }
                        ("margin-top", [mm]) => margins.top = *mm,
                        ("margin-right", [mm]) => margins.right = *mm,
                        ("margin-bottom", [mm]) => margins.bottom = *mm,
                        ("margin-left", [mm]) => margins.left = *mm,
                        _ => return Ok(()),
                    }
                    settings.margins = Some(margins);
                } else {
                    while property.next().is_ok() {}
                }
                Ok(())
            });
    }
}

fn length_mm(token: Token<'_>) -> Option<f32> {
    let mm = match token {
        Token::Number { value: 0.0, .. } => 0.0,
        Token::Dimension { value, unit, .. } => {
            value
                * match unit.to_ascii_lowercase().as_str() {
                    "px" => 1.0 / PX_PER_MM,
                    "pt" => 25.4 / 72.0,
                    "mm" => 1.0,
                    "cm" => 10.0,
                    "in" => 25.4,
                    _ => return None,
                }
        }
        _ => return None,
    };
    (mm.is_finite() && mm >= 0.0).then_some(mm)
}

/// Map print-only properties absent from Stylo's Servo configuration into the
/// same cascade as ordinary declarations. The page allocator reads the
/// computed custom properties after media queries and specificity resolve.
pub(crate) fn pagination_properties(css: &str, declarations: bool) -> String {
    let mut input = ParserInput::new(css);
    let mut parser = Parser::new(&mut input);
    let mut replacements = Vec::new();
    scan_declarations(&mut parser, declarations, &mut replacements);
    let mut output = String::with_capacity(css.len());
    let mut end = 0;
    for (from, to, name) in replacements {
        output.push_str(&css[end..from]);
        output.push_str(name);
        end = to;
    }
    output.push_str(&css[end..]);
    output
}

fn scan_declarations<'i>(
    parser: &mut Parser<'i, '_>,
    declarations: bool,
    replacements: &mut Vec<(usize, usize, &'static str)>,
) {
    let mut at_start = true;
    loop {
        let from = parser.position();
        let Ok(token) = parser.next_including_whitespace_and_comments().cloned() else {
            break;
        };
        let to = parser.position();
        match token {
            Token::WhiteSpace(_) | Token::Comment(_) => (),
            Token::CurlyBracketBlock => {
                let _: std::result::Result<(), cssparser::ParseError<'_, ()>> = parser
                    .parse_nested_block(|nested| {
                        scan_declarations(nested, true, replacements);
                        Ok(())
                    });
                at_start = true;
            }
            Token::Semicolon => at_start = true,
            Token::Ident(name) if declarations && at_start => {
                at_start = false;
                let mapped = match name.to_ascii_lowercase().as_str() {
                    "break-before" | "page-break-before" => "--veloxpdf-break-before",
                    "break-after" | "page-break-after" => "--veloxpdf-break-after",
                    "break-inside" | "page-break-inside" => "--veloxpdf-break-inside",
                    "orphans" => "--veloxpdf-orphans",
                    "widows" => "--veloxpdf-widows",
                    _ => continue,
                };
                let state = parser.state();
                if parser.expect_colon().is_ok() {
                    replacements.push((from.byte_index(), to.byte_index(), mapped));
                }
                parser.reset(&state);
            }
            _ => at_start = false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn page_rule_units_and_longhand_override() {
        let mut settings = PrintSettings::default();
        page_rules(
            "@page :first { size: A3 } @page { size: letter landscape; margin: 1in 10mm 20pt; margin-left: 25.4mm }",
            &mut settings,
        );
        assert_eq!(settings.size, Some(PageSize::Letter));
        assert_eq!(settings.orientation, Some(Orientation::Landscape));
        let margins = settings.margins.unwrap();
        assert_eq!(margins.left, 25.4);
        assert_eq!(margins.top, 25.4);
        assert_eq!(margins.right, 10.0);
    }
}
