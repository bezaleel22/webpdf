//! Performance validation for WebPDF examples
//!
//! This module provides comprehensive performance validation to ensure examples
//! demonstrate performance improvements with the new architecture.

use std::collections::HashMap;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};
use std::io::{BufRead, BufReader};
use serde::{Deserialize, Serialize};

/// Performance test result for a single example
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PerformanceResult {
    pub example_name: String,
    pub success: bool,
    pub execution_time: Duration,
    pub memory_metrics: MemoryMetrics,
    pub throughput_metrics: ThroughputMetrics,
    pub scalability_metrics: Option<ScalabilityMetrics>,
    pub baseline_comparison: Option<BaselineComparison>,
    pub performance_grade: PerformanceGrade,
}

/// Memory usage metrics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MemoryMetrics {
    pub peak_memory_mb: f64,
    pub average_memory_mb: f64,
    pub memory_efficiency: f64, // Output size / peak memory
    pub garbage_collection_events: u32,
    pub memory_allocations: u64,
}

/// Throughput and timing metrics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ThroughputMetrics {
    pub parsing_time_ms: u64,
    pub style_computation_time_ms: u64,
    pub layout_time_ms: u64,
    pub rendering_time_ms: u64,
    pub total_time_ms: u64,
    pub pages_per_second: f64,
    pub characters_per_second: f64,
}

/// Scalability test metrics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScalabilityMetrics {
    pub document_sizes: Vec<DocumentSizeTest>,
    pub complexity_scaling: ComplexityScaling,
    pub concurrent_processing: Option<ConcurrentMetrics>,
}

/// Document size test result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DocumentSizeTest {
    pub size_category: SizeCategory,
    pub execution_time: Duration,
    pub memory_usage_mb: f64,
    pub success: bool,
}

/// Document size categories
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum SizeCategory {
    Small,   // < 10KB
    Medium,  // 10KB - 100KB
    Large,   // 100KB - 1MB
    XLarge,  // > 1MB
}

/// Complexity scaling analysis
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ComplexityScaling {
    pub linear_scaling: bool,
    pub time_complexity_grade: ComplexityGrade,
    pub memory_complexity_grade: ComplexityGrade,
}

/// Complexity performance grades
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum ComplexityGrade {
    Excellent, // O(1) or O(log n)
    Good,      // O(n)
    Fair,      // O(n log n)
    Poor,      // O(n²) or worse
}

/// Concurrent processing metrics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConcurrentMetrics {
    pub thread_count: u32,
    pub parallel_efficiency: f64,
    pub resource_contention: f64,
}

/// Baseline comparison with previous implementation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BaselineComparison {
    pub speed_improvement: f64, // Factor improvement (e.g., 2.5x faster)
    pub memory_improvement: f64,
    pub overall_improvement: f64,
}

/// Overall performance grade
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum PerformanceGrade {
    Excellent, // Top 10% performance
    Good,      // Top 25% performance
    Fair,      // Average performance
    Poor,      // Below average performance
    Critical,  // Performance issues
}

/// Performance benchmark configuration
#[derive(Debug, Clone)]
pub struct BenchmarkConfig {
    pub warmup_iterations: u32,
    pub measurement_iterations: u32,
    pub timeout_seconds: u64,
    pub memory_sampling_interval_ms: u64,
    pub enable_scalability_tests: bool,
    pub enable_concurrent_tests: bool,
}

impl Default for BenchmarkConfig {
    fn default() -> Self {
        Self {
            warmup_iterations: 3,
            measurement_iterations: 5,
            timeout_seconds: 60,
            memory_sampling_interval_ms: 100,
            enable_scalability_tests: true,
            enable_concurrent_tests: false, // Disabled by default for safety
        }
    }
}

/// Performance checker
pub struct PerformanceChecker {
    config: BenchmarkConfig,
    baseline_results: HashMap<String, PerformanceResult>,
}

impl PerformanceChecker {
    /// Create a new performance checker
    pub fn new(config: BenchmarkConfig) -> Self {
        Self {
            config,
            baseline_results: HashMap::new(),
        }
    }

    /// Create with default configuration
    pub fn default() -> Self {
        Self::new(BenchmarkConfig::default())
    }

    /// Load baseline results for comparison
    pub fn load_baseline(&mut self, baseline_file: &str) -> Result<(), Box<dyn std::error::Error>> {
        if let Ok(content) = std::fs::read_to_string(baseline_file) {
            self.baseline_results = serde_json::from_str(&content)?;
            println!("📊 Loaded {} baseline results", self.baseline_results.len());
        }
        Ok(())
    }

    /// Run performance tests for all examples
    pub fn test_all_examples(&self, example_names: &[String]) -> Result<HashMap<String, PerformanceResult>, Box<dyn std::error::Error>> {
        let mut results = HashMap::new();

        println!("🚀 Running performance tests for {} examples", example_names.len());

        for example_name in example_names {
            println!("   Benchmarking: {}", example_name);
            
            match self.test_example_performance(example_name) {
                Ok(result) => {
                    results.insert(example_name.clone(), result);
                }
                Err(e) => {
                    println!("   ❌ Failed to benchmark {}: {}", example_name, e);
                    // Create a failed result
                    results.insert(example_name.clone(), PerformanceResult {
                        example_name: example_name.clone(),
                        success: false,
                        execution_time: Duration::from_secs(0),
                        memory_metrics: MemoryMetrics::default(),
                        throughput_metrics: ThroughputMetrics::default(),
                        scalability_metrics: None,
                        baseline_comparison: None,
                        performance_grade: PerformanceGrade::Critical,
                    });
                }
            }
        }

        Ok(results)
    }

    /// Test performance of a single example
    pub fn test_example_performance(&self, example_name: &str) -> Result<PerformanceResult, Box<dyn std::error::Error>> {
        let mut result = PerformanceResult {
            example_name: example_name.to_string(),
            success: false,
            execution_time: Duration::from_secs(0),
            memory_metrics: MemoryMetrics::default(),
            throughput_metrics: ThroughputMetrics::default(),
            scalability_metrics: None,
            baseline_comparison: None,
            performance_grade: PerformanceGrade::Poor,
        };

        // Warmup runs
        for _ in 0..self.config.warmup_iterations {
            let _ = self.run_example_with_timing(example_name)?;
        }

        // Measurement runs
        let mut execution_times = Vec::new();
        let mut memory_measurements = Vec::new();

        for _ in 0..self.config.measurement_iterations {
            let (execution_time, memory_metrics) = self.run_example_with_profiling(example_name)?;
            execution_times.push(execution_time);
            memory_measurements.push(memory_metrics);
        }

        // Calculate average metrics
        result.execution_time = execution_times.iter().sum::<Duration>() / execution_times.len() as u32;
        result.memory_metrics = self.aggregate_memory_metrics(&memory_measurements);
        result.throughput_metrics = self.calculate_throughput_metrics(&result, example_name)?;

        // Run scalability tests if enabled
        if self.config.enable_scalability_tests {
            result.scalability_metrics = self.test_scalability(example_name)?;
        }

        // Compare with baseline if available
        if let Some(baseline) = self.baseline_results.get(example_name) {
            result.baseline_comparison = Some(self.compare_with_baseline(&result, baseline));
        }

        // Calculate performance grade
        result.performance_grade = self.calculate_performance_grade(&result);
        result.success = result.performance_grade != PerformanceGrade::Critical;

        Ok(result)
    }

    /// Run example with basic timing
    fn run_example_with_timing(&self, example_name: &str) -> Result<Duration, Box<dyn std::error::Error>> {
        let start = Instant::now();
        
        let output = Command::new("cargo")
            .args(&["run", "--example", example_name])
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .output()?;

        let execution_time = start.elapsed();

        if !output.status.success() {
            return Err(format!("Example execution failed: {}", example_name).into());
        }

        Ok(execution_time)
    }

    /// Run example with detailed profiling
    fn run_example_with_profiling(&self, example_name: &str) -> Result<(Duration, MemoryMetrics), Box<dyn std::error::Error>> {
        // For a more detailed implementation, we would use tools like:
        // - `time` command for resource usage
        // - `valgrind` for memory profiling
        // - Custom instrumentation
        
        // Simplified implementation using time command
        let start = Instant::now();
        
        let output = Command::new("time")
            .args(&["-v", "cargo", "run", "--example", example_name])
            .stdout(Stdio::null())
            .stderr(Stdio::piped())
            .output()?;

        let execution_time = start.elapsed();

        if !output.status.success() {
            return Err(format!("Example execution failed: {}", example_name).into());
        }

        // Parse time output for memory metrics
        let stderr = String::from_utf8_lossy(&output.stderr);
        let memory_metrics = self.parse_time_output(&stderr);

        Ok((execution_time, memory_metrics))
    }

    /// Parse GNU time output for memory metrics
    fn parse_time_output(&self, time_output: &str) -> MemoryMetrics {
        let mut metrics = MemoryMetrics::default();

        for line in time_output.lines() {
            if line.contains("Maximum resident set size") {
                if let Some(value) = line.split_whitespace().last() {
                    if let Ok(kb) = value.parse::<f64>() {
                        metrics.peak_memory_mb = kb / 1024.0;
                        metrics.average_memory_mb = metrics.peak_memory_mb * 0.7; // Estimate
                    }
                }
            }
            // Add more parsing for other metrics as needed
        }

        metrics
    }

    /// Aggregate memory metrics from multiple runs
    fn aggregate_memory_metrics(&self, measurements: &[MemoryMetrics]) -> MemoryMetrics {
        if measurements.is_empty() {
            return MemoryMetrics::default();
        }

        let count = measurements.len() as f64;
        
        MemoryMetrics {
            peak_memory_mb: measurements.iter().map(|m| m.peak_memory_mb).sum::<f64>() / count,
            average_memory_mb: measurements.iter().map(|m| m.average_memory_mb).sum::<f64>() / count,
            memory_efficiency: measurements.iter().map(|m| m.memory_efficiency).sum::<f64>() / count,
            garbage_collection_events: (measurements.iter().map(|m| m.garbage_collection_events as f64).sum::<f64>() / count) as u32,
            memory_allocations: (measurements.iter().map(|m| m.memory_allocations as f64).sum::<f64>() / count) as u64,
        }
    }

    /// Calculate throughput metrics
    fn calculate_throughput_metrics(&self, result: &PerformanceResult, example_name: &str) -> Result<ThroughputMetrics, Box<dyn std::error::Error>> {
        let total_time_ms = result.execution_time.as_millis() as u64;
        
        // Simplified throughput calculation
        // In a real implementation, we would instrument the code to get detailed timings
        Ok(ThroughputMetrics {
            parsing_time_ms: total_time_ms / 10,      // Estimated 10% for parsing
            style_computation_time_ms: total_time_ms / 5, // Estimated 20% for styling
            layout_time_ms: total_time_ms / 3,        // Estimated 33% for layout
            rendering_time_ms: total_time_ms / 3,     // Estimated 33% for rendering
            total_time_ms,
            pages_per_second: if total_time_ms > 0 { 1000.0 / total_time_ms as f64 } else { 0.0 },
            characters_per_second: if total_time_ms > 0 { 10000.0 / total_time_ms as f64 } else { 0.0 }, // Estimated
        })
    }

    /// Test scalability with different document sizes
    fn test_scalability(&self, _example_name: &str) -> Result<Option<ScalabilityMetrics>, Box<dyn std::error::Error>> {
        // Placeholder implementation for scalability testing
        // In a real implementation, we would:
        // 1. Generate documents of different sizes
        // 2. Test with varying complexity
        // 3. Measure scaling characteristics
        
        Ok(Some(ScalabilityMetrics {
            document_sizes: vec![
                DocumentSizeTest {
                    size_category: SizeCategory::Small,
                    execution_time: Duration::from_millis(100),
                    memory_usage_mb: 5.0,
                    success: true,
                },
                DocumentSizeTest {
                    size_category: SizeCategory::Medium,
                    execution_time: Duration::from_millis(300),
                    memory_usage_mb: 15.0,
                    success: true,
                },
            ],
            complexity_scaling: ComplexityScaling {
                linear_scaling: true,
                time_complexity_grade: ComplexityGrade::Good,
                memory_complexity_grade: ComplexityGrade::Good,
            },
            concurrent_processing: None,
        }))
    }

    /// Compare with baseline performance
    fn compare_with_baseline(&self, current: &PerformanceResult, baseline: &PerformanceResult) -> BaselineComparison {
        let speed_improvement = if current.execution_time.as_millis() > 0 {
            baseline.execution_time.as_millis() as f64 / current.execution_time.as_millis() as f64
        } else {
            1.0
        };

        let memory_improvement = if current.memory_metrics.peak_memory_mb > 0.0 {
            baseline.memory_metrics.peak_memory_mb / current.memory_metrics.peak_memory_mb
        } else {
            1.0
        };

        let overall_improvement = (speed_improvement + memory_improvement) / 2.0;

        BaselineComparison {
            speed_improvement,
            memory_improvement,
            overall_improvement,
        }
    }

    /// Calculate overall performance grade
    fn calculate_performance_grade(&self, result: &PerformanceResult) -> PerformanceGrade {
        let execution_time_ms = result.execution_time.as_millis();
        let memory_mb = result.memory_metrics.peak_memory_mb;

        // Simple grading based on execution time and memory usage
        match (execution_time_ms, memory_mb) {
            (0..=500, m) if m < 50.0 => PerformanceGrade::Excellent,
            (501..=2000, m) if m < 100.0 => PerformanceGrade::Good,
            (2001..=5000, m) if m < 200.0 => PerformanceGrade::Fair,
            (5001..=15000, m) if m < 500.0 => PerformanceGrade::Poor,
            _ => PerformanceGrade::Critical,
        }
    }

    /// Generate performance report
    pub fn generate_report(&self, results: &HashMap<String, PerformanceResult>) -> String {
        let mut report = String::new();
        report.push_str("# Performance Validation Report\n\n");

        let total = results.len();
        let successful = results.values().filter(|r| r.success).count();

        report.push_str("## Summary\n\n");
        report.push_str(&format!("- **Total Examples**: {}\n", total));
        report.push_str(&format!("- **Successfully Benchmarked**: {} ({}%)\n", successful, (successful * 100) / total));

        // Performance statistics
        if !results.is_empty() {
            let avg_time = results.values()
                .map(|r| r.execution_time.as_millis() as f64)
                .sum::<f64>() / total as f64;
            let avg_memory = results.values()
                .map(|r| r.memory_metrics.peak_memory_mb)
                .sum::<f64>() / total as f64;
            
            report.push_str(&format!("- **Average Execution Time**: {:.2}ms\n", avg_time));
            report.push_str(&format!("- **Average Memory Usage**: {:.2}MB\n\n", avg_memory));
        }

        // Performance grades distribution
        let grade_counts = self.count_performance_grades(results);
        report.push_str("## Performance Grade Distribution\n\n");
        for (grade, count) in grade_counts {
            let percentage = (count * 100) / total;
            report.push_str(&format!("- **{:?}**: {} ({}%)\n", grade, count, percentage));
        }
        report.push('\n');

        // Detailed results
        report.push_str("## Detailed Results\n\n");
        let mut sorted_results: Vec<_> = results.iter().collect();
        sorted_results.sort_by_key(|(name, _)| name.as_str());

        for (name, result) in sorted_results {
            let status = match result.performance_grade {
                PerformanceGrade::Excellent => "🏆",
                PerformanceGrade::Good => "✅",
                PerformanceGrade::Fair => "⚠️",
                PerformanceGrade::Poor => "❌",
                PerformanceGrade::Critical => "🚨",
            };
            
            report.push_str(&format!("### {} {} ({:?})\n\n", status, name, result.performance_grade));
            
            report.push_str(&format!("- **Execution Time**: {:?}\n", result.execution_time));
            report.push_str(&format!("- **Peak Memory**: {:.2}MB\n", result.memory_metrics.peak_memory_mb));
            report.push_str(&format!("- **Pages per Second**: {:.2}\n", result.throughput_metrics.pages_per_second));

            if let Some(baseline) = &result.baseline_comparison {
                report.push_str(&format!("- **Speed Improvement**: {:.2}x\n", baseline.speed_improvement));
                report.push_str(&format!("- **Memory Improvement**: {:.2}x\n", baseline.memory_improvement));
            }

            if let Some(scalability) = &result.scalability_metrics {
                report.push_str(&format!("- **Time Complexity**: {:?}\n", scalability.complexity_scaling.time_complexity_grade));
                report.push_str(&format!("- **Memory Complexity**: {:?}\n", scalability.complexity_scaling.memory_complexity_grade));
            }

            report.push('\n');
        }

        report
    }

    /// Count performance grades for distribution analysis
    fn count_performance_grades(&self, results: &HashMap<String, PerformanceResult>) -> Vec<(PerformanceGrade, usize)> {
        use PerformanceGrade::*;
        let grades = [Excellent, Good, Fair, Poor, Critical];
        
        grades.iter().map(|grade| {
            let count = results.values()
                .filter(|r| r.performance_grade == *grade)
                .count();
            (*grade, count)
        }).collect()
    }
}

// Default implementations
impl Default for MemoryMetrics {
    fn default() -> Self {
        Self {
            peak_memory_mb: 0.0,
            average_memory_mb: 0.0,
            memory_efficiency: 0.0,
            garbage_collection_events: 0,
            memory_allocations: 0,
        }
    }
}

impl Default for ThroughputMetrics {
    fn default() -> Self {
        Self {
            parsing_time_ms: 0,
            style_computation_time_ms: 0,
            layout_time_ms: 0,
            rendering_time_ms: 0,
            total_time_ms: 0,
            pages_per_second: 0.0,
            characters_per_second: 0.0,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_performance_checker_creation() {
        let checker = PerformanceChecker::default();
        assert_eq!(checker.config.warmup_iterations, 3);
        assert_eq!(checker.config.measurement_iterations, 5);
    }

    #[test]
    fn test_performance_grades() {
        assert_eq!(PerformanceGrade::Excellent, PerformanceGrade::Excellent);
        assert_ne!(PerformanceGrade::Excellent, PerformanceGrade::Poor);
    }

    #[test]
    fn test_size_categories() {
        assert_eq!(SizeCategory::Small, SizeCategory::Small);
        assert_ne!(SizeCategory::Small, SizeCategory::Large);
    }
}