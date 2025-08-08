//! # Shape Rendering Operations
//!
//! This module provides high-level shape rendering functions using the graphics renderer.

use super::{GraphicsRenderer, Rectangle, VectorPath};
use crate::utils::WebPdfResult;
use krilla::geom::Point;
use krilla::surface::Surface;

impl GraphicsRenderer {
    /// Render rectangle with current fill
    pub fn fill_rect(&self, surface: &mut Surface<'_>, rect: Rectangle) -> WebPdfResult<()> {
        let path = self.create_rect_path(rect);
        self.fill_path(surface, &path)
    }

    /// Render rectangle with current stroke
    pub fn stroke_rect(&self, surface: &mut Surface<'_>, rect: Rectangle) -> WebPdfResult<()> {
        let path = self.create_rect_path(rect);
        self.stroke_path(surface, &path)
    }

    /// Render circle with current fill
    pub fn fill_circle(&self, surface: &mut Surface<'_>, center: Point, radius: f32) -> WebPdfResult<()> {
        let path = self.create_circle_path(center, radius);
        self.fill_path(surface, &path)
    }

    /// Render circle with current stroke
    pub fn stroke_circle(&self, surface: &mut Surface<'_>, center: Point, radius: f32) -> WebPdfResult<()> {
        let path = self.create_circle_path(center, radius);
        self.stroke_path(surface, &path)
    }

    /// Render ellipse with current fill
    pub fn fill_ellipse(&self, surface: &mut Surface<'_>, center: Point, rx: f32, ry: f32) -> WebPdfResult<()> {
        let path = self.create_ellipse_path(center, rx, ry);
        self.fill_path(surface, &path)
    }

    /// Render ellipse with current stroke
    pub fn stroke_ellipse(&self, surface: &mut Surface<'_>, center: Point, rx: f32, ry: f32) -> WebPdfResult<()> {
        let path = self.create_ellipse_path(center, rx, ry);
        self.stroke_path(surface, &path)
    }

    /// Render rounded rectangle with current fill
    pub fn fill_rounded_rect(&self, surface: &mut Surface<'_>, rect: Rectangle, radius: f32) -> WebPdfResult<()> {
        let path = self.create_rounded_rect_path(rect, radius);
        self.fill_path(surface, &path)
    }

    /// Render rounded rectangle with current stroke
    pub fn stroke_rounded_rect(&self, surface: &mut Surface<'_>, rect: Rectangle, radius: f32) -> WebPdfResult<()> {
        let path = self.create_rounded_rect_path(rect, radius);
        self.stroke_path(surface, &path)
    }

    /// Render line with current stroke
    pub fn stroke_line(&self, surface: &mut Surface<'_>, start: Point, end: Point) -> WebPdfResult<()> {
        let path = self.create_line_path(start, end);
        self.stroke_path(surface, &path)
    }

    /// Render polygon with current fill
    pub fn fill_polygon(&self, surface: &mut Surface<'_>, points: &[Point]) -> WebPdfResult<()> {
        let path = self.create_polygon_path(points);
        self.fill_path(surface, &path)
    }

    /// Render polygon with current stroke
    pub fn stroke_polygon(&self, surface: &mut Surface<'_>, points: &[Point]) -> WebPdfResult<()> {
        let path = self.create_polygon_path(points);
        self.stroke_path(surface, &path)
    }

    /// Render polyline (open polygon) with current stroke
    pub fn stroke_polyline(&self, surface: &mut Surface<'_>, points: &[Point]) -> WebPdfResult<()> {
        let path = self.create_polyline_path(points);
        self.stroke_path(surface, &path)
    }

    /// Create rounded rectangle path
    pub fn create_rounded_rect_path(&self, rect: Rectangle, radius: f32) -> VectorPath {
        use super::paths::{PathSegment, VectorPath};
        use krilla::paint::FillRule;

        let r = radius.min(rect.width / 2.0).min(rect.height / 2.0);
        let x = rect.x;
        let y = rect.y;
        let w = rect.width;
        let h = rect.height;

        VectorPath {
            segments: vec![
                PathSegment::MoveTo(Point { x: x + r, y }),
                PathSegment::LineTo(Point { x: x + w - r, y }),
                PathSegment::QuadTo {
                    control: Point { x: x + w, y },
                    to: Point { x: x + w, y: y + r },
                },
                PathSegment::LineTo(Point { x: x + w, y: y + h - r }),
                PathSegment::QuadTo {
                    control: Point { x: x + w, y: y + h },
                    to: Point { x: x + w - r, y: y + h },
                },
                PathSegment::LineTo(Point { x: x + r, y: y + h }),
                PathSegment::QuadTo {
                    control: Point { x, y: y + h },
                    to: Point { x, y: y + h - r },
                },
                PathSegment::LineTo(Point { x, y: y + r }),
                PathSegment::QuadTo {
                    control: Point { x, y },
                    to: Point { x: x + r, y },
                },
                PathSegment::Close,
            ],
            fill_rule: FillRule::NonZero,
        }
    }

    /// Create line path
    pub fn create_line_path(&self, start: Point, end: Point) -> VectorPath {
        use super::paths::{PathSegment, VectorPath};
        use krilla::paint::FillRule;

        VectorPath {
            segments: vec![
                PathSegment::MoveTo(start),
                PathSegment::LineTo(end),
            ],
            fill_rule: FillRule::NonZero,
        }
    }

    /// Create polygon path (closed)
    pub fn create_polygon_path(&self, points: &[Point]) -> VectorPath {
        use super::paths::{PathSegment, VectorPath};
        use krilla::paint::FillRule;

        if points.is_empty() {
            return VectorPath {
                segments: Vec::new(),
                fill_rule: FillRule::NonZero,
            };
        }

        let mut segments = vec![PathSegment::MoveTo(points[0])];
        
        for &point in &points[1..] {
            segments.push(PathSegment::LineTo(point));
        }
        
        segments.push(PathSegment::Close);

        VectorPath {
            segments,
            fill_rule: FillRule::NonZero,
        }
    }

    /// Create polyline path (open)
    pub fn create_polyline_path(&self, points: &[Point]) -> VectorPath {
        use super::paths::{PathSegment, VectorPath};
        use krilla::paint::FillRule;

        if points.is_empty() {
            return VectorPath {
                segments: Vec::new(),
                fill_rule: FillRule::NonZero,
            };
        }

        let mut segments = vec![PathSegment::MoveTo(points[0])];
        
        for &point in &points[1..] {
            segments.push(PathSegment::LineTo(point));
        }

        VectorPath {
            segments,
            fill_rule: FillRule::NonZero,
        }
    }

    /// Create star path
    pub fn create_star_path(&self, center: Point, outer_radius: f32, inner_radius: f32, points: u32) -> VectorPath {
        use super::paths::{PathSegment, VectorPath};
        use krilla::paint::FillRule;

        if points < 3 {
            return VectorPath {
                segments: Vec::new(),
                fill_rule: FillRule::NonZero,
            };
        }

        let mut segments = Vec::new();
        let angle_step = std::f32::consts::PI / points as f32;

        // Start at the first outer point
        let start_angle = -std::f32::consts::PI / 2.0; // Start at top
        let first_point = Point {
            x: center.x + outer_radius * start_angle.cos(),
            y: center.y + outer_radius * start_angle.sin(),
        };
        segments.push(PathSegment::MoveTo(first_point));

        for i in 0..points {
            let base_angle = start_angle + 2.0 * std::f32::consts::PI * i as f32 / points as f32;
            
            // Inner point
            let inner_angle = base_angle + angle_step;
            let inner_point = Point {
                x: center.x + inner_radius * inner_angle.cos(),
                y: center.y + inner_radius * inner_angle.sin(),
            };
            segments.push(PathSegment::LineTo(inner_point));
            
            // Outer point (next)
            let outer_angle = base_angle + 2.0 * angle_step;
            let outer_point = Point {
                x: center.x + outer_radius * outer_angle.cos(),
                y: center.y + outer_radius * outer_angle.sin(),
            };
            segments.push(PathSegment::LineTo(outer_point));
        }

        segments.push(PathSegment::Close);

        VectorPath {
            segments,
            fill_rule: FillRule::NonZero,
        }
    }

    /// Create regular polygon path
    pub fn create_regular_polygon_path(&self, center: Point, radius: f32, sides: u32) -> VectorPath {
        use super::paths::{PathSegment, VectorPath};
        use krilla::paint::FillRule;

        if sides < 3 {
            return VectorPath {
                segments: Vec::new(),
                fill_rule: FillRule::NonZero,
            };
        }

        let mut segments = Vec::new();
        let angle_step = 2.0 * std::f32::consts::PI / sides as f32;
        let start_angle = -std::f32::consts::PI / 2.0; // Start at top

        // Calculate first point
        let first_point = Point {
            x: center.x + radius * start_angle.cos(),
            y: center.y + radius * start_angle.sin(),
        };
        segments.push(PathSegment::MoveTo(first_point));

        // Add remaining points
        for i in 1..sides {
            let angle = start_angle + angle_step * i as f32;
            let point = Point {
                x: center.x + radius * angle.cos(),
                y: center.y + radius * angle.sin(),
            };
            segments.push(PathSegment::LineTo(point));
        }

        segments.push(PathSegment::Close);

        VectorPath {
            segments,
            fill_rule: FillRule::NonZero,
        }
    }

    /// Create arrow path
    pub fn create_arrow_path(&self, start: Point, end: Point, head_length: f32, head_width: f32) -> VectorPath {
        use super::paths::{PathSegment, VectorPath};
        use krilla::paint::FillRule;

        let dx = end.x - start.x;
        let dy = end.y - start.y;
        let length = (dx * dx + dy * dy).sqrt();
        
        if length == 0.0 {
            return VectorPath {
                segments: Vec::new(),
                fill_rule: FillRule::NonZero,
            };
        }

        let unit_x = dx / length;
        let unit_y = dy / length;
        let perp_x = -unit_y;
        let perp_y = unit_x;

        // Arrow head base point
        let head_base = Point {
            x: end.x - head_length * unit_x,
            y: end.y - head_length * unit_y,
        };

        // Arrow head corners
        let head_left = Point {
            x: head_base.x + (head_width / 2.0) * perp_x,
            y: head_base.y + (head_width / 2.0) * perp_y,
        };
        let head_right = Point {
            x: head_base.x - (head_width / 2.0) * perp_x,
            y: head_base.y - (head_width / 2.0) * perp_y,
        };

        VectorPath {
            segments: vec![
                PathSegment::MoveTo(start),
                PathSegment::LineTo(head_base),
                PathSegment::LineTo(head_left),
                PathSegment::LineTo(end),
                PathSegment::LineTo(head_right),
                PathSegment::LineTo(head_base),
                PathSegment::Close,
            ],
            fill_rule: FillRule::NonZero,
        }
    }
}

/// Shape utility functions
pub mod shape_utils {
    use super::*;

    /// Calculate bounding box for a set of points
    pub fn calculate_bounds(points: &[Point]) -> Option<Rectangle> {
        if points.is_empty() {
            return None;
        }

        let mut min_x = points[0].x;
        let mut max_x = points[0].x;
        let mut min_y = points[0].y;
        let mut max_y = points[0].y;

        for point in points {
            min_x = min_x.min(point.x);
            max_x = max_x.max(point.x);
            min_y = min_y.min(point.y);
            max_y = max_y.max(point.y);
        }

        Some(Rectangle {
            x: min_x,
            y: min_y,
            width: max_x - min_x,
            height: max_y - min_y,
        })
    }

    /// Generate points for a regular polygon
    pub fn regular_polygon_points(center: Point, radius: f32, sides: u32) -> Vec<Point> {
        if sides < 3 {
            return Vec::new();
        }

        let mut points = Vec::with_capacity(sides as usize);
        let angle_step = 2.0 * std::f32::consts::PI / sides as f32;
        let start_angle = -std::f32::consts::PI / 2.0;

        for i in 0..sides {
            let angle = start_angle + angle_step * i as f32;
            points.push(Point {
                x: center.x + radius * angle.cos(),
                y: center.y + radius * angle.sin(),
            });
        }

        points
    }

    /// Generate points for a star shape
    pub fn star_points(center: Point, outer_radius: f32, inner_radius: f32, points: u32) -> Vec<Point> {
        if points < 3 {
            return Vec::new();
        }

        let mut result = Vec::with_capacity((points * 2) as usize);
        let angle_step = std::f32::consts::PI / points as f32;
        let start_angle = -std::f32::consts::PI / 2.0;

        for i in 0..points {
            let base_angle = start_angle + 2.0 * std::f32::consts::PI * i as f32 / points as f32;
            
            // Outer point
            result.push(Point {
                x: center.x + outer_radius * base_angle.cos(),
                y: center.y + outer_radius * base_angle.sin(),
            });
            
            // Inner point
            let inner_angle = base_angle + angle_step;
            result.push(Point {
                x: center.x + inner_radius * inner_angle.cos(),
                y: center.y + inner_radius * inner_angle.sin(),
            });
        }

        result
    }
}