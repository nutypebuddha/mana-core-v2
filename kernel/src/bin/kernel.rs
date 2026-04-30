use kernel::run_kernel;
use kernel_api::SimulationRequest;
use std::fs;
use std::io::{self, Read};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Read JSON from stdin or file
    let input = if let Some(path) = std::env::args().nth(1) {
        fs::read_to_string(path)?
    } else {
        let mut buf = String::new();
        io::stdin().read_to_string(&mut buf)?;
        buf
    };

    let mut json = input;
    // simd_json requires unsafe block in Rust 2024
    let request: SimulationRequest = unsafe { simd_json::from_str(&mut json)? };

    let response = run_kernel(request)?;

    let output = serde_json::to_string_pretty(&response)?;
    println!("{}", output);

    Ok(())
}
