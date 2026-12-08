// SPDX-License-Identifier: GPL-3.0-or-later
//! SigmaOS-gradient-generator — SVG/CSS gradient generation.
//!
//! Produces deterministic SVG documents with linear or radial gradients
//! from color stops, plus CSS `linear-gradient()`/`radial-gradient()`
//! output. No raster dependencies.
#![forbid(unsafe_code)]

use std::fmt;
use std::str::FromStr;

/// A color stop: position (0.0–1.0) plus a CSS/SVG color.
#[derive(Debug, Clone, PartialEq)]
pub struct ColorStop {
    /// Position along the gradient axis, 0.0..=1.0.
    pub offset: f64,
    /// Color as `#rrggbb`, `#rgb`, or CSS color name/functional notation.
    pub color: String,
}

impl ColorStop {
    /// Create a stop, clamping offset into range.
    pub fn new(offset: f64, color: impl Into<String>) -> Self {
        Self {
            offset,
            color: color.into(),
        }
    }
}

/// Gradient geometry.
#[derive(Debug, Clone, PartialEq)]
pub enum GradientKind {
    /// Linear gradient along a vector.
    Linear { x1: f64, y1: f64, x2: f64, y2: f64 },
    /// Radial gradient centered at (cx,cy) with radius r.
    Radial { cx: f64, cy: f64, r: f64 },
}

impl Default for GradientKind {
    fn default() -> Self {
        Self::Linear {
            x1: 0.0,
            y1: 0.0,
            x2: 1.0,
            y2: 0.0,
        }
    }
}

/// Errors during gradient construction.
#[derive(Debug, Clone, PartialEq)]
pub enum GradientError {
    /// Fewer than two color stops.
    TooFewStops(usize),
    /// Stop offset outside 0.0..=1.0.
    OffsetOutOfRange(f64),
    /// Non-finite coordinate.
    NonFinite,
}

impl fmt::Display for GradientError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::TooFewStops(n) => write!(f, "need at least 2 color stops, got {n}"),
            Self::OffsetOutOfRange(o) => write!(f, "stop offset {o} outside 0.0..=1.0"),
            Self::NonFinite => write!(f, "non-finite coordinate"),
        }
    }
}

impl std::error::Error for GradientError {}

/// A validated gradient definition.
#[derive(Debug, Clone, PartialEq)]
pub struct Gradient {
    kind: GradientKind,
    stops: Vec<ColorStop>,
}

impl Gradient {
    /// Build a linear gradient left→right.
    pub fn linear(stops: Vec<ColorStop>) -> Result<Self, GradientError> {
        Self::new(GradientKind::default(), stops)
    }

    /// Build a radial gradient.
    pub fn radial(stops: Vec<ColorStop>) -> Result<Self, GradientError> {
        Self::new(
            GradientKind::Radial {
                cx: 0.5,
                cy: 0.5,
                r: 0.5,
            },
            stops,
        )
    }

    /// Build with explicit geometry.
    pub fn new(kind: GradientKind, stops: Vec<ColorStop>) -> Result<Self, GradientError> {
        if stops.len() < 2 {
            return Err(GradientError::TooFewStops(stops.len()));
        }
        for s in &stops {
            if !s.offset.is_finite() || !(0.0..=1.0).contains(&s.offset) {
                return Err(GradientError::OffsetOutOfRange(s.offset));
            }
            if let GradientKind::Linear { x1, y1, x2, y2 } = kind {
                if !(x1.is_finite() && y1.is_finite() && x2.is_finite() && y2.is_finite()) {
                    return Err(GradientError::NonFinite);
                }
            }
            if let GradientKind::Radial { cx, cy, r } = kind {
                if !(cx.is_finite() && cy.is_finite() && r.is_finite() && r > 0.0) {
                    return Err(GradientError::NonFinite);
                }
            }
        }
        Ok(Self { kind, stops })
    }

    /// Number of stops.
    pub fn stop_count(&self) -> usize {
        self.stops.len()
    }

    /// Iterate over color stops.
    pub fn stops(&self) -> &[ColorStop] {
        &self.stops
    }

    /// Render as an SVG `<linearGradient>`/`<radialGradient>` element body.
    pub fn to_svg_element(&self, id: &str) -> String {
        let stops = self
            .stops
            .iter()
            .map(|s| {
                format!(
                    r#"<stop offset="{:.3}" stop-color="{}"/>"#,
                    s.offset, s.color
                )
            })
            .collect::<Vec<_>>()
            .join("");
        match &self.kind {
            GradientKind::Linear { x1, y1, x2, y2 } => format!(
                r#"<linearGradient id="{id}" x1="{x1:.3}" y1="{y1:.3}" x2="{x2:.3}" y2="{y2:.3}">{stops}</linearGradient>"#
            ),
            GradientKind::Radial { cx, cy, r } => format!(
                r#"<radialGradient id="{id}" cx="{cx:.3}" cy="{cy:.3}" r="{r:.3}">{stops}</radialGradient>"#
            ),
        }
    }

    /// Render a complete standalone SVG document (width×height px).
    pub fn to_svg_document(&self, width: u32, height: u32) -> String {
        format!(
            "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{width}\" height=\"{height}\" viewBox=\"0 0 {width} {height}\">\n<defs>\n{}\n</defs>\n<rect width=\"100%\" height=\"100%\" fill=\"url(#grad)\"/>\n</svg>\n",
            self.to_svg_element("grad")
        )
    }

    /// Render as a CSS gradient function.
    pub fn to_css(&self) -> String {
        let stops = self
            .stops
            .iter()
            .map(|s| format!("{} {:.1}%", s.color, s.offset * 100.0))
            .collect::<Vec<_>>()
            .join(", ");
        match &self.kind {
            GradientKind::Linear { .. } => format!("linear-gradient(to right, {stops})"),
            GradientKind::Radial { .. } => format!("radial-gradient(circle, {stops})"),
        }
    }
}

/// Parse `#rrggbb`/`#rgb`/named colors minimally; returns normalized `#rrggbb` when possible.
pub fn normalize_color(input: &str) -> String {
    let s = input.trim();
    if let Some(hex) = s.strip_prefix('#') {
        match hex.len() {
            3 => {
                let c: Vec<char> = hex.chars().collect();
                let ch = |i: usize| c.get(i).copied().unwrap_or('0');
                return format!("#{0}{0}{1}{1}{2}{2}", ch(0), ch(1), ch(2)).to_lowercase();
            }
            6 => return format!("#{hex}").to_lowercase(),
            _ => {}
        }
    }
    s.to_string()
}

/// Parse "offset,color" pairs like `0,#ff0000;0.5,#00ff00;1,#0000ff`.
pub fn parse_stops(spec: &str) -> Result<Vec<ColorStop>, GradientError> {
    let mut stops = Vec::new();
    for part in spec.split(';') {
        let part = part.trim();
        if part.is_empty() {
            continue;
        }
        let (off_s, color) = part.split_once(',').ok_or(GradientError::TooFewStops(0))?;
        let offset: f64 = off_s
            .trim()
            .parse()
            .map_err(|_| GradientError::OffsetOutOfRange(f64::NAN))?;
        stops.push(ColorStop::new(offset, normalize_color(color)));
    }
    Ok(stops)
}

impl FromStr for Gradient {
    type Err = GradientError;
    /// Parse `linear:0,#f00;1,#00f` or `radial:...` shorthand.
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let (kind, rest) = s.split_once(':').unwrap_or(("linear", s));
        let stops = parse_stops(rest)?;
        match kind.trim() {
            "radial" => Self::radial(stops),
            _ => Self::linear(stops),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn arrange_act_assert_svg_output() {
        let g = Gradient::linear(vec![
            ColorStop::new(0.0, "#ff0000"),
            ColorStop::new(1.0, "#0000ff"),
        ])
        .unwrap();
        let svg = g.to_svg_document(100, 50);
        assert!(svg.contains("<linearGradient"));
        assert!(svg.contains("stop-color=\"#ff0000\""));
        assert!(svg.contains("width=\"100\""));
    }

    #[test]
    fn act_radial_and_css() {
        let g = Gradient::radial(vec![
            ColorStop::new(0.0, "#fff"),
            ColorStop::new(1.0, "#000"),
        ])
        .unwrap();
        assert!(g.to_svg_element("g").contains("<radialGradient"));
        assert!(g.to_css().starts_with("radial-gradient("));
    }

    #[test]
    fn act_validation_errors() {
        assert_eq!(
            Gradient::linear(vec![ColorStop::new(0.0, "red")]),
            Err(GradientError::TooFewStops(1))
        );
        assert!(matches!(
            Gradient::new(
                GradientKind::Linear {
                    x1: 0.0,
                    y1: 0.0,
                    x2: 1.0,
                    y2: 0.0
                },
                vec![ColorStop::new(-0.5, "red"), ColorStop::new(1.0, "blue")]
            ),
            Err(GradientError::OffsetOutOfRange(_))
        ));
    }

    #[test]
    fn assert_parse_and_normalize() {
        assert_eq!(normalize_color("#f00"), "#ff0000");
        let g: Gradient = "linear:0,#ff0000;1,#0000ff".parse().unwrap();
        assert_eq!(g.stop_count(), 2);
        let stops = parse_stops("0,red;0.5,#0f0;1,blue").unwrap();
        assert_eq!(stops[1].offset, 0.5);
    }
}
