#![forbid(unsafe_code)]

pub mod executor;
pub mod scheduler;
pub mod narrator;
pub mod wasm_pool;
pub mod net;

pub use executor::execute_simulation;
pub use scheduler::run_test_suite;
pub use narrator::Narrator;

use kernel_api::{SimulationRequest, SimulationResponse};
use std::path::PathBuf;

/// Main entry point for the kernel
pub fn run_kernel(request: SimulationRequest) -> Result<SimulationResponse, KernelError> {
    executor::execute_simulation(request)
}

/// Batch process multiple requests
pub fn run_batch(requests: Vec<SimulationRequest>) -> Vec<Result<SimulationResponse, KernelError>> {
    scheduler::run_test_suite(requests)
}

#[derive(Debug, thiserror::Error)]
#[error("{0}")]
pub enum KernelError {
    #[error("WASM execution error: {0}")]
    Wasm(#[from] wasmtime::Error),

    #[error("JSON serialization error: {0}")]
    Json(String),

    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),

    #[error("Narrator error: {0}")]
    Narrator(String),

    #[error("Agent error: {0}")]
    Agent(String),

    #[error("Simulation timeout after {0} ticks")]
    Timeout(u32),
}

impl serde::Serialize for KernelError {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_str(&self.to_string())
    }
}

impl From<simd_json::Error> for KernelError {
    fn from(e: simd_json::Error) -> Self {
        KernelError::Json(e.to_string())
    }
}
