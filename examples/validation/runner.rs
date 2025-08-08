//! Example validation runner
//!
//! This is the main entry point for running comprehensive validation of all WebPDF examples.
//! It orchestrates compilation checks, output validation, and performance testing.

use std::collections::HashMap;
use std::path::PathBuf;
use std::time::Instant;
use serde::{Deserialize, Serialize};

use super::{
    compile_check::{CompileChecker, CompilationResult},
    output_check::{OutputChecker, OutputResult},
    performance_check::{PerformanceChecker, PerformanceResult, BenchmarkConfig},
    ValidationResult, ExampleValidator,
};

/// Comprehensive validation report
#[derive(Debug, Serialize, Deserialize)]
pub struct ValidationReport {
    pub timestamp: String,
    pub total_examples: usize,
    pub successful_examples: usize,
    pub failed_examples: usize,
    pub success_rate: f64,
    pub total_validation_time: std::time::Duration,
    pub summary: ValidationSummary,
    pub compilation_results: HashMap<String, CompilationResult>,
    pub output_results: HashMap<String, OutputResult>,
    pub performance_results: HashMap<String, PerformanceResult>,
    pub detailed_results: HashMap<String, ValidationResult>,
}

/// Validation summary statistics
#[derive(Debug, Serialize, Deserialize)]
pub struct ValidationSummary {
    pub compilation_success_rate: f64,
    pub output_success_rate: f64,
    pub performance_grade_distribution: HashMap<String, usize>,
    pub api_compatibility_breakdown: ApiCompatibilityBreakdown,
    pub feature_coverage: FeatureCoverage,
}

/// API compatibility breakdown
#[derive(Debug, Serialize, Deserialize)]
pub struct ApiCompatibilityBreakdown {
    pub legacy_api_count: usize,
    pub new_api_count: usize,
    pub mixed_api_count: usize,
    pub migration_required_count: usize,
}

/// Feature coverage analysis
#[derive(Debug, Serialize, Deserialize)]
pub struct FeatureCoverage {
    pub features_tested: HashMap<String, usize>,
    pub total_features: usize,
    pub coverage_percentage: f64,
}

/// Validation configuration
#[derive(Debug, Clone)]
pub struct ValidationConfig {
    pub examples_dir: PathBuf,
    pub output_dir: PathBuf,
    pub run_compilation_check: bool,
    pub run_output_validation: bool,
    pub run_performance_tests: bool,
    pub save_detailed_reports: bool,
    pub benchmark_config: BenchmarkConfig,
    pub timeout_minutes: u64,
}

impl Default for ValidationConfig {
    fn default() -> Self {
        Self {
            examples_dir: PathBuf::from("examples"),
            output_dir: PathBuf::from("."),
            run_compilation_check: true,
            run_output_validation: true,
            run_performance_tests: true,
            save_detailed_reports: true,
            benchmark_config: BenchmarkConfig::default(),
            timeout_minutes: 30,
        }
    }
}

/// Main validation runner
pub struct ValidationRunner {
    config: ValidationConfig,
}

impl ValidationRunner {
    /// Create a new validation runner
    pub fn new(config: ValidationConfig) -> Self {
        Self { config }
    }

    /// Create with default configuration
    pub fn default() -> Self {
        Self::new(ValidationConfig::default())
    }

    /// Run comprehensive validation of all examples
    pub fn run_all_validations(&self) -> Result<ValidationReport, Box<dyn std::error::Error>> {
        let start_time = Instant::now();
        
        println!("🚀 Starting comprehensive example validation");
        println!("⚙️  Configuration:");
        println!("   - Examples directory: {:?}", self.config.examples_dir);
        println!("   - Output directory: {:?}", self.config.output_dir);
        println!("   - Compilation check: {}", self.config.run_compilation_check);
        println!("   - Output validation: {}", self.config.run_output_validation);
        println!("   - Performance tests: {}", self.config.run_performance_tests);
        println!();

        // Step 1: Discover and analyze examples
        let mut example_validator = ExampleValidator::new(&self.config.examples_dir)?;
        let detailed_results = example_validator.validate_all()?;
        
        let example_names: Vec<String> = detailed_results.keys().cloned().collect();
        println!("📋 Discovered {} examples for validation", example_names.len());

        // Step 2: Compilation validation
        let compilation_results = if self.config.run_compilation_check {
            println!("\n🔧 Running compilation validation...");
            let checker = CompileChecker::new()?;
            checker.check_all_examples()?
        } else {
            HashMap::new()
        };

        // Step 3: Output validation (only for successfully compiled examples)
        let output_results = if self.config.run_output_validation {
            println!("\n📋 Running output validation...");
            let checker = OutputChecker::new(&self.config.output_dir);
            let compiled_examples: Vec<String> = compilation_results
                .iter()
                .filter_map(|(name, result)| if result.success { Some(name.clone()) } else { None })
                .collect();
            checker.check_all_outputs(&compiled_examples)?
        } else {
            HashMap::new()
        };

        // Step 4: Performance testing (only for examples with valid outputs)
        let performance_results = if self.config.run_performance_tests {
            println!("\n🚀 Running performance tests...");
            let checker = PerformanceChecker::new(self.config.benchmark_config.clone());
            let valid_examples: Vec<String> = output_results
                .iter()
                .filter_map(|(name, result)| if result.success { Some(name.clone()) } else { None })
                .collect();
            checker.test_all_examples(&valid_examples)?
        } else {
            HashMap::new()
        };

        let total_validation_time = start_time.elapsed();

        // Generate comprehensive report
        let report = self.generate_comprehensive_report(
            detailed_results,
            compilation_results,
            output_results,
            performance_results,
            total_validation_time,
        );

        // Save detailed reports if requested
        if self.config.save_detailed_reports {
            self.save_detailed_reports(&report)?;
        }

        println!("\n✅ Validation completed in {:?}", total_validation_time);
        println!("📊 Success rate: {:.1}%", report.success_rate * 100.0);

        Ok(report)
    }

    /// Generate comprehensive validation report
    fn generate_comprehensive_report(
        &self,
        detailed_results: HashMap<String, ValidationResult>,
        compilation_results: HashMap<String, CompilationResult>,
        output_results: HashMap<String, OutputResult>,
        performance_results: HashMap<String, PerformanceResult>,
        total_time: std::time::Duration,
    ) -> ValidationReport {
        let total_examples = detailed_results.len();
        let successful_examples = detailed_results.values().filter(|r| r.success).count();
        let failed_examples = total_examples - successful_examples;
        let success_rate = if total_examples > 0 {
            successful_examples as f64 / total_examples as f64
        } else {
            0.0
        };

        // Calculate compilation success rate
        let compilation_success_rate = if !compilation_results.is_empty() {
            compilation_results.values().filter(|r| r.success).count() as f64 / compilation_results.len() as f64
        } else {
            0.0
        };

        // Calculate output success rate
        let output_success_rate = if !output_results.is_empty() {
            output_results.values().filter(|r| r.success).count() as f64 / output_results.len() as f64
        } else {
            0.0
        };

        // Performance grade distribution
        let mut performance_grade_distribution = HashMap::new();
        for result in performance_results.values() {
            let grade = format!("{:?}", result.performance_grade);
            *performance_grade_distribution.entry(grade).or_insert(0) += 1;
        }

        // API compatibility breakdown
        let api_compatibility_breakdown = self.analyze_api_compatibility(&detailed_results);

        // Feature coverage analysis
        let feature_coverage = self.analyze_feature_coverage(&detailed_results);

        let summary = ValidationSummary {
            compilation_success_rate,
            output_success_rate,
            performance_grade_distribution,
            api_compatibility_breakdown,
            feature_coverage,
        };

        ValidationReport {
            timestamp: chrono::Utc::now().to_rfc3339(),
            total_examples,
            successful_examples,
            failed_examples,
            success_rate,
            total_validation_time: total_time,
            summary,
            compilation_results,
            output_results,
            performance_results,
            detailed_results,
        }
    }

    /// Analyze API compatibility across examples
    fn analyze_api_compatibility(&self, results: &HashMap<String, ValidationResult>) -> ApiCompatibilityBreakdown {
        let mut legacy_count = 0;
        let mut new_count = 0;
        let mut mixed_count = 0;
        let mut migration_required_count = 0;

        for result in results.values() {
            if result.api_compatibility.legacy_api_used && result.api_compatibility.new_api_used {
                mixed_count += 1;
            } else if result.api_compatibility.legacy_api_used {
                legacy_count += 1;
            } else if result.api_compatibility.new_api_used {
                new_count += 1;
            }

            if !result.api_compatibility.migration_required.is_empty() {
                migration_required_count += 1;
            }
        }

        ApiCompatibilityBreakdown {
            legacy_api_count: legacy_count,
            new_api_count: new_count,
            mixed_api_count: mixed_count,
            migration_required_count,
        }
    }

    /// Analyze feature coverage across examples
    fn analyze_feature_coverage(&self, results: &HashMap<String, ValidationResult>) -> FeatureCoverage {
        let mut features_tested = HashMap::new();

        for result in results.values() {
            for feature in &result.features_tested {
                *features_tested.entry(feature.clone()).or_insert(0) += 1;
            }
        }

        let total_features = features_tested.len();
        let coverage_percentage = if total_features > 0 {
            (features_tested.len() as f64 / 20.0) * 100.0 // Assuming 20 total possible features
        } else {
            0.0
        };

        FeatureCoverage {
            features_tested,
            total_features,
            coverage_percentage,
        }
    }

    /// Save detailed reports to files
    fn save_detailed_reports(&self, report: &ValidationReport) -> Result<(), Box<dyn std::error::Error>> {
        let timestamp = chrono::Utc::now().format("%Y%m%d_%H%M%S");
        
        // Save comprehensive JSON report
        let json_report = serde_json::to_string_pretty(report)?;
        std::fs::write(format!("validation_report_{}.json", timestamp), json_report)?;

        // Save individual reports
        if !report.compilation_results.is_empty() {
            let checker = CompileChecker::new()?;
            let compilation_report = checker.generate_report(&report.compilation_results);
            std::fs::write(format!("compilation_report_{}.md", timestamp), compilation_report)?;
        }

        if !report.output_results.is_empty() {
            let checker = OutputChecker::new(&self.config.output_dir);
            let output_report = checker.generate_report(&report.output_results);
            std::fs::write(format!("output_report_{}.md", timestamp), output_report)?;
        }

        if !report.performance_results.is_empty() {
            let checker = PerformanceChecker::default();
            let performance_report = checker.generate_report(&report.performance_results);
            std::fs::write(format!("performance_report_{}.md", timestamp), performance_report)?;
        }

        // Save comprehensive markdown report
        let markdown_report = self.generate_markdown_report(report);
        std::fs::write(format!("comprehensive_report_{}.md", timestamp), markdown_report)?;

        println!("📄 Detailed reports saved with timestamp: {}", timestamp);
        Ok(())
    }

    /// Generate markdown format comprehensive report
    fn generate_markdown_report(&self, report: &ValidationReport) -> String {
        let mut markdown = String::new();
        
        markdown.push_str("# WebPDF Examples Validation Report\n\n");
        markdown.push_str(&format!("**Generated:** {}\n", report.timestamp));
        markdown.push_str(&format!("**Total Validation Time:** {:?}\n\n", report.total_validation_time));

        // Executive Summary
        markdown.push_str("## Executive Summary\n\n");
        markdown.push_str(&format!("- **Total Examples**: {}\n", report.total_examples));
        markdown.push_str(&format!("- **Successful**: {} ({:.1}%)\n", report.successful_examples, report.success_rate * 100.0));
        markdown.push_str(&format!("- **Failed**: {} ({:.1}%)\n\n", report.failed_examples, (1.0 - report.success_rate) * 100.0));

        // Detailed Statistics
        markdown.push_str("## Validation Statistics\n\n");
        markdown.push_str(&format!("- **Compilation Success Rate**: {:.1}%\n", report.summary.compilation_success_rate * 100.0));
        markdown.push_str(&format!("- **Output Validation Success Rate**: {:.1}%\n", report.summary.output_success_rate * 100.0));
        markdown.push_str(&format!("- **Feature Coverage**: {:.1}%\n\n", report.summary.feature_coverage.coverage_percentage));

        // API Compatibility Analysis
        markdown.push_str("## API Compatibility Analysis\n\n");
        let api = &report.summary.api_compatibility_breakdown;
        markdown.push_str(&format!("- **Legacy API Examples**: {}\n", api.legacy_api_count));
        markdown.push_str(&format!("- **New API Examples**: {}\n", api.new_api_count));
        markdown.push_str(&format!("- **Mixed API Examples**: {}\n", api.mixed_api_count));
        markdown.push_str(&format!("- **Migration Required**: {}\n\n", api.migration_required_count));

        // Performance Grade Distribution
        if !report.summary.performance_grade_distribution.is_empty() {
            markdown.push_str("## Performance Grade Distribution\n\n");
            for (grade, count) in &report.summary.performance_grade_distribution {
                let percentage = (*count as f64 / report.total_examples as f64) * 100.0;
                markdown.push_str(&format!("- **{}**: {} ({:.1}%)\n", grade, count, percentage));
            }
            markdown.push('\n');
        }

        // Feature Coverage Details
        markdown.push_str("## Feature Coverage Details\n\n");
        let mut features: Vec<_> = report.summary.feature_coverage.features_tested.iter().collect();
        features.sort_by_key(|(_, count)| *count);
        features.reverse();

        for (feature, count) in features {
            markdown.push_str(&format!("- **{}**: {} examples\n", feature, count));
        }
        markdown.push('\n');

        // Recommendations
        markdown.push_str("## Recommendations\n\n");
        
        if report.summary.compilation_success_rate < 1.0 {
            markdown.push_str("### Compilation Issues\n");
            markdown.push_str("- Fix import errors by updating examples to use the new architecture APIs\n");
            markdown.push_str("- Add missing module exports to lib.rs\n");
            markdown.push_str("- Update deprecated API usage\n\n");
        }

        if api.migration_required_count > 0 {
            markdown.push_str("### Migration Required\n");
            markdown.push_str(&format!("- {} examples require migration to new APIs\n", api.migration_required_count));
            markdown.push_str("- Create migration examples showing the transition path\n");
            markdown.push_str("- Update documentation with migration guides\n\n");
        }

        if report.summary.feature_coverage.coverage_percentage < 80.0 {
            markdown.push_str("### Feature Coverage\n");
            markdown.push_str("- Add examples for missing features\n");
            markdown.push_str("- Enhance existing examples to demonstrate more capabilities\n");
            markdown.push_str("- Create comprehensive feature matrix\n\n");
        }

        markdown.push_str("---\n");
        markdown.push_str("*This report was generated automatically by the WebPDF example validation system.*\n");

        markdown
    }

    /// Run validation with custom filters
    pub fn run_filtered_validation(&self, example_filter: Vec<String>) -> Result<ValidationReport, Box<dyn std::error::Error>> {
        println!("🎯 Running filtered validation for {} examples", example_filter.len());
        
        // Implementation would filter examples and run validation only on selected ones
        // For now, delegate to the full validation
        self.run_all_validations()
    }

    /// Quick validation (compilation only)
    pub fn run_quick_validation(&self) -> Result<ValidationReport, Box<dyn std::error::Error>> {
        println!("⚡ Running quick validation (compilation only)");
        
        let mut config = self.config.clone();
        config.run_output_validation = false;
        config.run_performance_tests = false;
        
        let runner = ValidationRunner::new(config);
        runner.run_all_validations()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_validation_runner_creation() {
        let runner = ValidationRunner::default();
        assert_eq!(runner.config.examples_dir, PathBuf::from("examples"));
        assert!(runner.config.run_compilation_check);
    }

    #[test]
    fn test_validation_config_default() {
        let config = ValidationConfig::default();
        assert_eq!(config.examples_dir, PathBuf::from("examples"));
        assert_eq!(config.timeout_minutes, 30);
        assert!(config.save_detailed_reports);
    }
}