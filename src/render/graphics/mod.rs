//! # Graphics Renderer Module
//!
//! This module implements 2D graphics rendering capabilities using Krilla's drawing primitives.
//! It handles shapes, paths, fills, strokes, transformations, and raster images for PDF output.

pub mod images;
pub mod paths;
pub mod shapes;

use crate::utils::{WebPdfError, WebPdfResult};
use krilla::color::rgb;
use krilla::geom::{PathBuilder, Point, Rect};
use krilla::num::NormalizedF32;
use krilla::paint::{
    Fill as KrillaFill, FillRule, LinearGradient, RadialGradient, SpreadMethod, Stop,
};
use krilla::surface::Surface;
use std::fmt;

pub use self::images::*;
pub use self::paths::*;
pub use self::shapes::*;

/// 2D graphics rendering engine using Krilla primitives
#[derive(Debug)]
pub struct GraphicsRenderer {
    /// Current graphics state
    state: GraphicsState,
    /// Graphics context stack for save/restore operations
    state_stack: Vec<GraphicsState>,
}

/// Graphics rendering state
#[derive(Debug, Clone)]
pub struct GraphicsState {
    /// Current fill paint
    pub fill: Option<Fill>,
    /// Current stroke paint
    pub stroke: Option<Stroke>,
    /// Current transformation matrix
    pub transform: Transform,
    /// Current clipping path
    pub clip_path: Option<VectorPath>,
    /// Current blend mode
    pub blend_mode: BlendMode,
    /// Global alpha/opacity
    pub alpha: f32,
}

/// Fill paint definition
#[derive(Debug, Clone)]
pub struct Fill {
    /// Paint source (color, gradient, pattern)
    pub paint: Paint,
    /// Fill opacity (0.0 to 1.0)
    pub opacity: f32,
    /// Fill rule for path filling
    pub rule: FillRule,
}

/// Stroke paint definition
#[derive(Debug, Clone)]
pub struct Stroke {
    /// Paint source (color, gradient, pattern)
    pub paint: Paint,
    /// Stroke width
    pub width: f32,
    /// Line cap style
    pub line_cap: LineCap,
    /// Line join style
    pub line_join: LineJoin,
    /// Miter limit for line joins
    pub miter_limit: f32,
    /// Dash pattern
    pub dash_pattern: Option<DashPattern>,
    /// Stroke opacity (0.0 to 1.0)
    pub opacity: f32,
}

/// Paint source types
#[derive(Debug, Clone)]
pub enum Paint {
    /// Solid color
    Color(Color),
    /// Linear gradient
    LinearGradient(Gradient),
    /// Radial gradient
    RadialGradient(RadialGradientDef),
    /// Pattern fill
    Pattern(Pattern),
}

/// Color representation
#[derive(Debug, Clone, Copy)]
pub struct Color {
    /// Red component (0-255)
    pub r: u8,
    /// Green component (0-255)
    pub g: u8,
    /// Blue component (0-255)
    pub b: u8,
    /// Alpha component (0-255)
    pub a: u8,
}

/// Linear gradient definition
#[derive(Debug, Clone)]
pub struct Gradient {
    /// Start point
    pub start: Point,
    /// End point
    pub end: Point,
    /// Gradient stops
    pub stops: Vec<GradientStop>,
    /// Spread method
    pub spread_method: GradientSpread,
    /// Transformation matrix
    pub transform: Transform,
}

/// Radial gradient definition
#[derive(Debug, Clone)]
pub struct RadialGradientDef {
    /// Center point
    pub center: Point,
    /// Radius
    pub radius: f32,
    /// Focus point (for focal gradients)
    pub focus: Option<Point>,
    /// Gradient stops
    pub stops: Vec<GradientStop>,
    /// Spread method
    pub spread_method: GradientSpread,
    /// Transformation matrix
    pub transform: Transform,
}

/// Gradient stop definition
#[derive(Debug, Clone)]
pub struct GradientStop {
    /// Stop position (0.0 to 1.0)
    pub offset: f32,
    /// Stop color
    pub color: Color,
}

/// Gradient spread methods
#[derive(Debug, Clone)]
pub enum GradientSpread {
    /// Pad with final colors
    Pad,
    /// Repeat the gradient
    Repeat,
    /// Reflect the gradient
    Reflect,
}

/// Pattern fill definition
#[derive(Debug, Clone)]
pub struct Pattern {
    /// Pattern type
    pub pattern_type: PatternType,
    /// Pattern transformation
    pub transform: Transform,
}

/// Pattern types
#[derive(Debug, Clone)]
pub enum PatternType {
    /// Image pattern
    Image(RasterImage),
    /// Vector pattern
    Vector(VectorPattern),
}

/// Vector pattern definition
#[derive(Debug, Clone)]
pub struct VectorPattern {
    /// Pattern paths
    pub paths: Vec<VectorPath>,
    /// Pattern bounds
    pub bounds: Rectangle,
}

/// 2D transformation matrix
#[derive(Debug, Clone, Copy)]
pub struct Transform {
    /// Matrix elements [a, b, c, d, e, f] for [a c e; b d f; 0 0 1]
    pub matrix: [f32; 6],
}

/// Rectangle geometry
#[derive(Debug, Clone, Copy)]
pub struct Rectangle {
    /// X coordinate
    pub x: f32,
    /// Y coordinate
    pub y: f32,
    /// Width
    pub width: f32,
    /// Height
    pub height: f32,
}

/// Line cap styles
#[derive(Debug, Clone, Copy)]
pub enum LineCap {
    /// Butt cap (default)
    Butt,
    /// Round cap
    Round,
    /// Square cap
    Square,
}

/// Line join styles
#[derive(Debug, Clone, Copy)]
pub enum LineJoin {
    /// Miter join (default)
    Miter,
    /// Round join
    Round,
    /// Bevel join
    Bevel,
}

/// Dash pattern for strokes
#[derive(Debug, Clone)]
pub struct DashPattern {
    /// Dash lengths
    pub dashes: Vec<f32>,
    /// Dash offset
    pub offset: f32,
}

/// Blend modes for compositing
#[derive(Debug, Clone, Copy)]
pub enum BlendMode {
    /// Normal blending (default)
    Normal,
    /// Multiply blending
    Multiply,
    /// Screen blending
    Screen,
    /// Overlay blending
    Overlay,
    /// Darken blending
    Darken,
    /// Lighten blending
    Lighten,
    /// Color dodge blending
    ColorDodge,
    /// Color burn blending
    ColorBurn,
    /// Hard light blending
    HardLight,
    /// Soft light blending
    SoftLight,
    /// Difference blending
    Difference,
    /// Exclusion blending
    Exclusion,
}

impl GraphicsRenderer {
    /// Create new graphics renderer
    pub fn new() -> Self {
        Self {
            state: GraphicsState::default(),
            state_stack: Vec::new(),
        }
    }

    /// Save current graphics state
    pub fn save(&mut self) {
        self.state_stack.push(self.state.clone());
    }

    /// Restore previous graphics state
    pub fn restore(&mut self) -> WebPdfResult<()> {
        if let Some(state) = self.state_stack.pop() {
            self.state = state;
            Ok(())
        } else {
            Err(WebPdfError::RenderError {
                message: "No saved state to restore".to_string(),
            })
        }
    }

    /// Set current fill paint
    pub fn set_fill(&mut self, fill: Option<Fill>) {
        self.state.fill = fill;
    }

    /// Set current stroke paint
    pub fn set_stroke(&mut self, stroke: Option<Stroke>) {
        self.state.stroke = stroke;
    }

    /// Set current transformation matrix
    pub fn set_transform(&mut self, transform: Transform) {
        self.state.transform = transform;
    }

    /// Apply additional transformation
    pub fn transform(&mut self, transform: Transform) {
        self.state.transform = self.state.transform.multiply(&transform);
    }

    /// Set clipping path
    pub fn set_clip_path(&mut self, path: Option<VectorPath>) {
        self.state.clip_path = path;
    }

    /// Convert fill to Krilla fill
    pub(crate) fn convert_fill_to_krilla(&self, fill: &Fill) -> WebPdfResult<KrillaFill> {
        let paint = match &fill.paint {
            Paint::Color(color) => rgb::Color::new(color.r, color.g, color.b).into(),
            Paint::LinearGradient(gradient) => {
                self.convert_linear_gradient_to_krilla(gradient)?.into()
            }
            Paint::RadialGradient(gradient) => {
                self.convert_radial_gradient_to_krilla(gradient)?.into()
            }
            Paint::Pattern(_pattern) => {
                // Pattern implementation would go here
                rgb::Color::new(128, 128, 128).into() // Placeholder
            }
        };

        Ok(KrillaFill {
            paint,
            opacity: NormalizedF32::new(fill.opacity).unwrap_or(NormalizedF32::ONE),
            rule: fill.rule,
        })
    }

    /// Convert linear gradient to Krilla linear gradient
    fn convert_linear_gradient_to_krilla(
        &self,
        gradient: &Gradient,
    ) -> WebPdfResult<LinearGradient> {
        let stops = gradient
            .stops
            .iter()
            .map(|stop| Stop {
                offset: NormalizedF32::new(stop.offset).unwrap_or(NormalizedF32::ZERO),
                color: rgb::Color::new(stop.color.r, stop.color.g, stop.color.b).into(),
                opacity: NormalizedF32::new(stop.color.a as f32 / 255.0)
                    .unwrap_or(NormalizedF32::ONE),
            })
            .collect();

        let spread_method = match gradient.spread_method {
            GradientSpread::Pad => SpreadMethod::Pad,
            GradientSpread::Repeat => SpreadMethod::Repeat,
            GradientSpread::Reflect => SpreadMethod::Reflect,
        };

        Ok(LinearGradient {
            x1: gradient.start.x,
            y1: gradient.start.y,
            x2: gradient.end.x,
            y2: gradient.end.y,
            transform: Default::default(), // TODO: Convert transform
            spread_method,
            stops,
            anti_alias: true,
        })
    }

    /// Convert radial gradient to Krilla radial gradient
    fn convert_radial_gradient_to_krilla(
        &self,
        _gradient: &RadialGradientDef,
    ) -> WebPdfResult<RadialGradient> {
        // Radial gradient implementation would go here
        Err(WebPdfError::RenderError {
            message: "Radial gradient not yet implemented".to_string(),
        })
    }
}

impl Transform {
    /// Identity transformation
    pub fn identity() -> Self {
        Self {
            matrix: [1.0, 0.0, 0.0, 1.0, 0.0, 0.0],
        }
    }

    /// Translation transformation
    pub fn translate(x: f32, y: f32) -> Self {
        Self {
            matrix: [1.0, 0.0, 0.0, 1.0, x, y],
        }
    }

    /// Scale transformation
    pub fn scale(sx: f32, sy: f32) -> Self {
        Self {
            matrix: [sx, 0.0, 0.0, sy, 0.0, 0.0],
        }
    }

    /// Rotation transformation
    pub fn rotate(angle: f32) -> Self {
        let cos_a = angle.cos();
        let sin_a = angle.sin();
        Self {
            matrix: [cos_a, sin_a, -sin_a, cos_a, 0.0, 0.0],
        }
    }

    /// Multiply two transformations
    pub fn multiply(&self, other: &Transform) -> Transform {
        let a1 = self.matrix;
        let a2 = other.matrix;

        Transform {
            matrix: [
                a1[0] * a2[0] + a1[2] * a2[1],
                a1[1] * a2[0] + a1[3] * a2[1],
                a1[0] * a2[2] + a1[2] * a2[3],
                a1[1] * a2[2] + a1[3] * a2[3],
                a1[0] * a2[4] + a1[2] * a2[5] + a1[4],
                a1[1] * a2[4] + a1[3] * a2[5] + a1[5],
            ],
        }
    }
}

// Default implementations

impl Default for GraphicsState {
    fn default() -> Self {
        Self {
            fill: Some(Fill::default()),
            stroke: None,
            transform: Transform::identity(),
            clip_path: None,
            blend_mode: BlendMode::Normal,
            alpha: 1.0,
        }
    }
}

impl Default for Fill {
    fn default() -> Self {
        Self {
            paint: Paint::Color(Color::black()),
            opacity: 1.0,
            rule: FillRule::NonZero,
        }
    }
}

impl Default for GraphicsRenderer {
    fn default() -> Self {
        Self::new()
    }
}

impl Color {
    /// Create new color
    pub fn new(r: u8, g: u8, b: u8, a: u8) -> Self {
        Self { r, g, b, a }
    }

    /// Create RGB color with full opacity
    pub fn rgb(r: u8, g: u8, b: u8) -> Self {
        Self::new(r, g, b, 255)
    }

    /// Black color
    pub fn black() -> Self {
        Self::rgb(0, 0, 0)
    }

    /// White color
    pub fn white() -> Self {
        Self::rgb(255, 255, 255)
    }

    /// Red color
    pub fn red() -> Self {
        Self::rgb(255, 0, 0)
    }

    /// Green color
    pub fn green() -> Self {
        Self::rgb(0, 255, 0)
    }

    /// Blue color
    pub fn blue() -> Self {
        Self::rgb(0, 0, 255)
    }
}

impl Rectangle {
    /// Create new rectangle
    pub fn new(x: f32, y: f32, width: f32, height: f32) -> Self {
        Self {
            x,
            y,
            width,
            height,
        }
    }

    /// Check if point is inside rectangle
    pub fn contains(&self, point: Point) -> bool {
        point.x >= self.x
            && point.x <= self.x + self.width
            && point.y >= self.y
            && point.y <= self.y + self.height
    }
}
