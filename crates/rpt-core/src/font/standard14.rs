//! Standard 14 Type 1 font glyph widths (ISO 32000-1 §9.6.2.2).
//!
//! PDF files are permitted to omit `/Widths` and `/FontDescriptor` for the 14
//! standard Type 1 fonts (Times, Helvetica, Courier, Symbol, ZapfDingbats).
//! Without their standard AFM widths, every glyph would get width 0, causing
//! positive `TJ` kerning adjustments to step the text cursor backwards and
//! scramble both bounding boxes and reading order.

use std::sync::OnceLock;

use crate::detmap::HashMap;

use super::encoding::{glyph_name_to_unicode, SimpleEncoding};
use super::widths::WidthMap;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Standard14 {
    TimesRoman,
    TimesBold,
    TimesItalic,
    TimesBoldItalic,
    Helvetica,
    HelveticaBold,
    HelveticaOblique,
    HelveticaBoldOblique,
    Courier,
    CourierBold,
    CourierOblique,
    CourierBoldOblique,
    Symbol,
    ZapfDingbats,
}

impl Standard14 {
    pub fn from_base_name(raw: &str) -> Option<Self> {
        // Strip optional 6-letter subset tag `ABCDEF+`.
        let name = match raw.split_once('+') {
            Some((prefix, rest))
                if prefix.len() == 6 && prefix.bytes().all(|b| b.is_ascii_uppercase()) =>
            {
                rest
            }
            _ => raw,
        };
        match name {
            "Times-Roman"
            | "Times"
            | "TimesNewRoman"
            | "TimesNewRomanPS"
            | "TimesNewRomanPSMT"
            | "NimbusRoman-Regular"
            | "NimbusRomNo9L-Regu" => Some(Self::TimesRoman),

            "Times-Bold"
            | "TimesNewRoman,Bold"
            | "TimesNewRoman-Bold"
            | "TimesNewRomanPS-Bold"
            | "TimesNewRomanPS-BoldMT"
            | "NimbusRoman-Bold"
            | "NimbusRomNo9L-Medi" => Some(Self::TimesBold),

            "Times-Italic"
            | "TimesNewRoman,Italic"
            | "TimesNewRoman-Italic"
            | "TimesNewRomanPS-Italic"
            | "TimesNewRomanPS-ItalicMT"
            | "NimbusRoman-Italic"
            | "NimbusRomNo9L-ReguItal" => Some(Self::TimesItalic),

            "Times-BoldItalic"
            | "TimesNewRoman,BoldItalic"
            | "TimesNewRoman-BoldItalic"
            | "TimesNewRomanPS-BoldItalic"
            | "TimesNewRomanPS-BoldItalicMT"
            | "NimbusRoman-BoldItalic"
            | "NimbusRomNo9L-MediItal" => Some(Self::TimesBoldItalic),

            "Helvetica"
            | "Arial"
            | "ArialMT"
            | "NimbusSans-Regular"
            | "NimbusSanL-Regu" => Some(Self::Helvetica),

            "Helvetica-Bold"
            | "Arial,Bold"
            | "Arial-Bold"
            | "Arial-BoldMT"
            | "NimbusSans-Bold"
            | "NimbusSanL-Bold" => Some(Self::HelveticaBold),

            "Helvetica-Oblique"
            | "Helvetica-Italic"
            | "Arial,Italic"
            | "Arial-Italic"
            | "Arial-ItalicMT"
            | "NimbusSans-Italic"
            | "NimbusSanL-ReguItal" => Some(Self::HelveticaOblique),

            "Helvetica-BoldOblique"
            | "Helvetica-BoldItalic"
            | "Arial,BoldItalic"
            | "Arial-BoldItalic"
            | "Arial-BoldItalicMT"
            | "NimbusSans-BoldItalic"
            | "NimbusSanL-BoldItal" => Some(Self::HelveticaBoldOblique),

            "Courier"
            | "CourierNew"
            | "CourierNewPSMT"
            | "NimbusMonoPS-Regular"
            | "NimbusMonL-Regu" => Some(Self::Courier),

            "Courier-Bold"
            | "CourierNew,Bold"
            | "CourierNew-Bold"
            | "CourierNewPS-BoldMT"
            | "NimbusMonoPS-Bold"
            | "NimbusMonL-Bold" => Some(Self::CourierBold),

            "Courier-Oblique"
            | "Courier-Italic"
            | "CourierNew,Italic"
            | "CourierNew-Italic"
            | "CourierNewPS-ItalicMT"
            | "NimbusMonoPS-Italic"
            | "NimbusMonL-ReguObli" => Some(Self::CourierOblique),

            "Courier-BoldOblique"
            | "Courier-BoldItalic"
            | "CourierNew,BoldItalic"
            | "CourierNew-BoldItalic"
            | "CourierNewPS-BoldItalicMT"
            | "NimbusMonoPS-BoldItalic"
            | "NimbusMonL-BoldObli" => Some(Self::CourierBoldOblique),

            "Symbol" | "StandardSymbolsPS" => Some(Self::Symbol),
            "ZapfDingbats" | "D050000L" => Some(Self::ZapfDingbats),
            _ => None,
        }
    }

    fn latin_column(self) -> Option<usize> {
        match self {
            Self::TimesRoman => Some(0),
            Self::TimesBold => Some(1),
            Self::TimesItalic => Some(2),
            Self::TimesBoldItalic => Some(3),
            Self::Helvetica => Some(4),
            Self::HelveticaBold => Some(5),
            Self::HelveticaOblique => Some(6),
            Self::HelveticaBoldOblique => Some(7),
            _ => None,
        }
    }
}

struct SymbolTable {
    by_code: [u16; 256],
    by_name: HashMap<String, u16>,
    by_unicode: HashMap<String, u16>,
}

struct Standard14Tables {
    latin_by_name: HashMap<String, [u16; 8]>,
    latin_by_unicode: HashMap<String, [u16; 8]>,
    symbol: SymbolTable,
    zapf: SymbolTable,
}

fn tables() -> &'static Standard14Tables {
    static TABLES: OnceLock<Standard14Tables> = OnceLock::new();
    TABLES.get_or_init(|| {
        let mut latin_by_name: HashMap<String, [u16; 8]> = HashMap::default();
        let mut latin_by_unicode: HashMap<String, [u16; 8]> = HashMap::default();
        let mut symbol = SymbolTable {
            by_code: [0; 256],
            by_name: HashMap::default(),
            by_unicode: HashMap::default(),
        };
        let mut zapf = SymbolTable {
            by_code: [0; 256],
            by_name: HashMap::default(),
            by_unicode: HashMap::default(),
        };
        enum Section {
            None,
            Latin,
            Symbol,
            Zapf,
        }
        let mut section = Section::None;
        for line in include_str!("../../data/standard14_widths.txt").lines() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            match line {
                "[latin]" => {
                    section = Section::Latin;
                    continue;
                }
                "[symbol]" => {
                    section = Section::Symbol;
                    continue;
                }
                "[zapfdingbats]" => {
                    section = Section::Zapf;
                    continue;
                }
                _ => {}
            }
            match section {
                Section::Latin => {
                    let mut parts = line.split_whitespace();
                    let Some(name) = parts.next() else { continue };
                    let mut ws = [0u16; 8];
                    let mut ok = true;
                    for slot in &mut ws {
                        if let Some(v) = parts.next().and_then(|s| s.parse::<u16>().ok()) {
                            *slot = v;
                        } else {
                            ok = false;
                            break;
                        }
                    }
                    if !ok {
                        continue;
                    }
                    if let Some(u) = glyph_name_to_unicode(name) {
                        latin_by_unicode.entry(u).or_insert(ws);
                    }
                    latin_by_name.insert(name.to_string(), ws);
                }
                Section::Symbol | Section::Zapf => {
                    let mut parts = line.split_whitespace();
                    let Some(code_s) = parts.next() else { continue };
                    let Some(name) = parts.next() else { continue };
                    let Some(wx) = parts.next().and_then(|s| s.parse::<u16>().ok()) else {
                        continue;
                    };
                    let target = match section {
                        Section::Symbol => &mut symbol,
                        _ => &mut zapf,
                    };
                    if let Ok(code) = code_s.parse::<i32>() {
                        if (0..=255).contains(&code) {
                            target.by_code[code as usize] = wx;
                        }
                    }
                    if let Some(u) = glyph_name_to_unicode(name) {
                        target.by_unicode.entry(u).or_insert(wx);
                    }
                    target.by_name.insert(name.to_string(), wx);
                }
                Section::None => {}
            }
        }
        Standard14Tables {
            latin_by_name,
            latin_by_unicode,
            symbol,
            zapf,
        }
    })
}

/// Build a `WidthMap` for a Standard 14 font whose PDF dictionary omitted `/Widths`.
pub fn widths_for(
    base_name: &str,
    simple: &SimpleEncoding,
    differences_names: &HashMap<u32, String>,
    missing_width: f32,
) -> Option<WidthMap> {
    let font = Standard14::from_base_name(base_name)?;
    match font {
        Standard14::Courier
        | Standard14::CourierBold
        | Standard14::CourierOblique
        | Standard14::CourierBoldOblique => return Some(WidthMap::constant(600.0)),
        _ => {}
    }

    let tbl = tables();
    let mut values = Vec::with_capacity(256);
    if let Some(col) = font.latin_column() {
        for code in 0u32..=255 {
            let width = differences_names
                .get(&code)
                .and_then(|name| tbl.latin_by_name.get(name))
                .map(|ws| ws[col])
                .filter(|&w| w > 0)
                .or_else(|| {
                    simple
                        .map(code as u8)
                        .and_then(|u| tbl.latin_by_unicode.get(&u))
                        .map(|ws| ws[col])
                        .filter(|&w| w > 0)
                });
            values.push(width.map(|w| w as f32).unwrap_or(missing_width));
        }
    } else {
        let sym = match font {
            Standard14::Symbol => &tbl.symbol,
            _ => &tbl.zapf,
        };
        for code in 0u32..=255 {
            let width = differences_names
                .get(&code)
                .and_then(|name| sym.by_name.get(name).copied())
                .filter(|&w| w > 0)
                .or_else(|| {
                    let w = sym.by_code[code as usize];
                    (w > 0).then_some(w)
                })
                .or_else(|| {
                    simple
                        .map(code as u8)
                        .and_then(|u| sym.by_unicode.get(&u).copied())
                        .filter(|&w| w > 0)
                });
            values.push(width.map(|w| w as f32).unwrap_or(missing_width));
        }
    }
    Some(WidthMap::from_simple(0, &values, missing_width))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::font::encoding::BaseEncoding;

    #[test]
    fn standard14_times_and_differences_widths() {
        let mut enc = SimpleEncoding::from_base(BaseEncoding::Standard);
        enc.apply_difference(2, "fi");
        enc.apply_difference(3, "fl");
        let mut diffs = HashMap::default();
        diffs.insert(2u32, "fi".to_string());
        diffs.insert(3u32, "fl".to_string());

        let tr = widths_for("Times-Roman", &enc, &diffs, 0.0).expect("Times-Roman");
        assert_eq!(tr.get(b'A' as u32), 722.0);
        assert_eq!(tr.get(b'a' as u32), 444.0);
        assert_eq!(tr.get(b' ' as u32), 250.0);
        assert_eq!(tr.get(2), 556.0); // fi
        assert_eq!(tr.get(3), 556.0); // fl

        let tb = widths_for("Times-Bold", &enc, &diffs, 0.0).expect("Times-Bold");
        assert_eq!(tb.get(b'N' as u32), 722.0);
        assert_eq!(tb.get(b'e' as u32), 444.0);

        let cr = widths_for("Courier", &enc, &diffs, 0.0).expect("Courier");
        assert_eq!(cr.get(b'i' as u32), 600.0);
        assert_eq!(cr.get(b'W' as u32), 600.0);

        assert!(widths_for("CMR10", &enc, &diffs, 0.0).is_none());
    }
    #[test]
    fn standard14_aliases_and_symbol_fonts() {
        let enc = SimpleEncoding::from_base(BaseEncoding::WinAnsi);
        let diffs = HashMap::default();
        assert_eq!(
            Standard14::from_base_name("ABCDEF+Times-Roman"),
            Some(Standard14::TimesRoman)
        );
        assert_eq!(
            Standard14::from_base_name("TimesNewRomanPSMT"),
            Some(Standard14::TimesRoman)
        );
        assert_eq!(
            Standard14::from_base_name("ArialMT"),
            Some(Standard14::Helvetica)
        );
        assert_eq!(
            Standard14::from_base_name("CourierNewPS-BoldMT"),
            Some(Standard14::CourierBold)
        );

        let helv = widths_for("Helvetica", &enc, &diffs, 0.0).expect("Helvetica");
        assert_eq!(helv.get(b'A' as u32), 667.0);
        assert_eq!(helv.get(b' ' as u32), 278.0);

        let sym = widths_for("Symbol", &SimpleEncoding::from_base(BaseEncoding::Symbol), &diffs, 0.0)
            .expect("Symbol");
        assert!(sym.get(0x61) > 0.0); // alpha

        let zd = widths_for("ZapfDingbats", &enc, &diffs, 0.0).expect("ZapfDingbats");
        assert!(zd.get(0x21) > 0.0);
    }

    #[test]
    fn standard14_omitted_widths_keeps_positive_advance_and_reading_order() {
        use lopdf::{dictionary, Document, Object, Stream};

        fn build_pdf(explicit_widths: Option<Vec<Object>>) -> Vec<u8> {
            let mut doc = Document::with_version("1.4");
            let pages_id = doc.new_object_id();
            let mut font_dict = dictionary! {
                "Type" => "Font",
                "Subtype" => "Type1",
                "BaseFont" => "Times-Bold",
            };
            if let Some(ws) = explicit_widths {
                font_dict.set("FirstChar", Object::Integer(0));
                font_dict.set("LastChar", Object::Integer((ws.len() - 1) as i64));
                font_dict.set("Widths", Object::Array(ws));
            }
            let font_id = doc.add_object(font_dict);
            let resources_id = doc.add_object(dictionary! {
                "Font" => dictionary! { "F1" => font_id },
            });
            // Positive TJ kerning values mirror 1508.07909.pdf: with 0-width fonts
            // every glyph stepped backwards and reversed "Neural" into "larueN".
            let stream_bytes = b"BT /F1 14 Tf 100 700 Td [(N)2.65(e)0.68(u)3.94(r)0.68(a)-1.87(l)]TJ ET".to_vec();
            let content_id = doc.add_object(Stream::new(dictionary! {}, stream_bytes));
            let page_id = doc.add_object(dictionary! {
                "Type" => "Page",
                "Parent" => pages_id,
                "MediaBox" => vec![0.into(), 0.into(), 612.into(), 792.into()],
                "Resources" => resources_id,
                "Contents" => content_id,
            });
            doc.objects.insert(
                pages_id,
                Object::Dictionary(dictionary! {
                    "Type" => "Pages",
                    "Kids" => vec![page_id.into()],
                    "Count" => 1,
                }),
            );
            let catalog_id = doc.add_object(dictionary! {
                "Type" => "Catalog",
                "Pages" => pages_id,
            });
            doc.trailer.set("Root", catalog_id);
            let mut buf = Vec::new();
            doc.save_to(&mut buf).unwrap();
            buf
        }

        // 1. Omitted /Widths uses Standard 14 AFM metrics -> positive bbox & advance, forward order.
        let pdf = crate::PdfDocument::open_bytes(&build_pdf(None)).unwrap();
        let ex = pdf.extract();
        assert_eq!(ex.glyphs.len(), 6);
        for (i, g) in ex.glyphs.iter().enumerate() {
            assert!(
                g.bbox[2] > g.bbox[0],
                "glyph {i} ({:?}) should have positive width, bbox={:?}",
                g.unicode,
                g.bbox
            );
            assert!(
                g.advance[0] > 0.0,
                "glyph {i} ({:?}) should have positive advance, adv={:?}",
                g.unicode,
                g.advance
            );
            if i > 0 {
                assert!(
                    g.bbox[0] > ex.glyphs[i - 1].bbox[0],
                    "glyph {i} x0={} should be > prev x0={}",
                    g.bbox[0],
                    ex.glyphs[i - 1].bbox[0]
                );
            }
        }
        assert_eq!(ex.plain_text().trim(), "Neural");

        // 2. Explicit /Widths in PDF still takes precedence over Standard 14 fallback.
        let custom_ws: Vec<Object> = (0..128).map(|_| Object::Integer(1000)).collect();
        let pdf_custom = crate::PdfDocument::open_bytes(&build_pdf(Some(custom_ws))).unwrap();
        let ex_custom = pdf_custom.extract();
        // 'N' at 14pt with explicit width 1000 -> bbox width = 14.0 (vs 722/1000*14 = 10.108)
        let w_n = ex_custom.glyphs[0].bbox[2] - ex_custom.glyphs[0].bbox[0];
        assert!((w_n - 14.0).abs() < 0.05, "explicit /Widths must win, got {w_n}");
    }
}

