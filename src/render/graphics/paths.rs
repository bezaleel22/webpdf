//! # Vector Path Operations
//!
//! This module handles vector path creation, manipulation, and rendering operations.

use super::{GraphicsRenderer, Fill, Stroke, Rectangle, Transform};
use crate::utils::{WebPdfError, WebPdfResult};
use krilla::geom::{Point, PathBuilder};
use krilla::paint::FillRule;
use krilla::surface::Surface;

/// Vector path for drawing operations
#[derive(Debug, Clone)]
pub struct VectorPath {
    /// Path segments
    pub segments: Vec<PathSegment>,
    /// Fill rule for the path
    pub fill_rule: FillRule,
}

/// Path segment types
#[derive(Debug, Clone)]
pub enum PathSegment {
    /// Move to point
    MoveTo(Point),
    /// Line to point
    LineTo(Point),
    /// Cubic Bézier curve
    CubicTo {
        control1: Point,
        control2: Point,
        to: Point,
    },
    /// Quadratic Bézier curve
    QuadTo {
        control: Point,
        to: Point,
    },
    /// Close path
    Close,
}

impl GraphicsRenderer {
    /// Render filled path to surface
    pub fn fill_path(&self, surface: &mut Surface<'_>, path: &VectorPath) -> WebPdfResult<()> {
        if let Some(fill) = &self.state.fill {
            let krilla_path = self.convert_path_to_krilla(path)?;
            let krilla_fill = self.convert_fill_to_krilla(fill)?;
            
            surface.set_fill(Some(krilla_fill));
            surface.draw_path(&krilla_path);
        }
        Ok(())
    }

    /// Render stroked path to surface
    pub fn stroke_path(&self, surface: &mut Surface<'_>, path: &VectorPath) -> WebPdfResult<()> {
        if let Some(stroke) = &self.state.stroke {
            let krilla_path = self.convert_path_to_krilla(path)?;
            let krilla_stroke = self.convert_stroke_to_krilla(stroke)?;
            
            surface.set_stroke(Some(krilla_stroke));
            surface.draw_path(&krilla_path);
        }
        Ok(())
    }

    /// Convert vector path to Krilla path
    pub(crate) fn convert_path_to_krilla(&self, path: &VectorPath) -> WebPdfResult<krilla::geom::Path> {
        let mut builder = PathBuilder::new();
        
        for segment in &path.segments {
            match segment {
                PathSegment::MoveTo(point) => {
                    builder.move_to(point.x, point.y);
                }
                PathSegment::LineTo(point) => {
                    builder.line_to(point.x, point.y);
                }
                PathSegment::CubicTo { control1, control2, to } => {
                    builder.cubic_to(control1.x, control1.y, control2.x, control2.y, to.x, to.y);
                }
                PathSegment::QuadTo { control, to } => {
                    builder.quad_to(control.x, control.y, to.x, to.y);
                }
                PathSegment::Close => {
                    builder.close();
                }
            }
        }
        
        builder.finish()
            .ok_or_else(|| WebPdfError::RenderError { message: "Failed to build path".to_string() })
    }

    /// Convert stroke to Krilla stroke
    pub(crate) fn convert_stroke_to_krilla(&self, _stroke: &Stroke) -> WebPdfResult<krilla::paint::Stroke> {
        // Stroke implementation would go here
        // For now, return placeholder error
        Err(WebPdfError::RenderError { message: "Stroke not yet implemented".to_string() })
    }

    /// Create rectangle path
    pub fn create_rect_path(&self, rect: Rectangle) -> VectorPath {
        VectorPath {
            segments: vec![
                PathSegment::MoveTo(Point { x: rect.x, y: rect.y }),
                PathSegment::LineTo(Point { x: rect.x + rect.width, y: rect.y }),
                PathSegment::LineTo(Point { x: rect.x + rect.width, y: rect.y + rect.height }),
                PathSegment::LineTo(Point { x: rect.x, y: rect.y + rect.height }),
                PathSegment::Close,
            ],
            fill_rule: FillRule::NonZero,
        }
    }

    /// Create circle path (approximated with cubic curves)
    pub fn create_circle_path(&self, center: Point, radius: f32) -> VectorPath {
        self.create_ellipse_path(center, radius, radius)
    }

    /// Create ellipse path (approximated with cubic curves)
    pub fn create_ellipse_path(&self, center: Point, rx: f32, ry: f32) -> VectorPath {
        const KAPPA: f32 = 0.5522847498; // 4/3 * (sqrt(2) - 1)
        let control_x = rx * KAPPA;
        let control_y = ry * KAPPA;

        VectorPath {
            segments: vec![
                PathSegment::MoveTo(Point { x: center.x + rx, y: center.y }),
                PathSegment::CubicTo {
                    control1: Point { x: center.x + rx, y: center.y + control_y },
                    control2: Point { x: center.x + control_x, y: center.y + ry },
                    to: Point { x: center.x, y: center.y + ry },
                },
                PathSegment::CubicTo {
                    control1: Point { x: center.x - control_x, y: center.y + ry },
                    control2: Point { x: center.x - rx, y: center.y + control_y },
                    to: Point { x: center.x - rx, y: center.y },
                },
                PathSegment::CubicTo {
                    control1: Point { x: center.x - rx, y: center.y - control_y },
                    control2: Point { x: center.x - control_x, y: center.y - ry },
                    to: Point { x: center.x, y: center.y - ry },
                },
                PathSegment::CubicTo {
                    control1: Point { x: center.x + control_x, y: center.y - ry },
                    control2: Point { x: center.x + rx, y: center.y - control_y },
                    to: Point { x: center.x + rx, y: center.y },
                },
                PathSegment::Close,
            ],
            fill_rule: FillRule::NonZero,
        }
    }
}

/// Path builder utility for creating complex paths
pub struct PathBuilderUtil {
    segments: Vec<PathSegment>,
    current_point: Option<Point>,
}

impl PathBuilderUtil {
    /// Create new path builder
    pub fn new() -> Self {
        Self {
            segments: Vec::new(),
            current_point: None,
        }
    }

    /// Move to point
    pub fn move_to(&mut self, point: Point) -> &mut Self {
        self.segments.push(PathSegment::MoveTo(point));
        self.current_point = Some(point);
        self
    }

    /// Line to point
    pub fn line_to(&mut self, point: Point) -> &mut Self {
        self.segments.push(PathSegment::LineTo(point));
        self.current_point = Some(point);
        self
    }

    /// Cubic curve to point
    pub fn cubic_to(&mut self, control1: Point, control2: Point, to: Point) -> &mut Self {
        self.segments.push(PathSegment::CubicTo { control1, control2, to });
        self.current_point = Some(to);
        self
    }

    /// Quadratic curve to point
    pub fn quad_to(&mut self, control: Point, to: Point) -> &mut Self {
        self.segments.push(PathSegment::QuadTo { control, to });
        self.current_point = Some(to);
        self
    }

    /// Close path
    pub fn close(&mut self) -> &mut Self {
        self.segments.push(PathSegment::Close);
        self
    }

    /// Add rectangle to path
    pub fn add_rect(&mut self, rect: Rectangle) -> &mut Self {
        self.move_to(Point { x: rect.x, y: rect.y })
            .line_to(Point { x: rect.x + rect.width, y: rect.y })
            .line_to(Point { x: rect.x + rect.width, y: rect.y + rect.height })
            .line_to(Point { x: rect.x, y: rect.y + rect.height })
            .close()
    }

    /// Add circle to path
    pub fn add_circle(&mut self, center: Point, radius: f32) -> &mut Self {
        self.add_ellipse(center, radius, radius)
    }

    /// Add ellipse to path
    pub fn add_ellipse(&mut self, center: Point, rx: f32, ry: f32) -> &mut Self {
        const KAPPA: f32 = 0.5522847498;
        let control_x = rx * KAPPA;
        let control_y = ry * KAPPA;

        self.move_to(Point { x: center.x + rx, y: center.y })
            .cubic_to(
                Point { x: center.x + rx, y: center.y + control_y },
                Point { x: center.x + control_x, y: center.y + ry },
                Point { x: center.x, y: center.y + ry },
            )
            .cubic_to(
                Point { x: center.x - control_x, y: center.y + ry },
                Point { x: center.x - rx, y: center.y + control_y },
                Point { x: center.x - rx, y: center.y },
            )
            .cubic_to(
                Point { x: center.x - rx, y: center.y - control_y },
                Point { x: center.x - control_x, y: center.y - ry },
                Point { x: center.x, y: center.y - ry },
            )
            .cubic_to(
                Point { x: center.x + control_x, y: center.y - ry },
                Point { x: center.x + rx, y: center.y - control_y },
                Point { x: center.x + rx, y: center.y },
            )
            .close()
    }

    /// Build the final path
    pub fn build(self) -> VectorPath {
        VectorPath {
            segments: self.segments,
            fill_rule: FillRule::NonZero,
        }
    }

    /// Build path with specific fill rule
    pub fn build_with_fill_rule(self, fill_rule: FillRule) -> VectorPath {
        VectorPath {
            segments: self.segments,
            fill_rule,
        }
    }
}

impl Default for PathBuilderUtil {
    fn default() -> Self {
        Self::new()
    }
}