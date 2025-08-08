//! Compilation validation for WebPDF examples
//!
//! This module provides comprehensive compilation checking to ensure all examples
//! compile successfully with the new architecture.

use std::collections::HashMap;
use std::process::{Command, Output};
use std::time::{Duration, Instant};
use serde::{Deserialize, Serialize};

/// Compilation result for a single example
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CompilationResult {
    pub example_name: String,
    pub success: bool,
    pub compilation_time: Duration,
    pub warnings: Vec<CompilationWarning>,
    pub errors: Vec<CompilationError>,
    pub dependencies_resolved: bool,
    pub feature_flags_valid: bool,
}

/// Compilation warning information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CompilationWarning {
    pub code: Option<String>,
    pub message: String,
    pub file: Option<String>,
    pub line: Option<u32>,
    pub column: Option<u32>,
}

/// Compilation error information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CompilationError {
    pub code: Option<String>,
    pub message: String,
    pub file: Option<String>,
    pub line: Option<u32>,
    pub column: Option<u32>,
    pub severity: ErrorSeverity,
}

/// Error severity levels
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum ErrorSeverity {
    Error,
    Fatal,
    ICE, // Internal Compiler Error
}

/// Compilation checker
pub struct CompileChecker {
    cargo_manifest: std::path::PathBuf,
    target_dir: std::path::PathBuf,
}

impl CompileChecker {
    /// Create a new compile checker
    pub fn new() -> std::io::Result<Self> {
        let current_dir = std::env::current_dir()?;
        let cargo_manifest = current_dir.join("Cargo.toml");
        let target_dir = current_dir.join("target");

        if !cargo_manifest.exists() {
            return Err(std::io::Error::new(
                std::io::ErrorKind::NotFound,
                "Cargo.toml not found in current directory"
            ));
        }

        Ok(Self {
            cargo_manifest,
            target_dir,
        })
    }

    /// Check compilation of all examples
    pub fn check_all_examples(&self) -> Result<HashMap<String, CompilationResult>, Box<dyn std::error::Error>> {
        let examples = self.discover_examples()?;
        let mut results = HashMap::new();

        println!("🔧 Checking compilation of {} examples", examples.len());

        for example_name in examples {
            println!("   Compiling example: {}", example_name);
            let result = self.check_example_compilation(&example_name)?;
            results.insert(example_name, result);
        }

        Ok(results)
    }

    /// Check compilation of a single example
    pub fn check_example_compilation(&self, example_name: &str) -> Result<CompilationResult, Box<dyn std::error::Error>> {
        let start_time = Instant::now();
        
        // Run cargo check for the specific example
        let output = Command::new("cargo")
            .args(&["check", "--example", example_name, "--message-format=json"])
            .current_dir(self.cargo_manifest.parent().unwrap())
            .output()?;

        let compilation_time = start_time.elapsed();
        let success = output.status.success();

        // Parse compilation output
        let (warnings, errors) = self.parse_compilation_output(&output)?;

        // Check if dependencies are resolved
        let dependencies_resolved = !errors.iter().any(|e| 
            e.message.contains("unresolved import") || 
            e.message.contains("could not find")
        );

        // Check if feature flags are valid
        let feature_flags_valid = !errors.iter().any(|e|
            e.message.contains("feature") && e.message.contains("not found")
        );

        Ok(CompilationResult {
            example_name: example_name.to_string(),
            success,
            compilation_time,
            warnings,
            errors,
            dependencies_resolved,
            feature_flags_valid,
        })
    }

    /// Clean compilation artifacts
    pub fn clean(&self) -> Result<(), Box<dyn std::error::Error>> {
        let output = Command::new("cargo")
            .args(&["clean"])
            .current_dir(self.cargo_manifest.parent().unwrap())
            .output()?;

        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            return Err(format!("Failed to clean: {}", stderr).into());
        }

        Ok(())
    }

    /// Check if specific feature combinations work
    pub fn check_feature_combinations(&self, example_name: &str) -> Result<Vec<CompilationResult>, Box<dyn std::error::Error>> {
        let feature_sets = vec![
            vec![], // No features
            vec!["default".to_string()],
            vec!["full".to_string()],
            vec!["svg".to_string()],
            vec!["fonts".to_string()],
            vec!["svg".to_string(), "fonts".to_string()],
        ];

        let mut results = Vec::new();

        for features in feature_sets {
            let result = self.check_with_features(example_name, &features)?;
            results.push(result);
        }

        Ok(results)
    }

    /// Check compilation with specific features
    fn check_with_features(&self, example_name: &str, features: &[String]) -> Result<CompilationResult, Box<dyn std::error::Error>> {
        let start_time = Instant::now();
        
        let mut args = vec!["check", "--example", example_name, "--message-format=json"];
        
        if !features.is_empty() {
            args.push("--features");
            let features_str = features.join(",");
            args.push(&features_str);
        }

        let output = Command::new("cargo")
            .args(&args)
            .current_dir(self.cargo_manifest.parent().unwrap())
            .output()?;

        let compilation_time = start_time.elapsed();
        let success = output.status.success();

        let (warnings, errors) = self.parse_compilation_output(&output)?;

        Ok(CompilationResult {
            example_name: format!("{}[{}]", example_name, features.join(",")),
            success,
            compilation_time,
            warnings,
            errors,
            dependencies_resolved: success,
            feature_flags_valid: success,
        })
    }

    /// Discover all examples in the project
    fn discover_examples(&self) -> Result<Vec<String>, Box<dyn std::error::Error>> {
        let examples_dir = self.cargo_manifest.parent().unwrap().join("examples");
        let mut examples = Vec::new();

        if examples_dir.exists() {
            for entry in std::fs::read_dir(examples_dir)? {
                let entry = entry?;
                let path = entry.path();
                
                if path.extension().and_then(|s| s.to_str()) == Some("rs") {
                    if let Some(name) = path.file_stem().and_then(|s| s.to_str()) {
                        examples.push(name.to_string());
                    }
                }
            }
        }

        examples.sort();
        Ok(examples)
    }

    /// Parse compilation output from JSON format
    fn parse_compilation_output(&self, output: &Output) -> Result<(Vec<CompilationWarning>, Vec<CompilationError>), Box<dyn std::error::Error>> {
        let mut warnings = Vec::new();
        let mut errors = Vec::new();

        let stdout = String::from_utf8_lossy(&output.stdout);
        let stderr = String::from_utf8_lossy(&output.stderr);

        // Parse JSON messages from stdout
        for line in stdout.lines() {
            if line.trim().is_empty() {
                continue;
            }

            if let Ok(message) = serde_json::from_str::<serde_json::Value>(line) {
                if let Some(reason) = message.get("reason").and_then(|r| r.as_str()) {
                    match reason {
                        "compiler-message" => {
                            if let Some(msg) = message.get("message") {
                                self.parse_compiler_message(msg, &mut warnings, &mut errors)?;
                            }
                        }
                        _ => {} // Ignore other message types
                    }
                }
            }
        }

        // If JSON parsing failed, fall back to stderr parsing
        if warnings.is_empty() && errors.is_empty() && !stderr.is_empty() {
            self.parse_stderr_output(&stderr, &mut warnings, &mut errors);
        }

        Ok((warnings, errors))
    }

    /// Parse a compiler message from JSON
    fn parse_compiler_message(
        &self,
        message: &serde_json::Value,
        warnings: &mut Vec<CompilationWarning>,
        errors: &mut Vec<CompilationError>,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let level = message.get("level")
            .and_then(|l| l.as_str())
            .unwrap_or("unknown");
        
        let text = message.get("message")
            .and_then(|m| m.as_str())
            .unwrap_or("Unknown message")
            .to_string();

        let code = message.get("code")
            .and_then(|c| c.get("code"))
            .and_then(|c| c.as_str())
            .map(|s| s.to_string());

        let span = message.get("spans")
            .and_then(|s| s.as_array())
            .and_then(|arr| arr.first());

        let (file, line, column) = if let Some(span) = span {
            let file = span.get("file_name")
                .and_then(|f| f.as_str())
                .map(|s| s.to_string());
            let line = span.get("line_start")
                .and_then(|l| l.as_u64())
                .map(|l| l as u32);
            let column = span.get("column_start")
                .and_then(|c| c.as_u64())
                .map(|c| c as u32);
            (file, line, column)
        } else {
            (None, None, None)
        };

        match level {
            "warning" => {
                warnings.push(CompilationWarning {
                    code,
                    message: text,
                    file,
                    line,
                    column,
                });
            }
            "error" => {
                errors.push(CompilationError {
                    code,
                    message: text,
                    file,
                    line,
                    column,
                    severity: ErrorSeverity::Error,
                });
            }
            _ => {} // Ignore other levels
        }

        Ok(())
    }

    /// Parse stderr output as fallback
    fn parse_stderr_output(&self, stderr: &str, warnings: &mut Vec<CompilationWarning>, errors: &mut Vec<CompilationError>) {
        for line in stderr.lines() {
            if line.contains("warning:") {
                warnings.push(CompilationWarning {
                    code: None,
                    message: line.to_string(),
                    file: None,
                    line: None,
                    column: None,
                });
            } else if line.contains("error:") {
                errors.push(CompilationError {
                    code: None,
                    message: line.to_string(),
                    file: None,
                    line: None,
                    column: None,
                    severity: ErrorSeverity::Error,
                });
            }
        }
    }

    /// Generate compilation report
    pub fn generate_report(&self, results: &HashMap<String, CompilationResult>) -> String {
        let mut report = String::new();
        report.push_str("# Compilation Validation Report\n\n");

        let total = results.len();
        let successful = results.values().filter(|r| r.success).count();
        let failed = total - successful;

        report.push_str("## Summary\n\n");
        report.push_str(&format!("- **Total Examples**: {}\n", total));
        report.push_str(&format!("- **Successfully Compiled**: {} ({}%)\n", successful, (successful * 100) / total));
        report.push_str(&format!("- **Failed to Compile**: {} ({}%)\n\n", failed, (failed * 100) / total));

        // Compilation times
        let avg_time = results.values()
            .map(|r| r.compilation_time.as_millis() as f64)
            .sum::<f64>() / total as f64;
        report.push_str(&format!("- **Average Compilation Time**: {:.2}ms\n\n", avg_time));

        // Detailed results
        report.push_str("## Detailed Results\n\n");
        let mut sorted_results: Vec<_> = results.iter().collect();
        sorted_results.sort_by_key(|(name, _)| name.as_str());

        for (name, result) in sorted_results {
            let status = if result.success { "✅" } else { "❌" };
            report.push_str(&format!("### {} {}\n\n", status, name));
            
            report.push_str(&format!("- **Compilation Time**: {:?}\n", result.compilation_time));
            report.push_str(&format!("- **Dependencies Resolved**: {}\n", if result.dependencies_resolved { "✅" } else { "❌" }));
            report.push_str(&format!("- **Feature Flags Valid**: {}\n", if result.feature_flags_valid { "✅" } else { "❌" }));

            if !result.warnings.is_empty() {
                report.push_str(&format!("- **Warnings** ({}):\n", result.warnings.len()));
                for warning in &result.warnings {
                    report.push_str(&format!("  - {}\n", warning.message));
                }
            }

            if !result.errors.is_empty() {
                report.push_str(&format!("- **Errors** ({}):\n", result.errors.len()));
                for error in &result.errors {
                    report.push_str(&format!("  - {}\n", error.message));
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
    fn test_compile_checker_creation() {
        // This test will only pass if run from the project root
        if std::path::Path::new("Cargo.toml").exists() {
            let checker = CompileChecker::new();
            assert!(checker.is_ok());
        }
    }

    #[test]
    fn test_error_severity_levels() {
        assert_eq!(ErrorSeverity::Error, ErrorSeverity::Error);
        assert_ne!(ErrorSeverity::Error, ErrorSeverity::Fatal);
    }

    #[test]
    fn test_compilation_result_creation() {
        let result = CompilationResult {
            example_name: "test".to_string(),
            success: true,
            compilation_time: Duration::from_millis(100),
            warnings: vec![],
            errors: vec![],
            dependencies_resolved: true,
            feature_flags_valid: true,
        };

        assert!(result.success);
        assert_eq!(result.example_name, "test");
    }
}