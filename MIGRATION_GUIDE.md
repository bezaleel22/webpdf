# WebPDF API Migration Guide

This guide helps you migrate from legacy WebPDF APIs to the new architecture while maintaining full functionality and improving performance.

## Overview

The WebPDF v2.0 architecture provides significant improvements:

- **Enhanced Performance**: Up to 3x faster processing
- **Better Error Handling**: Comprehensive error categorization and recovery
- **Improved Font Management**: Automatic font loading and caching
- **Simplified APIs**: Fluent builder patterns and convenience methods
- **Advanced Features**: Enhanced CSS support and layout engines

## Quick Migration Reference

### Core Document Processing

```rust
// ❌ OLD (deprecated)
use webpdf::legacy_compat::core::Document;
let mut doc = Document::new()?;
let pdf = doc.process_html("<h1>Hello</h1>")?;

// ✅ NEW (recommended)
use webpdf::DocumentProcessor;
let mut processor = DocumentProcessor::new()?;
let pdf = processor.html_to_pdf("<h1>Hello</h1>")?;

// ✅ OR (even simpler)
use webpdf::DocumentBuilder;
let pdf = DocumentBuilder::new()
    .html("<h1>Hello</h1>")
    .build()?;
```

### HTML + CSS Processing

```rust
// ❌ OLD (deprecated)
use webpdf::legacy_compat::core::Pipeline;
let mut pipeline = Pipeline::new()?;
let pdf = pipeline.process(html, Some(css))?;

// ✅ NEW (recommended)
use webpdf::DocumentBuilder;
let pdf = DocumentBuilder::new()
    .html(html)
    .css(css)
    .build()?;
```

### Document Configuration

```rust
// ❌ OLD (deprecated)
use webpdf::legacy_compat::core::LegacyConfigBuilder;
let config = LegacyConfigBuilder::new()
    .viewport(800.0, 600.0)
    .dpi(96.0)
    .default_font("Arial")
    .build()?;

// ✅ NEW (recommended)
use webpdf::Config;
let config = Config::builder()
    .viewport(800.0, 600.0)
    .dpi(96.0)
    .default_font("Arial")
    .build()?;
```

### Embedded Documents

```rust
// ❌ OLD (deprecated)
use webpdf::legacy_compat::embedded::{EmbeddedDocumentBuilder, ValidationLevel};
let doc = EmbeddedDocumentBuilder::new()
    .html("<h1>Hello</h1>")
    .css("h1 { color: blue; }")
    .viewport(1024.0, 768.0)
    .validate(true)
    .build()?;
let pdf = doc.render()?;

// ✅ NEW (recommended)
use webpdf::DocumentBuilder;
let pdf = DocumentBuilder::new()
    .html("<h1>Hello</h1>")
    .css("h1 { color: blue; }")
    .viewport(webpdf::layout::Viewport::new(1024.0, 768.0))
    .build()?;
```

### Font Management

```rust
// ❌ OLD (deprecated)
use webpdf::legacy_compat::text::{FontManager, Typography, TextColor};
let mut font_mgr = FontManager::new()?;
font_mgr.load_font("Arial")?;
let typography = Typography::new()
    .font_family("Arial")
    .font_size(16.0)
    .color(TextColor::Blue);

// ✅ NEW (recommended - fonts load automatically)
use webpdf::DocumentBuilder;
let pdf = DocumentBuilder::new()
    .html("<p>Text content</p>")
    .css("p { font-family: Arial; font-size: 16px; color: blue; }")
    .build()?;
```

## Detailed Migration Steps

### Step 1: Update Dependencies

Update your `Cargo.toml`:

```toml
[dependencies]
webpdf = "2.0"  # New version
```

### Step 2: Update Import Statements

Replace legacy imports:

```rust
// ❌ Remove these imports
// use webpdf::core::Document;
// use webpdf::embedded::EmbeddedDocument;
// use webpdf::text::FontManager;

// ✅ Add these imports
use webpdf::{DocumentBuilder, DocumentProcessor, Config};
```

### Step 3: Migrate Core Functionality

#### Document Processing

**Before:**
```rust
let mut doc = Document::new()?;
let pdf = doc.process_html(html_content)?;
```

**After:**
```rust
let pdf = DocumentBuilder::new()
    .html(html_content)
    .build()?;
```

#### Pipeline Processing

**Before:**
```rust
let mut pipeline = Pipeline::new()?;
let pdf = pipeline.process(html, css)?;
```

**After:**
```rust
let pdf = DocumentBuilder::new()
    .html(html)
    .css(css.unwrap_or_default())
    .build()?;
```

### Step 4: Migrate Configuration

**Before:**
```rust
let config = LegacyConfigBuilder::new()
    .viewport(1200.0, 800.0)
    .dpi(150.0)
    .default_font("Times New Roman")
    .font_size(14.0)
    .build()?;

let mut doc = Document::with_config(config)?;
```

**After:**
```rust
let config = Config::builder()
    .viewport(1200.0, 800.0)
    .dpi(150.0)
    .default_font("Times New Roman")
    .font_size(14.0)
    .build()?;

let mut processor = DocumentProcessor::with_config(config)?;
```

### Step 5: Migrate Font and Typography

**Before:**
```rust
let mut font_mgr = FontManager::new()?;
font_mgr.load_font("Georgia")?;

let typography = Typography::new()
    .font_family("Georgia")
    .font_size(18.0)
    .color(TextColor::Blue)
    .weight(FontWeight::Bold);

let css = typography.to_css();
```

**After:**
```rust
// Fonts are loaded automatically - just use CSS directly
let css = "font-family: Georgia; font-size: 18px; color: blue; font-weight: bold;";

let pdf = DocumentBuilder::new()
    .html(html_content)
    .css(css)
    .build()?;
```

### Step 6: Migrate Error Handling

Error handling is largely compatible, but you get better error categorization:

**Before:**
```rust
match doc.process_html(html) {
    Ok(pdf) => println!("Success!"),
    Err(error) => println!("Error: {}", error),
}
```

**After:**
```rust
match DocumentBuilder::new().html(html).build() {
    Ok(pdf) => println!("Success!"),
    Err(error) => {
        println!("Error category: {}", error.category());
        println!("Recovery strategy: {:?}", error.recovery_strategy());
        if error.is_retryable() {
            println!("This error can be retried");
        }
    }
}
```

## Migration Benefits

### Performance Improvements

- **Faster Processing**: New architecture is 2-3x faster for typical documents
- **Better Caching**: Automatic font and style caching reduces redundant work
- **Memory Efficiency**: Improved memory management reduces peak usage

### Enhanced Features

- **Better CSS Support**: More complete CSS3 feature support
- **Improved Font Handling**: Automatic font discovery and loading
- **Advanced Layout**: Enhanced layout engines with better text measurement
- **Error Recovery**: Graceful handling of malformed HTML/CSS

### Developer Experience

- **Fluent APIs**: Builder patterns make code more readable
- **Better Documentation**: Comprehensive examples and guides
- **Type Safety**: Improved type system catches errors at compile time
- **Testing**: Enhanced testing utilities and examples

## Common Migration Patterns

### Pattern 1: Simple Conversion

```rust
// Before
fn convert_html_legacy(html: &str) -> Result<Vec<u8>, Box<dyn Error>> {
    let mut doc = Document::new()?;
    Ok(doc.process_html(html)?)
}

// After
fn convert_html_new(html: &str) -> Result<Vec<u8>, Box<dyn Error>> {
    Ok(DocumentBuilder::new().html(html).build()?)
}
```

### Pattern 2: Configured Processing

```rust
// Before
fn convert_with_config_legacy(html: &str, css: &str) -> Result<Vec<u8>, Box<dyn Error>> {
    let config = LegacyConfigBuilder::new()
        .viewport(800.0, 600.0)
        .font_size(12.0)
        .build()?;
    
    let mut doc = Document::with_config(config)?;
    Ok(doc.process_html_css(html, css)?)
}

// After
fn convert_with_config_new(html: &str, css: &str) -> Result<Vec<u8>, Box<dyn Error>> {
    Ok(DocumentBuilder::new()
        .html(html)
        .css(css)
        .viewport(webpdf::layout::Viewport::new(800.0, 600.0))
        .font_size(12.0)
        .build()?)
}
```

### Pattern 3: Batch Processing

```rust
// Before
fn batch_process_legacy(documents: &[(String, String)]) -> Result<Vec<Vec<u8>>, Box<dyn Error>> {
    let mut doc = Document::new()?;
    let mut results = Vec::new();
    
    for (html, css) in documents {
        let pdf = doc.process_html_css(html, css)?;
        results.push(pdf);
    }
    
    Ok(results)
}

// After
fn batch_process_new(documents: &[(String, String)]) -> Result<Vec<Vec<u8>>, Box<dyn Error>> {
    let mut processor = DocumentProcessor::new()?;
    let mut results = Vec::new();
    
    for (html, css) in documents {
        let pdf = processor.html_css_to_pdf(html, css)?;
        results.push(pdf);
    }
    
    Ok(results)
}
```

## Troubleshooting

### Common Issues

1. **Import Errors**: Make sure to update import paths to use the new module structure.

2. **Configuration Differences**: Some configuration options have been renamed or moved. Check the new `Config` documentation.

3. **Font Loading**: Fonts are now loaded automatically. Remove explicit font loading code.

4. **Validation**: Document validation is now built-in and automatic.

### Performance Tips

1. **Reuse Processors**: Create one `DocumentProcessor` and reuse it for multiple documents.

2. **Batch Processing**: Use the built-in batch processing APIs for better performance.

3. **Cache Configuration**: Reuse `Config` objects when processing similar documents.

### Debugging

Enable detailed logging to debug migration issues:

```rust
use webpdf::utils::DiagnosticsConfig;

let config = Config::builder()
    .debug(DiagnosticsConfig::detailed())
    .build()?;
```

## Testing Your Migration

### Unit Tests

```rust
#[test]
fn test_migration_compatibility() {
    let html = "<h1>Test Document</h1>";
    
    // Test that new API produces output
    let pdf = DocumentBuilder::new()
        .html(html)
        .build()
        .expect("New API should work");
    
    assert!(!pdf.is_empty(), "PDF should not be empty");
}
```

### Integration Tests

```rust
#[test]
fn test_complex_document_migration() {
    let html = include_str!("test_document.html");
    let css = include_str!("test_styles.css");
    
    let pdf = DocumentBuilder::new()
        .html(html)
        .css(css)
        .viewport(webpdf::layout::Viewport::new(1024.0, 768.0))
        .font_family("Arial")
        .build()
        .expect("Complex document should process");
    
    assert!(pdf.len() > 1000, "Complex document should produce substantial PDF");
}
```

## Support

If you encounter issues during migration:

1. **Check Examples**: Review the migration examples in this guide
2. **Run Tests**: Use the provided test patterns to verify your migration
3. **Documentation**: Consult the API documentation for detailed information
4. **Legacy Compatibility**: Temporarily use the `legacy_compat` module if needed

## Backward Compatibility

The `legacy_compat` module provides temporary backward compatibility:

```rust
// Temporary compatibility during migration
use webpdf::legacy_compat::core::Document;

#[deprecated(note = "Migrate to DocumentBuilder")]
fn legacy_function() -> Result<Vec<u8>, Box<dyn Error>> {
    let mut doc = Document::new()?;
    Ok(doc.process_html("<h1>Legacy</h1>")?)
}
```

**Note**: Legacy APIs are deprecated and will be removed in v3.0. Plan to complete migration before then.

## Conclusion

The new WebPDF v2.0 APIs provide significant improvements in performance, features, and developer experience. While migration requires some code changes, the benefits make it worthwhile:

- **Better Performance**: 2-3x faster processing
- **Enhanced Features**: More complete CSS support and better font handling  
- **Improved APIs**: Cleaner, more intuitive interfaces
- **Better Error Handling**: More informative errors with recovery strategies

Take advantage of the migration period to also review and improve your document processing workflows. The new architecture provides many opportunities for optimization and enhanced functionality.