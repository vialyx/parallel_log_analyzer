use rayon::prelude::*;
use std::collections::HashMap;
use std::fs;
use std::time::Instant;

fn main() {
    // Example log file
    let log_file = "example.log";

    // Read log file
    let content = fs::read_to_string(log_file).expect("Failed to read log file");

    // Start timer
    let start = Instant::now();

    // Split into lines and process in parallel
    let results: HashMap<String, usize> = content
        .par_lines()
        .filter(|line| !line.trim().is_empty()) // skip empty lines
        .map(|line| categorize_log(line))
        .fold(HashMap::new, |mut acc, category| {
            *acc.entry(category).or_insert(0) += 1;
            acc
        })
        .reduce(HashMap::new, |mut acc, map| {
            for (key, val) in map {
                *acc.entry(key).or_insert(0) += val;
            }
            acc
        });

    let duration = start.elapsed();

    println!("Log analysis completed in: {:?}", duration);
    println!("Summary:");
    for (category, count) in results {
        println!("  {}: {}", category, count);
    }
}

/// Example categorization function.
/// Extend this to parse your own log formats.
fn categorize_log(line: &str) -> String {
    if line.contains("ERROR") {
        "ERROR".to_string()
    } else if line.contains("WARN") {
        "WARN".to_string()
    } else if line.contains("INFO") {
        "INFO".to_string()
    } else {
        "OTHER".to_string()
    }
}