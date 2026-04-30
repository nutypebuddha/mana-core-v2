use rayon::prelude::*;
use kernel_api::SimulationRequest;
use crate::executor::execute_simulation;
use crate::KernelError;

/// Run a test suite in parallel using Rayon
pub fn run_test_suite(requests: Vec<SimulationRequest>) -> Vec<Result<kernel_api::SimulationResponse, KernelError>> {
    requests
        .into_par_iter()
        .map(|request| execute_simulation(request))
        .collect()
}

/// Batch process with JSONL input file
pub fn run_jsonl_batch(jsonl_path: &str) -> Result<Vec<Result<kernel_api::SimulationResponse, KernelError>>, std::io::Error> {
    use std::fs::File;
    use std::io::{BufRead, BufReader};

    let file = File::open(jsonl_path)?;
    let reader = BufReader::new(file);

    let requests: Vec<SimulationRequest> = reader
        .lines()
        .filter_map(|line| {
            let line = line.ok()?;
            // Note: simd_json::from_str requires unsafe in Rust 2024
            // For now, use serde_json as fallback
            serde_json::from_str(&line).ok()
        })
        .collect();

    Ok(run_test_suite(requests))
}
