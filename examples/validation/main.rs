//! Simple validation runner binary
//!
//! This runs the comprehensive validation system for all WebPDF examples.

use std::env;
use std::process;

mod compile_check;
mod output_check;
mod performance_check;
mod runner;


use runner::{ValidationRunner, ValidationConfig};

fn main() {
    let args: Vec<String> = env::args().collect();
    
    let runner = if args.len() > 1 && args[1] == "--quick" {
        println!("Running quick validation (compilation only)...");
        ValidationRunner::default()
    } else {
        println!("Running comprehensive validation...");
        ValidationRunner::default()
    };

    match if args.len() > 1 && args[1] == "--quick" {
        runner.run_quick_validation()
    } else {
        runner.run_all_validations()
    } {
        Ok(report) => {
            println!("\n✅ Validation completed successfully!");
            println!("📊 Results:");
            println!("   - Total examples: {}", report.total_examples);
            println!("   - Successful: {} ({:.1}%)", report.successful_examples, report.success_rate * 100.0);
            println!("   - Failed: {}", report.failed_examples);
            println!("   - Compilation success: {:.1}%", report.summary.compilation_success_rate * 100.0);
            println!("   - Output validation success: {:.1}%", report.summary.output_success_rate * 100.0);
            
            if report.failed_examples > 0 {
                process::exit(1);
            }
        }
        Err(e) => {
            eprintln!("❌ Validation failed: {}", e);
            process::exit(1);
        }
    }
}