//! # WebPDF Diagnostics and Profiling
//!
//! Comprehensive debugging and performance profiling utilities for the WebPDF browser engine.
//! Provides metrics collection, performance monitoring, and detailed debugging information.

use crate::utils::{WebPdfError, WebPdfResult};
use std::collections::HashMap;
use std::time::{Duration, Instant};
use std::fmt;

/// Performance metrics collector
#[derive(Debug, Clone)]
pub struct Metrics {
    /// Counters for various operations
    counters: HashMap<String, u64>,
    /// Timing measurements
    timings: HashMap<String, Vec<Duration>>,
    /// Gauge values (current state)
    gauges: HashMap<String, f64>,
    /// When metrics collection started
    start_time: Instant,
}

/// Performance timer for measuring operation durations
pub struct Timer {
    /// Operation name being timed
    name: String,
    /// When timing started
    start_time: Instant,
    /// Whether timer is still active
    active: bool,
}

/// Profiling session for detailed performance analysis
pub struct Profiler {
    /// Session name
    name: String,
    /// Active timers
    active_timers: HashMap<String, Timer>,
    /// Completed measurements
    measurements: Vec<Measurement>,
    /// Session start time
    session_start: Instant,
}

/// Individual performance measurement
#[derive(Debug, Clone)]
pub struct Measurement {
    /// Operation name
    pub operation: String,
    /// Duration of the operation
    pub duration: Duration,
    /// When the measurement was taken
    pub timestamp: Instant,
    /// Additional context data
    pub metadata: HashMap<String, String>,
}

/// Memory usage tracker
#[derive(Debug, Clone)]
pub struct MemoryTracker {
    /// Current memory usage estimate in bytes
    pub current_usage: usize,
    /// Peak memory usage in bytes
    pub peak_usage: usize,
    /// Number of allocations tracked
    pub allocation_count: u64,
    /// Total bytes allocated over time
    pub total_allocated: usize,
}

/// Debug context for error reporting
#[derive(Debug, Clone)]
pub struct DebugContext {
    /// Current operation being performed
    pub operation: String,
    /// File being processed
    pub file: Option<String>,
    /// Line number in source
    pub line: Option<usize>,
    /// Stack trace information
    pub stack_trace: Vec<String>,
    /// Additional debug data
    pub data: HashMap<String, String>,
}

/// Configuration for diagnostics collection
#[derive(Debug, Clone)]
pub struct DiagnosticsConfig {
    /// Enable performance metrics collection
    pub enable_metrics: bool,
    /// Enable detailed profiling
    pub enable_profiling: bool,
    /// Enable memory tracking
    pub enable_memory_tracking: bool,
    /// Maximum number of measurements to keep
    pub max_measurements: usize,
    /// Enable debug logging
    pub enable_debug_logging: bool,
}

impl Default for DiagnosticsConfig {
    fn default() -> Self {
        Self {
            enable_metrics: true,
            enable_profiling: false, // Disabled by default for performance
            enable_memory_tracking: true,
            max_measurements: 10000,
            enable_debug_logging: false,
        }
    }
}

impl Metrics {
    /// Create a new metrics collector
    pub fn new() -> Self {
        Self {
            counters: HashMap::new(),
            timings: HashMap::new(),
            gauges: HashMap::new(),
            start_time: Instant::now(),
        }
    }

    /// Increment a counter
    pub fn increment(&mut self, name: &str) {
        self.increment_by(name, 1);
    }

    /// Increment a counter by a specific amount
    pub fn increment_by(&mut self, name: &str, value: u64) {
        *self.counters.entry(name.to_string()).or_insert(0) += value;
    }

    /// Record a timing measurement
    pub fn record_timing(&mut self, name: &str, duration: Duration) {
        self.timings.entry(name.to_string()).or_insert_with(Vec::new).push(duration);
    }

    /// Set a gauge value
    pub fn set_gauge(&mut self, name: &str, value: f64) {
        self.gauges.insert(name.to_string(), value);
    }

    /// Get counter value
    pub fn get_counter(&self, name: &str) -> u64 {
        self.counters.get(name).copied().unwrap_or(0)
    }

    /// Get gauge value
    pub fn get_gauge(&self, name: &str) -> Option<f64> {
        self.gauges.get(name).copied()
    }

    /// Get timing statistics for an operation
    pub fn get_timing_stats(&self, name: &str) -> Option<TimingStats> {
        self.timings.get(name).map(|timings| TimingStats::from_durations(timings))
    }

    /// Get all counter names
    pub fn counter_names(&self) -> Vec<&String> {
        self.counters.keys().collect()
    }

    /// Get all timing names
    pub fn timing_names(&self) -> Vec<&String> {
        self.timings.keys().collect()
    }

    /// Reset all metrics
    pub fn reset(&mut self) {
        self.counters.clear();
        self.timings.clear();
        self.gauges.clear();
        self.start_time = Instant::now();
    }

    /// Get uptime since metrics started
    pub fn uptime(&self) -> Duration {
        self.start_time.elapsed()
    }
}

/// Statistics for timing measurements
#[derive(Debug, Clone)]
pub struct TimingStats {
    /// Number of measurements
    pub count: usize,
    /// Minimum duration
    pub min: Duration,
    /// Maximum duration
    pub max: Duration,
    /// Average duration
    pub mean: Duration,
    /// Total duration
    pub total: Duration,
}

impl TimingStats {
    /// Calculate statistics from a list of durations
    pub fn from_durations(durations: &[Duration]) -> Self {
        if durations.is_empty() {
            return Self {
                count: 0,
                min: Duration::ZERO,
                max: Duration::ZERO,
                mean: Duration::ZERO,
                total: Duration::ZERO,
            };
        }

        let min = *durations.iter().min().unwrap();
        let max = *durations.iter().max().unwrap();
        let total: Duration = durations.iter().sum();
        let mean = total / durations.len() as u32;

        Self {
            count: durations.len(),
            min,
            max,
            mean,
            total,
        }
    }
}

impl Timer {
    /// Start a new timer
    pub fn start(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            start_time: Instant::now(),
            active: true,
        }
    }

    /// Stop the timer and return the elapsed duration
    pub fn stop(&mut self) -> Duration {
        if self.active {
            self.active = false;
            self.start_time.elapsed()
        } else {
            Duration::ZERO
        }
    }

    /// Get elapsed time without stopping the timer
    pub fn elapsed(&self) -> Duration {
        if self.active {
            self.start_time.elapsed()
        } else {
            Duration::ZERO
        }
    }

    /// Check if timer is still active
    pub fn is_active(&self) -> bool {
        self.active
    }
}

impl Profiler {
    /// Create a new profiling session
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            active_timers: HashMap::new(),
            measurements: Vec::new(),
            session_start: Instant::now(),
        }
    }

    /// Start timing an operation
    pub fn start_timer(&mut self, operation: &str) {
        let timer = Timer::start(operation);
        self.active_timers.insert(operation.to_string(), timer);
    }

    /// Stop timing an operation and record the measurement
    pub fn stop_timer(&mut self, operation: &str) -> Option<Duration> {
        if let Some(mut timer) = self.active_timers.remove(operation) {
            let duration = timer.stop();
            
            let measurement = Measurement {
                operation: operation.to_string(),
                duration,
                timestamp: Instant::now(),
                metadata: HashMap::new(),
            };
            
            self.measurements.push(measurement);
            Some(duration)
        } else {
            None
        }
    }

    /// Record a measurement with metadata
    pub fn record_measurement(&mut self, operation: &str, duration: Duration, metadata: HashMap<String, String>) {
        let measurement = Measurement {
            operation: operation.to_string(),
            duration,
            timestamp: Instant::now(),
            metadata,
        };
        
        self.measurements.push(measurement);
    }

    /// Get all measurements
    pub fn measurements(&self) -> &[Measurement] {
        &self.measurements
    }

    /// Get session duration
    pub fn session_duration(&self) -> Duration {
        self.session_start.elapsed()
    }

    /// Generate a profiling report
    pub fn generate_report(&self) -> ProfilingReport {
        ProfilingReport::from_measurements(&self.measurements)
    }
}

/// Profiling report with aggregated statistics
#[derive(Debug)]
pub struct ProfilingReport {
    /// Total session time
    pub total_time: Duration,
    /// Operation statistics
    pub operation_stats: HashMap<String, TimingStats>,
    /// Number of operations
    pub operation_count: usize,
}

impl ProfilingReport {
    /// Generate report from measurements
    pub fn from_measurements(measurements: &[Measurement]) -> Self {
        let mut operation_timings: HashMap<String, Vec<Duration>> = HashMap::new();
        let mut total_time = Duration::ZERO;

        for measurement in measurements {
            operation_timings
                .entry(measurement.operation.clone())
                .or_insert_with(Vec::new)
                .push(measurement.duration);
            total_time += measurement.duration;
        }

        let operation_stats = operation_timings
            .into_iter()
            .map(|(op, timings)| (op, TimingStats::from_durations(&timings)))
            .collect();

        Self {
            total_time,
            operation_stats,
            operation_count: measurements.len(),
        }
    }
}

impl MemoryTracker {
    /// Create a new memory tracker
    pub fn new() -> Self {
        Self {
            current_usage: 0,
            peak_usage: 0,
            allocation_count: 0,
            total_allocated: 0,
        }
    }

    /// Record an allocation
    pub fn allocate(&mut self, size: usize) {
        self.current_usage += size;
        self.total_allocated += size;
        self.allocation_count += 1;
        
        if self.current_usage > self.peak_usage {
            self.peak_usage = self.current_usage;
        }
    }

    /// Record a deallocation
    pub fn deallocate(&mut self, size: usize) {
        self.current_usage = self.current_usage.saturating_sub(size);
    }

    /// Reset memory tracking
    pub fn reset(&mut self) {
        *self = Self::new();
    }
}

impl DebugContext {
    /// Create a new debug context
    pub fn new(operation: impl Into<String>) -> Self {
        Self {
            operation: operation.into(),
            file: None,
            line: None,
            stack_trace: Vec::new(),
            data: HashMap::new(),
        }
    }

    /// Add file information
    pub fn with_file(mut self, file: impl Into<String>) -> Self {
        self.file = Some(file.into());
        self
    }

    /// Add line information
    pub fn with_line(mut self, line: usize) -> Self {
        self.line = Some(line);
        self
    }

    /// Add stack trace information
    pub fn with_stack_trace(mut self, trace: Vec<String>) -> Self {
        self.stack_trace = trace;
        self
    }

    /// Add debug data
    pub fn with_data(mut self, key: impl Into<String>, value: impl Into<String>) -> Self {
        self.data.insert(key.into(), value.into());
        self
    }
}

impl fmt::Display for DebugContext {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Operation: {}", self.operation)?;
        
        if let Some(ref file) = self.file {
            write!(f, " | File: {}", file)?;
        }
        
        if let Some(line) = self.line {
            write!(f, " | Line: {}", line)?;
        }
        
        if !self.data.is_empty() {
            write!(f, " | Data: {:?}", self.data)?;
        }
        
        Ok(())
    }
}

/// Global diagnostics instance
static mut GLOBAL_METRICS: Option<Metrics> = None;
static mut GLOBAL_MEMORY_TRACKER: Option<MemoryTracker> = None;

/// Initialize global diagnostics
pub fn init_diagnostics(config: DiagnosticsConfig) {
    unsafe {
        if config.enable_metrics {
            GLOBAL_METRICS = Some(Metrics::new());
        }
        
        if config.enable_memory_tracking {
            GLOBAL_MEMORY_TRACKER = Some(MemoryTracker::new());
        }
    }
}

/// Get global metrics (if initialized)
pub fn get_global_metrics() -> Option<&'static mut Metrics> {
    unsafe { GLOBAL_METRICS.as_mut() }
}

/// Get global memory tracker (if initialized)
pub fn get_global_memory_tracker() -> Option<&'static mut MemoryTracker> {
    unsafe { GLOBAL_MEMORY_TRACKER.as_mut() }
}

/// Convenience macro for timing operations
#[macro_export]
macro_rules! time_operation {
    ($metrics:expr, $name:expr, $operation:expr) => {{
        let timer = $crate::utils::diagnostics::Timer::start($name);
        let result = $operation;
        let duration = timer.elapsed();
        if let Some(metrics) = $metrics {
            metrics.record_timing($name, duration);
        }
        result
    }};
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_metrics_counters() {
        let mut metrics = Metrics::new();
        
        metrics.increment("test_counter");
        metrics.increment_by("test_counter", 5);
        
        assert_eq!(metrics.get_counter("test_counter"), 6);
        assert_eq!(metrics.get_counter("nonexistent"), 0);
    }

    #[test]
    fn test_timer() {
        let mut timer = Timer::start("test_operation");
        std::thread::sleep(Duration::from_millis(10));
        let duration = timer.stop();
        
        assert!(duration >= Duration::from_millis(10));
        assert!(!timer.is_active());
    }

    #[test]
    fn test_profiler() {
        let mut profiler = Profiler::new("test_session");
        
        profiler.start_timer("operation1");
        std::thread::sleep(Duration::from_millis(10));
        let duration = profiler.stop_timer("operation1");
        
        assert!(duration.is_some());
        assert_eq!(profiler.measurements().len(), 1);
        
        let report = profiler.generate_report();
        assert_eq!(report.operation_count, 1);
    }

    #[test]
    fn test_memory_tracker() {
        let mut tracker = MemoryTracker::new();
        
        tracker.allocate(1024);
        assert_eq!(tracker.current_usage, 1024);
        assert_eq!(tracker.peak_usage, 1024);
        
        tracker.allocate(512);
        assert_eq!(tracker.current_usage, 1536);
        assert_eq!(tracker.peak_usage, 1536);
        
        tracker.deallocate(512);
        assert_eq!(tracker.current_usage, 1024);
        assert_eq!(tracker.peak_usage, 1536); // Peak should remain
    }

    #[test]
    fn test_timing_stats() {
        let durations = vec![
            Duration::from_millis(10),
            Duration::from_millis(20),
            Duration::from_millis(30),
        ];
        
        let stats = TimingStats::from_durations(&durations);
        assert_eq!(stats.count, 3);
        assert_eq!(stats.min, Duration::from_millis(10));
        assert_eq!(stats.max, Duration::from_millis(30));
        assert_eq!(stats.total, Duration::from_millis(60));
        assert_eq!(stats.mean, Duration::from_millis(20));
    }
}