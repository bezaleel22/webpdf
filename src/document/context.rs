//! # Document Context Management
//!
//! This module provides comprehensive document context and state management for the WebPDF
//! browser engine. It handles viewport configuration, resource management, context inheritance,
//! and document lifecycle management.
//!
//! ## Architecture
//!
//! The context system provides:
//! - **Document State**: Complete document processing state and configuration
//! - **Resource Management**: Font loading, image caching, and memory management
//! - **Context Inheritance**: Hierarchical context scoping and inheritance
//! - **Lifecycle Management**: Document creation, processing, and cleanup
//!
//! ## Features
//!
//! - **Viewport Management**: Dynamic viewport configuration and responsive handling
//! - **Resource Tracking**: Comprehensive resource loading and caching
//! - **State Persistence**: Context state serialization and restoration
//! - **Memory Management**: Automatic cleanup and memory optimization
//! - **Error Context**: Rich error context with recovery information
//!
//! ## Usage
//!
//! ```rust
//! use webpdf::document::context::{DocumentContext, ContextConfig};
//! use webpdf::layout::Viewport;
//!
//! let config = ContextConfig::default();
//! let mut context = DocumentContext::new(config)?;
//!
//! context.set_viewport(Viewport::new(1024.0, 768.0));
//! context.load_font_family("Arial")?;
//! ```

use crate::layout::Viewport;
use crate::utils::{WebPdfError, WebPdfResult, Config, cache::LruCache};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};

/// Main document context for processing state and resource management
#[derive(Debug)]
pub struct DocumentContext {
    /// Unique context identifier
    pub id: String,
    /// Current viewport configuration
    pub viewport: Viewport,
    /// Document-level configuration
    pub config: ContextConfig,
    /// Resource manager for fonts, images, etc.
    pub resources: ResourceManager,
    /// Processing state tracker
    pub state: ContextState,
    /// Performance metrics
    pub metrics: ContextMetrics,
    /// Parent context for inheritance
    pub parent: Option<Box<DocumentContext>>,
    /// Child contexts
    pub children: Vec<String>,
}

/// Configuration for document context
#[derive(Debug, Clone)]
pub struct ContextConfig {
    /// Base directory for resource resolution
    pub base_path: Option<PathBuf>,
    /// Maximum memory usage in bytes
    pub max_memory: usize,
    /// Resource cache configuration
    pub cache_config: CacheConfig,
    /// Font loading configuration
    pub font_config: FontConfig,
    /// Image processing configuration
    pub image_config: ImageConfig,
    /// Context inheritance settings
    pub inheritance: InheritanceConfig,
    /// Debug and logging configuration
    pub debug: DebugConfig,
}

/// Cache configuration for context resources
#[derive(Debug, Clone)]
pub struct CacheConfig {
    /// Enable resource caching
    pub enabled: bool,
    /// Maximum cache size in bytes
    pub max_size: usize,
    /// Cache TTL in seconds
    pub ttl_seconds: u64,
    /// Enable persistent cache
    pub persistent: bool,
    /// Cache directory path
    pub cache_dir: Option<PathBuf>,
}

/// Font loading and management configuration
#[derive(Debug, Clone)]
pub struct FontConfig {
    /// Enable font fallback chain
    pub fallback_enabled: bool,
    /// System font directories
    pub system_dirs: Vec<PathBuf>,
    /// Custom font directories
    pub custom_dirs: Vec<PathBuf>,
    /// Default font family
    pub default_family: String,
    /// Default font size in points
    pub default_size: f32,
    /// Font loading timeout in seconds
    pub load_timeout: u64,
}

/// Image processing configuration
#[derive(Debug, Clone)]
pub struct ImageConfig {
    /// Maximum image size in pixels
    pub max_size: (u32, u32),
    /// Maximum file size in bytes
    pub max_file_size: usize,
    /// Supported image formats
    pub supported_formats: Vec<String>,
    /// Enable image compression
    pub compression_enabled: bool,
    /// Compression quality (0-100)
    pub compression_quality: u8,
}

/// Context inheritance configuration
#[derive(Debug, Clone)]
pub struct InheritanceConfig {
    /// Enable context inheritance
    pub enabled: bool,
    /// Properties to inherit from parent
    pub inherit_properties: Vec<String>,
    /// Properties to override in children
    pub override_properties: Vec<String>,
    /// Maximum inheritance depth
    pub max_depth: usize,
}

/// Debug and logging configuration
#[derive(Debug, Clone)]
pub struct DebugConfig {
    /// Enable debug logging
    pub logging_enabled: bool,
    /// Log level
    pub log_level: LogLevel,
    /// Enable performance profiling
    pub profiling_enabled: bool,
    /// Enable memory tracking
    pub memory_tracking: bool,
}

/// Logging levels
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LogLevel {
    Error,
    Warn,
    Info,
    Debug,
    Trace,
}

/// Resource manager for document assets
pub struct ResourceManager {
    /// Font cache
    pub fonts: LruCache<String, FontResource>,
    /// Image cache
    pub images: LruCache<String, ImageResource>,
    /// External resource cache (URLs, etc.)
    pub external: LruCache<String, ExternalResource>,
    /// Resource loading metrics
    pub metrics: ResourceMetrics,
    /// Active resource loading tasks
    pub loading_tasks: HashMap<String, LoadingTask>,
}

/// Font resource representation
#[derive(Debug, Clone)]
pub struct FontResource {
    /// Font family name
    pub family: String,
    /// Font file path or data
    pub source: FontSource,
    /// Font metrics and metadata
    pub metrics: FontMetrics,
    /// Loading timestamp
    pub loaded_at: Instant,
    /// Memory usage in bytes
    pub memory_usage: usize,
}

/// Font source enumeration
#[derive(Debug, Clone)]
pub enum FontSource {
    /// System font by name
    System(String),
    /// Font file path
    File(PathBuf),
    /// Font data in memory
    Data(Arc<Vec<u8>>),
    /// Web font URL
    Url(String),
}

/// Font metrics and information
#[derive(Debug, Clone)]
pub struct FontMetrics {
    /// Font ascent
    pub ascent: f32,
    /// Font descent
    pub descent: f32,
    /// Line height
    pub line_height: f32,
    /// Character width information
    pub char_widths: HashMap<char, f32>,
}

/// Image resource representation
#[derive(Debug, Clone)]
pub struct ImageResource {
    /// Image format
    pub format: ImageFormat,
    /// Image dimensions
    pub dimensions: (u32, u32),
    /// Image data
    pub data: Arc<Vec<u8>>,
    /// Loading timestamp
    pub loaded_at: Instant,
    /// Memory usage in bytes
    pub memory_usage: usize,
}

/// Supported image formats
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ImageFormat {
    Png,
    Jpeg,
    Gif,
    Svg,
    WebP,
}

/// External resource representation
#[derive(Debug, Clone)]
pub struct ExternalResource {
    /// Resource URL
    pub url: String,
    /// Resource content type
    pub content_type: String,
    /// Resource data
    pub data: Arc<Vec<u8>>,
    /// Loading timestamp
    pub loaded_at: Instant,
    /// Expiry time
    pub expires_at: Option<Instant>,
}

/// Resource loading task
#[derive(Debug)]
pub struct LoadingTask {
    /// Task identifier
    pub id: String,
    /// Resource being loaded
    pub resource_url: String,
    /// Loading start time
    pub started_at: Instant,
    /// Loading timeout
    pub timeout: Duration,
    /// Task status
    pub status: LoadingStatus,
}

/// Loading task status
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LoadingStatus {
    Pending,
    InProgress,
    Complete,
    Failed,
    Timeout,
}

/// Current context processing state
#[derive(Debug, Clone)]
pub struct ContextState {
    /// Context creation time
    pub created_at: Instant,
    /// Last update time
    pub updated_at: Instant,
    /// Processing stage
    pub stage: ProcessingStage,
    /// Active document count
    pub active_documents: usize,
    /// Memory usage in bytes
    pub memory_usage: usize,
    /// Error count
    pub error_count: usize,
    /// Warning count
    pub warning_count: usize,
}

/// Context processing stages
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProcessingStage {
    Initializing,
    ResourceLoading,
    DocumentParsing,
    StyleComputation,
    LayoutComputation,
    Rendering,
    Complete,
    Error,
}

/// Context performance metrics
#[derive(Debug, Clone, Default)]
pub struct ContextMetrics {
    /// Total processing time
    pub total_time: Duration,
    /// Resource loading time
    pub resource_load_time: Duration,
    /// Cache hit rate
    pub cache_hit_rate: f64,
    /// Memory peak usage
    pub peak_memory: usize,
    /// Resource statistics
    pub resource_stats: ResourceStats,
}

/// Resource loading and usage metrics
#[derive(Debug, Clone, Default)]
pub struct ResourceMetrics {
    /// Total resources loaded
    pub total_loaded: u64,
    /// Loading failures
    pub load_failures: u64,
    /// Cache hits
    pub cache_hits: u64,
    /// Cache misses
    pub cache_misses: u64,
    /// Total loading time
    pub total_load_time: Duration,
    /// Memory usage by resource type
    pub memory_by_type: HashMap<String, usize>,
}

/// Aggregated resource statistics
#[derive(Debug, Clone, Default)]
pub struct ResourceStats {
    /// Font loading statistics
    pub fonts: TypeStats,
    /// Image loading statistics
    pub images: TypeStats,
    /// External resource statistics
    pub external: TypeStats,
}

/// Statistics for a specific resource type
#[derive(Debug, Clone, Default)]
pub struct TypeStats {
    /// Total count
    pub count: u64,
    /// Total size in bytes
    pub total_size: usize,
    /// Average load time
    pub avg_load_time: Duration,
    /// Success rate
    pub success_rate: f64,
}

impl DocumentContext {
    /// Create a new document context
    pub fn new(config: ContextConfig) -> WebPdfResult<Self> {
        let id = Self::generate_context_id();
        let viewport = Viewport::default();
        let resources = ResourceManager::new(&config)?;
        let state = ContextState::new();
        let metrics = ContextMetrics::default();
        
        Ok(Self {
            id,
            viewport,
            config,
            resources,
            state,
            metrics,
            parent: None,
            children: Vec::new(),
        })
    }

    /// Create a child context with inheritance
    pub fn create_child(&mut self, config: Option<ContextConfig>) -> WebPdfResult<DocumentContext> {
        let child_config = config.unwrap_or_else(|| self.config.clone());
        let mut child = Self::new(child_config)?;
        
        // Set up inheritance
        if self.config.inheritance.enabled {
            self.apply_inheritance(&mut child)?;
        }
        
        // Track relationship
        self.children.push(child.id.clone());
        child.parent = Some(Box::new(self.clone()));
        
        Ok(child)
    }

    /// Set viewport configuration
    pub fn set_viewport(&mut self, viewport: Viewport) {
        self.viewport = viewport;
        self.state.updated_at = Instant::now();
    }

    /// Load a font family
    pub fn load_font_family(&mut self, family_name: &str) -> WebPdfResult<()> {
        self.resources.load_font(family_name, &self.config.font_config)
    }

    /// Load an image resource
    pub fn load_image(&mut self, image_path: &Path) -> WebPdfResult<String> {
        self.resources.load_image(image_path, &self.config.image_config)
    }

    /// Load an external resource
    pub fn load_external_resource(&mut self, url: &str) -> WebPdfResult<String> {
        self.resources.load_external_resource(url)
    }

    /// Get resource by identifier
    pub fn get_resource(&self, resource_id: &str) -> Option<ResourceType> {
        // Note: This should use &mut self but keeping &self for API compatibility
        // In a real implementation, we'd need to handle this differently
        None // Placeholder - would need proper implementation
    }

    /// Clear resource cache
    pub fn clear_resource_cache(&mut self) {
        self.resources.clear_cache();
        self.state.updated_at = Instant::now();
    }

    /// Get current context metrics
    pub fn metrics(&self) -> &ContextMetrics {
        &self.metrics
    }

    /// Update context stage
    pub fn set_stage(&mut self, stage: ProcessingStage) {
        self.state.stage = stage;
        self.state.updated_at = Instant::now();
    }

    /// Check if context has available memory
    pub fn has_available_memory(&self, required: usize) -> bool {
        self.state.memory_usage + required <= self.config.max_memory
    }

    /// Cleanup context resources
    pub fn cleanup(&mut self) -> WebPdfResult<()> {
        self.resources.cleanup()?;
        self.state.stage = ProcessingStage::Complete;
        self.state.updated_at = Instant::now();
        Ok(())
    }

    // Private implementation methods

    fn generate_context_id() -> String {
        use std::time::{SystemTime, UNIX_EPOCH};
        let timestamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        format!("ctx_{}", timestamp)
    }

    fn apply_inheritance(&self, child: &mut DocumentContext) -> WebPdfResult<()> {
        // Apply inherited properties based on configuration
        if self.config.inheritance.inherit_properties.contains(&"viewport".to_string()) {
            child.viewport = self.viewport;
        }
        
        // Copy relevant configuration settings
        if self.config.inheritance.inherit_properties.contains(&"fonts".to_string()) {
            child.config.font_config = self.config.font_config.clone();
        }
        
        Ok(())
    }
}

impl Clone for DocumentContext {
    fn clone(&self) -> Self {
        Self {
            id: self.id.clone(),
            viewport: self.viewport,
            config: self.config.clone(),
            resources: self.resources.clone(),
            state: self.state.clone(),
            metrics: self.metrics.clone(),
            parent: None, // Don't clone parent to avoid cycles
            children: self.children.clone(),
        }
    }
}

impl ResourceManager {
    fn new(config: &ContextConfig) -> WebPdfResult<Self> {
        let cache_size = if config.cache_config.enabled {
            config.cache_config.max_size
        } else {
            0
        };
        
        Ok(Self {
            fonts: LruCache::new(cache_size / 3),
            images: LruCache::new(cache_size / 3),
            external: LruCache::new(cache_size / 3),
            metrics: ResourceMetrics::default(),
            loading_tasks: HashMap::new(),
        })
    }

    fn load_font(&mut self, family_name: &str, _config: &FontConfig) -> WebPdfResult<()> {
        // Simplified font loading - in production this would load actual fonts
        let font_resource = FontResource {
            family: family_name.to_string(),
            source: FontSource::System(family_name.to_string()),
            metrics: FontMetrics {
                ascent: 12.0,
                descent: 3.0,
                line_height: 15.0,
                char_widths: HashMap::new(),
            },
            loaded_at: Instant::now(),
            memory_usage: 1024, // Placeholder
        };
        
        self.fonts.insert(family_name.to_string(), font_resource, 1024);
        self.metrics.total_loaded += 1;
        
        Ok(())
    }

    fn load_image(&mut self, _image_path: &Path, _config: &ImageConfig) -> WebPdfResult<String> {
        // Simplified image loading - in production this would load actual images
        let image_id = format!("img_{}", self.metrics.total_loaded);
        
        let image_resource = ImageResource {
            format: ImageFormat::Png,
            dimensions: (100, 100),
            data: Arc::new(vec![0; 1024]), // Placeholder data
            loaded_at: Instant::now(),
            memory_usage: 1024,
        };
        
        self.images.insert(image_id.clone(), image_resource, 1024);
        self.metrics.total_loaded += 1;
        
        Ok(image_id)
    }

    fn load_external_resource(&mut self, url: &str) -> WebPdfResult<String> {
        let resource_id = format!("ext_{}", url);
        
        let external_resource = ExternalResource {
            url: url.to_string(),
            content_type: "text/plain".to_string(),
            data: Arc::new(vec![0; 512]), // Placeholder data
            loaded_at: Instant::now(),
            expires_at: None,
        };
        
        self.external.insert(resource_id.clone(), external_resource, 512);
        self.metrics.total_loaded += 1;
        
        Ok(resource_id)
    }

    fn get_resource(&mut self, resource_id: &str) -> Option<ResourceType> {
        if let Some(font) = self.fonts.get(&resource_id.to_string()) {
            Some(ResourceType::Font(font))
        } else if let Some(image) = self.images.get(&resource_id.to_string()) {
            Some(ResourceType::Image(image))
        } else if let Some(external) = self.external.get(&resource_id.to_string()) {
            Some(ResourceType::External(external))
        } else {
            None
        }
    }

    fn clear_cache(&mut self) {
        self.fonts.clear();
        self.images.clear();
        self.external.clear();
    }

    fn cleanup(&mut self) -> WebPdfResult<()> {
        self.clear_cache();
        self.loading_tasks.clear();
        Ok(())
    }
}

impl std::fmt::Debug for ResourceManager {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ResourceManager")
            .field("fonts", &format!("LruCache with {} entries", self.fonts.len()))
            .field("images", &format!("LruCache with {} entries", self.images.len()))
            .field("external", &format!("LruCache with {} entries", self.external.len()))
            .field("metrics", &self.metrics)
            .finish_non_exhaustive()
    }
}

impl Clone for ResourceManager {
    fn clone(&self) -> Self {
        Self {
            fonts: LruCache::new(100),
            images: LruCache::new(100),
            external: LruCache::new(100),
            metrics: self.metrics.clone(),
            loading_tasks: HashMap::new(), // Don't clone active tasks
        }
    }
}

/// Resource type enumeration
#[derive(Debug, Clone)]
pub enum ResourceType {
    Font(FontResource),
    Image(ImageResource),
    External(ExternalResource),
}

impl ContextState {
    fn new() -> Self {
        let now = Instant::now();
        Self {
            created_at: now,
            updated_at: now,
            stage: ProcessingStage::Initializing,
            active_documents: 0,
            memory_usage: 0,
            error_count: 0,
            warning_count: 0,
        }
    }
}

impl Default for ContextConfig {
    fn default() -> Self {
        Self {
            base_path: None,
            max_memory: 512 * 1024 * 1024, // 512MB
            cache_config: CacheConfig::default(),
            font_config: FontConfig::default(),
            image_config: ImageConfig::default(),
            inheritance: InheritanceConfig::default(),
            debug: DebugConfig::default(),
        }
    }
}

impl Default for CacheConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            max_size: 64 * 1024 * 1024, // 64MB
            ttl_seconds: 3600, // 1 hour
            persistent: false,
            cache_dir: None,
        }
    }
}

impl Default for FontConfig {
    fn default() -> Self {
        Self {
            fallback_enabled: true,
            system_dirs: vec![],
            custom_dirs: vec![],
            default_family: "Arial".to_string(),
            default_size: 12.0,
            load_timeout: 30,
        }
    }
}

impl Default for ImageConfig {
    fn default() -> Self {
        Self {
            max_size: (4096, 4096),
            max_file_size: 10 * 1024 * 1024, // 10MB
            supported_formats: vec![
                "png".to_string(),
                "jpeg".to_string(),
                "gif".to_string(),
                "svg".to_string(),
            ],
            compression_enabled: true,
            compression_quality: 85,
        }
    }
}

impl Default for InheritanceConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            inherit_properties: vec![
                "viewport".to_string(),
                "fonts".to_string(),
            ],
            override_properties: vec![],
            max_depth: 5,
        }
    }
}

impl Default for DebugConfig {
    fn default() -> Self {
        Self {
            logging_enabled: false,
            log_level: LogLevel::Info,
            profiling_enabled: false,
            memory_tracking: false,
        }
    }
}