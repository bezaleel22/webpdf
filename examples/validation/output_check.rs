//! Output validation for WebPDF examples
//!
//! This module provides comprehensive output validation to ensure all examples
//! produce expected PDF outputs with correct structure and content.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::fs;
use serde::{Deserialize, Serialize};

/// Output validation result for a single example
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OutputResult {
    pub example_name: String,
    pub success: bool,
    pub output_file_exists: bool,
    pub output_file_size: Option<u64>,
    pub pdf_structure_valid: bool,
    pub content_analysis: ContentAnalysis,
    pub errors: Vec<String>,
    pub warnings: Vec<String>,
}

/// PDF content analysis
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ContentAnalysis {
    pub page_count: Option<u32>,
    pub has_text: bool,
    pub has_images: bool,
    pub has_graphics: bool,
    pub font_info: Vec<FontInfo>,
    pub structure_elements: Vec<String>,
    pub estimated_complexity: ComplexityLevel,
}

/// Font information found in PDF
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FontInfo {
    pub name: String,
    pub font_type: String,
    pub embedded: bool,
}

/// PDF complexity estimation
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum ComplexityLevel {
    Simple,      // Basic text and simple layouts
    Moderate,    // Tables, basic styling
    Complex,     // Advanced layouts, multiple fonts
    Advanced,    // Complex graphics, multi-page
}

/// Expected output specification
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OutputExpectation {
    pub min_file_size: Option<u64>,
    pub max_file_size: Option<u64>,
    pub expected_pages: Option<u32>,
    pub should_contain_text: bool,
    pub should_contain_images: bool,
    pub should_contain_graphics: bool,
    pub expected_fonts: Vec<String>,
    pub complexity_level: ComplexityLevel,
}

/// Output validator
pub struct OutputChecker {
    output_dir: PathBuf,
    expectations: HashMap<String, OutputExpectation>,
}

impl OutputChecker {
    /// Create a new output checker
    pub fn new<P: AsRef<Path>>(output_dir: P) -> Self {
        let output_dir = output_dir.as_ref().to_path_buf();
        let expectations = Self::create_default_expectations();
        
        Self {
            output_dir,
            expectations,
        }
    }

    /// Check outputs for all examples
    pub fn check_all_outputs(&self, example_names: &[String]) -> Result<HashMap<String, OutputResult>, Box<dyn std::error::Error>> {
        let mut results = HashMap::new();

        println!("📋 Checking outputs for {} examples", example_names.len());

        for example_name in example_names {
            println!("   Validating output: {}", example_name);
            let result = self.check_example_output(example_name)?;
            results.insert(example_name.clone(), result);
        }

        Ok(results)
    }

    /// Check output for a single example
    pub fn check_example_output(&self, example_name: &str) -> Result<OutputResult, Box<dyn std::error::Error>> {
        let mut result = OutputResult {
            example_name: example_name.to_string(),
            success: false,
            output_file_exists: false,
            output_file_size: None,
            pdf_structure_valid: false,
            content_analysis: ContentAnalysis {
                page_count: None,
                has_text: false,
                has_images: false,
                has_graphics: false,
                font_info: Vec::new(),
                structure_elements: Vec::new(),
                estimated_complexity: ComplexityLevel::Simple,
            },
            errors: Vec::new(),
            warnings: Vec::new(),
        };

        // Determine expected output filename
        let output_filename = self.get_expected_output_filename(example_name);
        let output_path = self.output_dir.join(&output_filename);

        // Check if output file exists
        result.output_file_exists = output_path.exists();
        if !result.output_file_exists {
            result.errors.push(format!("Output file not found: {}", output_filename));
            return Ok(result);
        }

        // Get file size
        match fs::metadata(&output_path) {
            Ok(metadata) => {
                result.output_file_size = Some(metadata.len());
                
                // Validate file size against expectations
                if let Some(expectation) = self.expectations.get(example_name) {
                    self.validate_file_size(metadata.len(), expectation, &mut result);
                }
            }
            Err(e) => {
                result.errors.push(format!("Failed to read file metadata: {}", e));
                return Ok(result);
            }
        }

        // Analyze PDF structure and content
        match self.analyze_pdf_content(&output_path) {
            Ok(analysis) => {
                result.content_analysis = analysis;
                result.pdf_structure_valid = true;
                
                // Validate against expectations
                if let Some(expectation) = self.expectations.get(example_name) {
                    self.validate_content(&result.content_analysis, expectation, &mut result);
                }
                
                result.success = result.errors.is_empty();
            }
            Err(e) => {
                result.errors.push(format!("PDF analysis failed: {}", e));
                result.pdf_structure_valid = false;
            }
        }

        Ok(result)
    }

    /// Get expected output filename for an example
    fn get_expected_output_filename(&self, example_name: &str) -> String {
        match example_name {
            "basic_usage" => "output.pdf".to_string(),
            "01_basic_document" => "basic_document.pdf".to_string(),
            "02_styled_text" => "styled_text.pdf".to_string(),
            "03_tables" => "tables.pdf".to_string(),
            "04_images" => "images.pdf".to_string(),
            "05_svg" => "svg_example.pdf".to_string(),
            "06_forms" => "interactive_charts.pdf".to_string(),
            "07_print_media" => "print_media_example.pdf".to_string(),
            "08_charts" => "charts_example.pdf".to_string(),
            "09_positioning" => "positioning_example.pdf".to_string(),
            "10_fonts" => "fonts_typography.pdf".to_string(),
            "11_layouts" => "layouts_example.pdf".to_string(),
            "13_multi_page" => "multi_page_example.pdf".to_string(),
            _ => format!("{}.pdf", example_name),
        }
    }

    /// Analyze PDF content (simplified implementation)
    fn analyze_pdf_content(&self, pdf_path: &Path) -> Result<ContentAnalysis, Box<dyn std::error::Error>> {
        // Read the PDF file
        let pdf_data = fs::read(pdf_path)?;
        
        // Basic PDF validation - check for PDF header
        if !pdf_data.starts_with(b"%PDF-") {
            return Err("Invalid PDF file - missing PDF header".into());
        }

        // Simple content analysis based on file content scanning
        let pdf_string = String::from_utf8_lossy(&pdf_data);
        
        let mut analysis = ContentAnalysis {
            page_count: None,
            has_text: false,
            has_images: false,
            has_graphics: false,
            font_info: Vec::new(),
            structure_elements: Vec::new(),
            estimated_complexity: ComplexityLevel::Simple,
        };

        // Estimate page count by counting page objects
        let page_count = pdf_string.matches("/Type /Page").count() as u32;
        analysis.page_count = Some(page_count.max(1)); // At least 1 page

        // Check for text content
        analysis.has_text = pdf_string.contains("/Type /Font") || 
                           pdf_string.contains("BT") || // Begin Text
                           pdf_string.contains("Tj") || // Show text
                           pdf_string.contains("TJ");   // Show text with glyph positioning

        // Check for images
        analysis.has_images = pdf_string.contains("/Type /XObject") && 
                             pdf_string.contains("/Subtype /Image");

        // Check for graphics
        analysis.has_graphics = pdf_string.contains(" l ") || // Line to
                               pdf_string.contains(" m ") || // Move to
                               pdf_string.contains(" c ") || // Curve to
                               pdf_string.contains(" re ");  // Rectangle

        // Extract font information (simplified)
        self.extract_font_info(&pdf_string, &mut analysis.font_info);

        // Detect structure elements
        self.detect_structure_elements(&pdf_string, &mut analysis.structure_elements);

        // Estimate complexity
        analysis.estimated_complexity = self.estimate_complexity(&analysis);

        Ok(analysis)
    }

    /// Extract font information from PDF content
    fn extract_font_info(&self, pdf_content: &str, font_info: &mut Vec<FontInfo>) {
        // Look for font dictionary entries (simplified)
        let common_fonts = [
            "Arial", "Helvetica", "Times", "Courier", "Symbol", "ZapfDingbats",
            "TimesNewRoman", "CourierNew", "ArialMT", "HelveticaNeue"
        ];

        for font_name in common_fonts {
            if pdf_content.contains(font_name) {
                font_info.push(FontInfo {
                    name: font_name.to_string(),
                    font_type: "Type1".to_string(), // Simplified assumption
                    embedded: pdf_content.contains(&format!("/FontFile")),
                });
            }
        }
    }

    /// Detect structural elements in PDF
    fn detect_structure_elements(&self, pdf_content: &str, elements: &mut Vec<String>) {
        let structure_patterns = [
            ("/Type /Catalog", "Document Catalog"),
            ("/Type /Pages", "Page Tree"),
            ("/Type /Page", "Page"),
            ("/Type /Font", "Font"),
            ("/Type /XObject", "External Object"),
            ("/Type /Pattern", "Pattern"),
            ("/Type /Shading", "Shading"),
            ("/Type /ExtGState", "Graphics State"),
        ];

        for (pattern, name) in structure_patterns {
            if pdf_content.contains(pattern) {
                elements.push(name.to_string());
            }
        }
    }

    /// Estimate PDF complexity based on content analysis
    fn estimate_complexity(&self, analysis: &ContentAnalysis) -> ComplexityLevel {
        let mut complexity_score = 0;

        // Base complexity from page count
        if let Some(pages) = analysis.page_count {
            complexity_score += pages as i32;
        }

        // Add complexity for content types
        if analysis.has_text { complexity_score += 1; }
        if analysis.has_images { complexity_score += 3; }
        if analysis.has_graphics { complexity_score += 2; }

        // Add complexity for fonts
        complexity_score += analysis.font_info.len() as i32;

        // Add complexity for structure elements
        complexity_score += (analysis.structure_elements.len() / 2) as i32;

        match complexity_score {
            0..=3 => ComplexityLevel::Simple,
            4..=8 => ComplexityLevel::Moderate,
            9..=15 => ComplexityLevel::Complex,
            _ => ComplexityLevel::Advanced,
        }
    }

    /// Validate file size against expectations
    fn validate_file_size(&self, file_size: u64, expectation: &OutputExpectation, result: &mut OutputResult) {
        if let Some(min_size) = expectation.min_file_size {
            if file_size < min_size {
                result.warnings.push(format!("File size {} is below expected minimum {}", file_size, min_size));
            }
        }

        if let Some(max_size) = expectation.max_file_size {
            if file_size > max_size {
                result.warnings.push(format!("File size {} exceeds expected maximum {}", file_size, max_size));
            }
        }
    }

    /// Validate content against expectations
    fn validate_content(&self, analysis: &ContentAnalysis, expectation: &OutputExpectation, result: &mut OutputResult) {
        // Check page count
        if let (Some(actual_pages), Some(expected_pages)) = (analysis.page_count, expectation.expected_pages) {
            if actual_pages != expected_pages {
                result.warnings.push(format!("Page count {} differs from expected {}", actual_pages, expected_pages));
            }
        }

        // Check content requirements
        if expectation.should_contain_text && !analysis.has_text {
            result.errors.push("Expected text content not found".to_string());
        }

        if expectation.should_contain_images && !analysis.has_images {
            result.warnings.push("Expected image content not found".to_string());
        }

        if expectation.should_contain_graphics && !analysis.has_graphics {
            result.warnings.push("Expected graphics content not found".to_string());
        }

        // Check complexity level
        if analysis.estimated_complexity != expectation.complexity_level {
            result.warnings.push(format!(
                "Complexity level {:?} differs from expected {:?}",
                analysis.estimated_complexity,
                expectation.complexity_level
            ));
        }
    }

    /// Create default expectations for known examples
    fn create_default_expectations() -> HashMap<String, OutputExpectation> {
        let mut expectations = HashMap::new();

        expectations.insert("basic_usage".to_string(), OutputExpectation {
            min_file_size: Some(1000), // At least 1KB
            max_file_size: Some(1_000_000), // At most 1MB
            expected_pages: Some(1),
            should_contain_text: true,
            should_contain_images: false,
            should_contain_graphics: false,
            expected_fonts: vec!["Arial".to_string()],
            complexity_level: ComplexityLevel::Simple,
        });

        expectations.insert("01_basic_document".to_string(), OutputExpectation {
            min_file_size: Some(2000),
            max_file_size: Some(500_000),
            expected_pages: Some(1),
            should_contain_text: true,
            should_contain_images: false,
            should_contain_graphics: false,
            expected_fonts: vec!["Arial".to_string()],
            complexity_level: ComplexityLevel::Moderate,
        });

        expectations.insert("03_tables".to_string(), OutputExpectation {
            min_file_size: Some(3000),
            max_file_size: Some(500_000),
            expected_pages: Some(1),
            should_contain_text: true,
            should_contain_images: false,
            should_contain_graphics: true,
            expected_fonts: vec!["Arial".to_string()],
            complexity_level: ComplexityLevel::Complex,
        });

        expectations.insert("13_multi_page".to_string(), OutputExpectation {
            min_file_size: Some(10000),
            max_file_size: Some(2_000_000),
            expected_pages: Some(6), // Cover + TOC + 4 content pages
            should_contain_text: true,
            should_contain_images: false,
            should_contain_graphics: true,
            expected_fonts: vec!["Times".to_string()],
            complexity_level: ComplexityLevel::Advanced,
        });

        expectations
    }

    /// Generate output validation report
    pub fn generate_report(&self, results: &HashMap<String, OutputResult>) -> String {
        let mut report = String::new();
        report.push_str("# Output Validation Report\n\n");

        let total = results.len();
        let successful = results.values().filter(|r| r.success).count();
        let with_outputs = results.values().filter(|r| r.output_file_exists).count();

        report.push_str("## Summary\n\n");
        report.push_str(&format!("- **Total Examples**: {}\n", total));
        report.push_str(&format!("- **Generated Outputs**: {} ({}%)\n", with_outputs, (with_outputs * 100) / total));
        report.push_str(&format!("- **Valid Outputs**: {} ({}%)\n\n", successful, (successful * 100) / total));

        // File size statistics
        let total_size: u64 = results.values()
            .filter_map(|r| r.output_file_size)
            .sum();
        let avg_size = if with_outputs > 0 { total_size / with_outputs as u64 } else { 0 };
        report.push_str(&format!("- **Total Output Size**: {} bytes\n", total_size));
        report.push_str(&format!("- **Average File Size**: {} bytes\n\n", avg_size));

        // Detailed results
        report.push_str("## Detailed Results\n\n");
        let mut sorted_results: Vec<_> = results.iter().collect();
        sorted_results.sort_by_key(|(name, _)| name.as_str());

        for (name, result) in sorted_results {
            let status = if result.success { "✅" } else if result.output_file_exists { "⚠️" } else { "❌" };
            report.push_str(&format!("### {} {}\n\n", status, name));
            
            if let Some(size) = result.output_file_size {
                report.push_str(&format!("- **File Size**: {} bytes\n", size));
            }
            
            if let Some(pages) = result.content_analysis.page_count {
                report.push_str(&format!("- **Page Count**: {}\n", pages));
            }
            
            report.push_str(&format!("- **Contains Text**: {}\n", if result.content_analysis.has_text { "✅" } else { "❌" }));
            report.push_str(&format!("- **Contains Images**: {}\n", if result.content_analysis.has_images { "✅" } else { "❌" }));
            report.push_str(&format!("- **Contains Graphics**: {}\n", if result.content_analysis.has_graphics { "✅" } else { "❌" }));
            report.push_str(&format!("- **Complexity**: {:?}\n", result.content_analysis.estimated_complexity));

            if !result.content_analysis.font_info.is_empty() {
                report.push_str("- **Fonts Used**:\n");
                for font in &result.content_analysis.font_info {
                    report.push_str(&format!("  - {} ({})\n", font.name, font.font_type));
                }
            }

            if !result.errors.is_empty() {
                report.push_str("- **Errors**:\n");
                for error in &result.errors {
                    report.push_str(&format!("  - {}\n", error));
                }
            }

            if !result.warnings.is_empty() {
                report.push_str("- **Warnings**:\n");
                for warning in &result.warnings {
                    report.push_str(&format!("  - {}\n", warning));
                }
            }

            report.push('\n');
        }

        report
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_output_checker_creation() {
        let temp_dir = std::env::temp_dir();
        let checker = OutputChecker::new(&temp_dir);
        assert_eq!(checker.output_dir, temp_dir);
    }

    #[test]
    fn test_complexity_levels() {
        assert_eq!(ComplexityLevel::Simple, ComplexityLevel::Simple);
        assert_ne!(ComplexityLevel::Simple, ComplexityLevel::Complex);
    }

    #[test]
    fn test_expected_output_filename() {
        let checker = OutputChecker::new(".");
        assert_eq!(checker.get_expected_output_filename("basic_usage"), "output.pdf");
        assert_eq!(checker.get_expected_output_filename("01_basic_document"), "basic_document.pdf");
        assert_eq!(checker.get_expected_output_filename("unknown"), "unknown.pdf");
    }
}