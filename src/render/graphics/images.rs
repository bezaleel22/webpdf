//! # Image Rendering Operations
//!
//! This module handles raster image loading, processing, and rendering using Krilla's image system.

use super::{GraphicsRenderer, Rectangle};
use crate::utils::{WebPdfError, WebPdfResult};
use krilla::geom::Point;
use krilla::surface::Surface;
use krilla::image::Image as KrillaImage;
use krilla::Data;

/// Raster image for rendering using Krilla's image system
#[derive(Debug, Clone)]
pub struct RasterImage {
    /// Krilla image instance
    pub krilla_image: KrillaImage,
    /// Original image format for reference
    pub format: ImageFormat,
    /// Image source information
    pub source: ImageSource,
}

/// Image format types
#[derive(Debug, Clone)]
pub enum ImageFormat {
    /// PNG format
    PNG,
    /// JPEG format
    JPEG,
    /// GIF format
    GIF,
    /// WebP format
    WebP,
    /// Raw RGBA data
    RGBA,
}

/// Image source information
#[derive(Debug, Clone)]
pub enum ImageSource {
    /// Image loaded from file path
    File(std::path::PathBuf),
    /// Image from raw data
    Data(Vec<u8>),
    /// Image from URL
    Url(String),
    /// Generated image
    Generated,
}

impl GraphicsRenderer {
    /// Render raster image using Krilla's image system
    /// Render raster image using Krilla's image system
    pub fn draw_image(&self, surface: &mut Surface<'_>, image: &RasterImage, dest_rect: Rectangle) -> WebPdfResult<()> {
        use krilla::geom::Size;
        
        // Create size for the destination rectangle
        let size = Size::from_wh(dest_rect.width, dest_rect.height)
            .ok_or_else(|| WebPdfError::RenderError { message: "Invalid image dimensions".to_string() })?;
        
        // Draw image with specified size (Krilla API: draw_image(image, size))
        surface.draw_image(image.krilla_image.clone(), size);
        
        Ok(())
    }
    /// Render image with original size at specified position
    pub fn draw_image_at(&self, surface: &mut Surface<'_>, image: &RasterImage, position: Point) -> WebPdfResult<()> {
        use krilla::geom::Size;
        
        // Get original image size
        let (width, height) = image.krilla_image.size();
        let size = Size::from_wh(width as f32, height as f32)
            .ok_or_else(|| WebPdfError::RenderError { message: "Invalid image dimensions".to_string() })?;
        
        // Draw image with original size (Krilla API: draw_image(image, size))
        surface.draw_image(image.krilla_image.clone(), size);
        Ok(())
    }

    /// Render image with uniform scaling
    pub fn draw_image_scaled(&self, surface: &mut Surface<'_>, image: &RasterImage, position: Point, scale: f32) -> WebPdfResult<()> {
        use krilla::geom::Size;
        
        // Get original image size and apply scaling
        let (width, height) = image.krilla_image.size();
        let scaled_width = width as f32 * scale;
        let scaled_height = height as f32 * scale;
        
        let size = Size::from_wh(scaled_width, scaled_height)
            .ok_or_else(|| WebPdfError::RenderError { message: "Invalid scaled image dimensions".to_string() })?;
        
        // Draw image with scaled size (Krilla API: draw_image(image, size))
        surface.draw_image(image.krilla_image.clone(), size);
        Ok(())
    }

    /// Create raster image from PNG data
    pub fn create_image_from_png(data: Vec<u8>, interpolate: bool) -> WebPdfResult<RasterImage> {
        let krilla_data = Data::from(data.clone());
        let krilla_image = KrillaImage::from_png(krilla_data, interpolate)
            .ok_or_else(|| WebPdfError::RenderError { message: "Failed to create PNG image".to_string() })?;
        
        Ok(RasterImage {
            krilla_image,
            format: ImageFormat::PNG,
            source: ImageSource::Data(data),
        })
    }

    /// Create raster image from JPEG data
    pub fn create_image_from_jpeg(data: Vec<u8>, interpolate: bool) -> WebPdfResult<RasterImage> {
        let krilla_data = Data::from(data.clone());
        let krilla_image = KrillaImage::from_jpeg(krilla_data, interpolate)
            .ok_or_else(|| WebPdfError::RenderError { message: "Failed to create JPEG image".to_string() })?;
        
        Ok(RasterImage {
            krilla_image,
            format: ImageFormat::JPEG,
            source: ImageSource::Data(data),
        })
    }

    /// Create raster image from GIF data
    pub fn create_image_from_gif(data: Vec<u8>, interpolate: bool) -> WebPdfResult<RasterImage> {
        let krilla_data = Data::from(data.clone());
        let krilla_image = KrillaImage::from_gif(krilla_data, interpolate)
            .ok_or_else(|| WebPdfError::RenderError { message: "Failed to create GIF image".to_string() })?;
        
        Ok(RasterImage {
            krilla_image,
            format: ImageFormat::GIF,
            source: ImageSource::Data(data),
        })
    }

    /// Create raster image from WebP data
    pub fn create_image_from_webp(data: Vec<u8>, interpolate: bool) -> WebPdfResult<RasterImage> {
        let krilla_data = Data::from(data.clone());
        let krilla_image = KrillaImage::from_webp(krilla_data, interpolate)
            .ok_or_else(|| WebPdfError::RenderError { message: "Failed to create WebP image".to_string() })?;
        
        Ok(RasterImage {
            krilla_image,
            format: ImageFormat::WebP,
            source: ImageSource::Data(data),
        })
    }

    /// Create raster image from RGBA pixels
    pub fn create_image_from_rgba(data: Vec<u8>, width: u32, height: u32) -> WebPdfResult<RasterImage> {
        let krilla_image = KrillaImage::from_rgba8(data.clone(), width, height);
        
        Ok(RasterImage {
            krilla_image,
            format: ImageFormat::RGBA,
            source: ImageSource::Data(data),
        })
    }

    /// Load image from file
    pub fn load_image_from_file(path: &std::path::Path, interpolate: bool) -> WebPdfResult<RasterImage> {
        let data = std::fs::read(path)
            .map_err(|e| WebPdfError::RenderError { message: format!("Failed to read image file: {}", e) })?;
        
        // Determine format from file extension
        let format = match path.extension().and_then(|ext| ext.to_str()) {
            Some("png") => ImageFormat::PNG,
            Some("jpg") | Some("jpeg") => ImageFormat::JPEG,
            Some("gif") => ImageFormat::GIF,
            Some("webp") => ImageFormat::WebP,
            _ => return Err(WebPdfError::RenderError { message: "Unsupported image format".to_string() }),
        };

        let krilla_data = Data::from(data.clone());
        let krilla_image = match format {
            ImageFormat::PNG => KrillaImage::from_png(krilla_data, interpolate),
            ImageFormat::JPEG => KrillaImage::from_jpeg(krilla_data, interpolate),
            ImageFormat::GIF => KrillaImage::from_gif(krilla_data, interpolate),
            ImageFormat::WebP => KrillaImage::from_webp(krilla_data, interpolate),
            ImageFormat::RGBA => return Err(WebPdfError::RenderError { message: "Cannot load RGBA from file".to_string() }),
        }.ok_or_else(|| WebPdfError::RenderError { message: "Failed to create image".to_string() })?;

        Ok(RasterImage {
            krilla_image,
            format,
            source: ImageSource::File(path.to_path_buf()),
        })
    }
}

impl RasterImage {
    /// Get image dimensions
    pub fn size(&self) -> (u32, u32) {
        self.krilla_image.size()
    }

    /// Get image width
    pub fn width(&self) -> u32 {
        self.size().0
    }

    /// Get image height
    pub fn height(&self) -> u32 {
        self.size().1
    }

    /// Get image aspect ratio
    pub fn aspect_ratio(&self) -> f32 {
        let (width, height) = self.size();
        width as f32 / height as f32
    }

    /// Calculate scaled size maintaining aspect ratio
    pub fn scaled_size_for_width(&self, target_width: f32) -> (f32, f32) {
        let aspect = self.aspect_ratio();
        (target_width, target_width / aspect)
    }

    /// Calculate scaled size maintaining aspect ratio
    pub fn scaled_size_for_height(&self, target_height: f32) -> (f32, f32) {
        let aspect = self.aspect_ratio();
        (target_height * aspect, target_height)
    }

    /// Calculate size to fit within bounds maintaining aspect ratio
    pub fn fit_size(&self, max_width: f32, max_height: f32) -> (f32, f32) {
        let (width, height) = self.size();
        let width = width as f32;
        let height = height as f32;
        
        let scale_x = max_width / width;
        let scale_y = max_height / height;
        let scale = scale_x.min(scale_y);
        
        (width * scale, height * scale)
    }

    /// Calculate size to fill bounds maintaining aspect ratio (may crop)
    pub fn fill_size(&self, target_width: f32, target_height: f32) -> (f32, f32) {
        let (width, height) = self.size();
        let width = width as f32;
        let height = height as f32;
        
        let scale_x = target_width / width;
        let scale_y = target_height / height;
        let scale = scale_x.max(scale_y);
        
        (width * scale, height * scale)
    }
}

/// Image loading utility functions
pub mod image_utils {
    use super::*;

    /// Load multiple images from a directory
    pub fn load_images_from_directory(
        dir_path: &std::path::Path,
        interpolate: bool,
    ) -> WebPdfResult<Vec<RasterImage>> {
        let mut images = Vec::new();
        
        if !dir_path.is_dir() {
            return Err(WebPdfError::RenderError { message: "Path is not a directory".to_string() });
        }

        let entries = std::fs::read_dir(dir_path)
            .map_err(|e| WebPdfError::RenderError { message: format!("Failed to read directory: {}", e) })?;

        for entry in entries {
            let entry = entry.map_err(|e| WebPdfError::RenderError { message: format!("Directory entry error: {}", e) })?;
            let path = entry.path();
            
            if path.is_file() && is_supported_image_format(&path) {
                match GraphicsRenderer::load_image_from_file(&path, interpolate) {
                    Ok(image) => images.push(image),
                    Err(e) => {
                        // Log error but continue with other images
                        eprintln!("Failed to load image {:?}: {}", path, e);
                    }
                }
            }
        }

        Ok(images)
    }

    /// Check if file extension indicates supported image format
    pub fn is_supported_image_format(path: &std::path::Path) -> bool {
        match path.extension().and_then(|ext| ext.to_str()) {
            Some(ext) => matches!(ext.to_lowercase().as_str(), "png" | "jpg" | "jpeg" | "gif" | "webp"),
            None => false,
        }
    }

    /// Get image format from file extension
    pub fn format_from_extension(path: &std::path::Path) -> Option<ImageFormat> {
        match path.extension().and_then(|ext| ext.to_str()) {
            Some("png") => Some(ImageFormat::PNG),
            Some("jpg") | Some("jpeg") => Some(ImageFormat::JPEG),
            Some("gif") => Some(ImageFormat::GIF),
            Some("webp") => Some(ImageFormat::WebP),
            _ => None,
        }
    }

    /// Create a solid color image
    pub fn create_solid_color_image(
        width: u32,
        height: u32,
        color: (u8, u8, u8, u8), // RGBA
    ) -> WebPdfResult<RasterImage> {
        let pixel_count = (width * height) as usize;
        let mut data = Vec::with_capacity(pixel_count * 4);
        
        for _ in 0..pixel_count {
            data.extend_from_slice(&[color.0, color.1, color.2, color.3]);
        }
        
        GraphicsRenderer::create_image_from_rgba(data, width, height)
    }

    /// Create a checkerboard pattern image
    pub fn create_checkerboard_image(
        width: u32,
        height: u32,
        square_size: u32,
        color1: (u8, u8, u8, u8),
        color2: (u8, u8, u8, u8),
    ) -> WebPdfResult<RasterImage> {
        let mut data = Vec::with_capacity((width * height * 4) as usize);
        
        for y in 0..height {
            for x in 0..width {
                let square_x = x / square_size;
                let square_y = y / square_size;
                let color = if (square_x + square_y) % 2 == 0 { color1 } else { color2 };
                data.extend_from_slice(&[color.0, color.1, color.2, color.3]);
            }
        }
        
        GraphicsRenderer::create_image_from_rgba(data, width, height)
    }
}