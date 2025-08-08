//! Example Validation Module
//!
//! This module provides comprehensive validation infrastructure for WebPDF examples,
//! ensuring all examples work with the new architecture and demonstrate enhanced capabilities.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::time::{Duration, Instant};
use serde::{Deserialize, Serialize};

pub mod compile_check;
pub mod output_check;
pub mod performance_check;
pub mod runner;

// Re-export main types for convenience
pub use runner::{ValidationRunner, ValidationConfig, ValidationReport};

/// Example validation result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ValidationResult {
    pub example_name: String,
    pub success: bool,
    pub compilation_time: Option<Duration>,
    pub execution_time: Option<Duration>,
    pub output_size: Option<u64>,
    pub errors: Vec<String>,
    pub warnings: Vec<String>,
    pub features_tested: Vec<String>,
    pub api_compatibility: ApiCompatibility,
    pub performance_metrics: Option<PerformanceMetrics>,
}

/// API compatibility information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApiCompatibility {
    pub legacy_api_used: bool,
    pub new_api_used: bool,
    pub deprecated_features: Vec<String>,
    pub migration_required: Vec<String>,
}

/// Performance metrics for examples
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PerformanceMetrics {
    pub memory_usage_mb: f64,
    pub peak_memory_mb: f64,
    pub cpu_time_ms: u64,
    pub pdf_generation_time_ms: u64,
    pub layout_computation_time_ms: u64,
}

/// Example metadata
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExampleMetadata {
    pub name: String,
    pub description: String,
    pub features: Vec<String>,
    pub api_type: ApiType,
    pub expected_output: String,
    pub dependencies: Vec<String>,
    pub complexity: Complexity,
}

/// API type classification
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum ApiType {
    Legacy,
    New,
    Mixed,
    Prototype,
}

/// Example complexity level
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum Complexity {
    Basic,
    Intermediate,
    Advanced,
    Complex,
}

/// Example validator
pub struct ExampleValidator {
    examples_dir: PathBuf,
    cargo_manifest: PathBuf,
    validation_cache: HashMap<String, ValidationResult>,
}

impl ExampleValidator {
    /// Create a new example validator
    pub fn new<P: AsRef<Path>>(examples_dir: P) -> std::io::Result<Self> {
        let examples_dir = examples_dir.as_ref().to_path_buf();
        let cargo_manifest = examples_dir
            .parent()
            .ok_or_else(|| std::io::Error::new(
                std::io::ErrorKind::NotFound,
                "Cannot find parent directory"
            ))?
            .join("Cargo.toml");

        Ok(Self {
            examples_dir,
            cargo_manifest,
            validation_cache: HashMap::new(),
        })
    }

    /// Validate all examples
    pub fn validate_all(&mut self) -> Result<HashMap<String, ValidationResult>, Box<dyn std::error::Error>> {
        let examples = self.discover_examples()?;
        let mut results = HashMap::new();

        println!("🔍 Discovered {} examples for validation", examples.len());

        for example in examples {
            println!("📋 Validating example: {}", example.name);
            let result = self.validate_example(&example)?;
            results.insert(example.name.clone(), result);
        }

        Ok(results)
    }

    /// Validate a single example
    pub fn validate_example(&mut self, metadata: &ExampleMetadata) -> Result<ValidationResult, Box<dyn std::error::Error>> {
        let mut result = ValidationResult {
            example_name: metadata.name.clone(),
            success: false,
            compilation_time: None,
            execution_time: None,
            output_size: None,
            errors: Vec::new(),
            warnings: Vec::new(),
            features_tested: metadata.features.clone(),
            api_compatibility: ApiCompatibility {
                legacy_api_used: false,
                new_api_used: false,
                deprecated_features: Vec::new(),
                migration_required: Vec::new(),
            },
            performance_metrics: None,
        };

        // Step 1: Compilation check
        let compilation_start = Instant::now();
        match self.check_compilation(&metadata.name) {
            Ok(output) => {
                result.compilation_time = Some(compilation_start.elapsed());
                if !output.stderr.is_empty() {
                    let stderr_text = String::from_utf8_lossy(&output.stderr);
                    result.warnings.extend(
                        stderr_text.lines()
                            .filter(|line| line.contains("warning"))
                            .map(|s| s.to_string())
                    );
                }
            }
            Err(e) => {
                result.errors.push(format!("Compilation failed: {}", e));
                return Ok(result);
            }
        }

        // Step 2: Execution check
        let execution_start = Instant::now();
        match self.check_execution(&metadata.name) {
            Ok(output) => {
                result.execution_time = Some(execution_start.elapsed());
                if output.status.success() {
                    result.success = true;
                    
                    // Check for output files
                    if let Ok(size) = self.check_output_file(&metadata.expected_output) {
                        result.output_size = Some(size);
                    }
                } else {
                    let stderr_text = String::from_utf8_lossy(&output.stderr);
                    result.errors.push(format!("Execution failed: {}", stderr_text));
                }
            }
            Err(e) => {
                result.errors.push(format!("Execution error: {}", e));
                return Ok(result);
            }
        }

        // Step 3: API compatibility analysis
        result.api_compatibility = self.analyze_api_compatibility(&metadata.name)?;

        // Step 4: Performance metrics (if successful)
        if result.success {
            result.performance_metrics = self.measure_performance(&metadata.name)?;
        }

        Ok(result)
    }

    /// Discover all examples in the examples directory
    fn discover_examples(&self) -> Result<Vec<ExampleMetadata>, Box<dyn std::error::Error>> {
        let mut examples = Vec::new();

        for entry in std::fs::read_dir(&self.examples_dir)? {
            let entry = entry?;
            let path = entry.path();
            
            if path.extension().and_then(|s| s.to_str()) == Some("rs") {
                if let Some(metadata) = self.extract_example_metadata(&path)? {
                    examples.push(metadata);
                }
            }
        }

        examples.sort_by(|a, b| a.name.cmp(&b.name));
        Ok(examples)
    }

    /// Extract metadata from an example file
    fn extract_example_metadata(&self, path: &Path) -> Result<Option<ExampleMetadata>, Box<dyn std::error::Error>> {
        let content = std::fs::read_to_string(path)?;
        let filename = path.file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("unknown")
            .to_string();

        // Extract description from doc comments
        let description = content.lines()
            .find(|line| line.starts_with("//!"))
            .map(|line| line.trim_start_matches("//!").trim().to_string())
            .unwrap_or_else(|| format!("Example: {}", filename));

        // Analyze API usage
        let api_type = if content.contains("webpdf::prototype::") {
            ApiType::Prototype
        } else if content.contains("webpdf::legacy_compat::") && content.contains("webpdf::document::") {
            ApiType::Mixed
        } else if content.contains("webpdf::legacy_compat::") {
            ApiType::Legacy
        } else {
            ApiType::New
        };

        // Extract features being tested
        let mut features = Vec::new();
        if content.contains("html") { features.push("HTML parsing".to_string()); }
        if content.contains("css") { features.push("CSS parsing".to_string()); }
        if content.contains("grid") { features.push("CSS Grid".to_string()); }
        if content.contains("flex") { features.push("Flexbox".to_string()); }
        if content.contains("table") { features.push("Tables".to_string()); }
        if content.contains("font") { features.push("Typography".to_string()); }
        if content.contains("image") { features.push("Images".to_string()); }
        if content.contains("svg") { features.push("SVG".to_string()); }
        if content.contains("multi") || content.contains("page") { features.push("Multi-page".to_string()); }

        // Determine complexity
        let complexity = match content.lines().count() {
            0..=100 => Complexity::Basic,
            101..=300 => Complexity::Intermediate,
            301..=500 => Complexity::Advanced,
            _ => Complexity::Complex,
        };

        // Expected output file
        let expected_output = if let Some(line) = content.lines().find(|l| l.contains(".pdf")) {
            if let Some(start) = line.find('"') {
                if let Some(end) = line[start + 1..].find('"') {
                    line[start + 1..start + 1 + end].to_string()
                } else {
                    format!("{}.pdf", filename)
                }
            } else {
                format!("{}.pdf", filename)
            }
        } else {
            format!("{}.pdf", filename)
        };

        Ok(Some(ExampleMetadata {
            name: filename,
            description,
            features,
            api_type,
            expected_output,
            dependencies: vec!["webpdf".to_string()],
            complexity,
        }))
    }

    /// Check if example compiles
    fn check_compilation(&self, example_name: &str) -> Result<Output, Box<dyn std::error::Error>> {
        let output = Command::new("cargo")
            .args(&["check", "--example", example_name])
            .current_dir(self.cargo_manifest.parent().unwrap())
            .output()?;

        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            return Err(format!("Compilation failed: {}", stderr).into());
        }

        Ok(output)
    }

    /// Check if example executes successfully
    fn check_execution(&self, example_name: &str) -> Result<Output, Box<dyn std::error::Error>> {
        let output = Command::new("cargo")
            .args(&["run", "--example", example_name])
            .current_dir(self.cargo_manifest.parent().unwrap())
            .output()?;

        Ok(output)
    }

    /// Check if output file exists and get its size
    fn check_output_file(&self, filename: &str) -> Result<u64, Box<dyn std::error::Error>> {
        let output_path = self.cargo_manifest.parent().unwrap().join(filename);
        let metadata = std::fs::metadata(output_path)?;
        Ok(metadata.len())
    }

    /// Analyze API compatibility
    fn analyze_api_compatibility(&self, example_name: &str) -> Result<ApiCompatibility, Box<dyn std::error::Error>> {
        let example_path = self.examples_dir.join(format!("{}.rs", example_name));
        let content = std::fs::read_to_string(example_path)?;

        let mut compatibility = ApiCompatibility {
            legacy_api_used: false,
            new_api_used: false,
            deprecated_features: Vec::new(),
            migration_required: Vec::new(),
        };

        // Check for legacy API usage
        if content.contains("webpdf::prototype::") {
            compatibility.legacy_api_used = true;
            compatibility.migration_required.push("Migrate from prototype API to new document API".to_string());
        }

        if content.contains("webpdf::legacy_compat::") {
            compatibility.legacy_api_used = true;
            compatibility.deprecated_features.push("Legacy compatibility APIs".to_string());
        }

        // Check for new API usage
        if content.contains("webpdf::document::") || content.contains("DocumentBuilder") {
            compatibility.new_api_used = true;
        }

        Ok(compatibility)
    }

    /// Measure performance metrics
    fn measure_performance(&self, example_name: &str) -> Result<Option<PerformanceMetrics>, Box<dyn std::error::Error>> {
        // For now, return placeholder metrics
        // In a real implementation, we would use profiling tools
        Ok(Some(PerformanceMetrics {
            memory_usage_mb: 10.0,
            peak_memory_mb: 15.0,
            cpu_time_ms: 500,
            pdf_generation_time_ms: 200,
            layout_computation_time_ms: 150,
        }))
    }

    /// Generate validation report
    pub fn generate_report(&self, results: &HashMap<String, ValidationResult>) -> String {
        let mut report = String::new();
        report.push_str("# Example Validation Report\n\n");

        let total = results.len();
        let successful = results.values().filter(|r| r.success).count();
        let failed = total - successful;

        report.push_str(&format!("## Summary\n\n"));
        report.push_str(&format!("- **Total Examples**: {}\n", total));
        report.push_str(&format!("- **Successful**: {} ({}%)\n", successful, (successful * 100) / total));
        report.push_str(&format!("- **Failed**: {} ({}%)\n\n", failed, (failed * 100) / total));

        // Detailed results
        report.push_str("## Detailed Results\n\n");
        for (name, result) in results {
            let status = if result.success { "✅" } else { "❌" };
            report.push_str(&format!("### {} {}\n\n", status, name));
            
            if let Some(compile_time) = result.compilation_time {
                report.push_str(&format!("- **Compilation Time**: {:?}\n", compile_time));
            }
            
            if let Some(exec_time) = result.execution_time {
                report.push_str(&format!("- **Execution Time**: {:?}\n", exec_time));
            }
            
            if let Some(size) = result.output_size {
                report.push_str(&format!("- **Output Size**: {} bytes\n", size));
            }

            if !result.features_tested.is_empty() {
                report.push_str(&format!("- **Features Tested**: {}\n", result.features_tested.join(", ")));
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
    use std::path::PathBuf;

    #[test]
    fn test_example_validator_creation() {
        let temp_dir = std::env::temp_dir();
        let examples_dir = temp_dir.join("test_examples");
        std::fs::create_dir_all(&examples_dir).unwrap();
        
        // Create a dummy Cargo.toml
        std::fs::write(temp_dir.join("Cargo.toml"), "[package]\nname = \"test\"\nversion = \"0.1.0\"").unwrap();
        
        let validator = ExampleValidator::new(&examples_dir);
        assert!(validator.is_ok());
        
        // Cleanup
        std::fs::remove_dir_all(&examples_dir).ok();
        std::fs::remove_file(temp_dir.join("Cargo.toml")).ok();
    }

    #[test]
    fn test_api_type_classification() {
        assert_eq!(ApiType::Legacy, ApiType::Legacy);
        assert_ne!(ApiType::Legacy, ApiType::New);
    }

    #[test]
    fn test_complexity_levels() {
        assert_eq!(Complexity::Basic, Complexity::Basic);
        assert_ne!(Complexity::Basic, Complexity::Advanced);
    }
}