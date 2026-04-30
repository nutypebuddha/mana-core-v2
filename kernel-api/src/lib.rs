#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::HashMap;
use uuid::Uuid;

/// Request to run a simulation scenario
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SimulationRequest {
    pub tick_rate: u32,
    pub max_ticks: u32,
    pub scenario_id: String,
    pub world_state: WorldState,
    pub agents: Vec<AgentConfig>,
    #[serde(default)]
    pub metadata: HashMap<String, Value>,
}

/// World state configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorldState {
    pub seed: u64,
    pub terrain: String,
    pub weather: String,
    #[serde(default)]
    pub properties: HashMap<String, Value>,
}

/// Agent configuration for simulation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentConfig {
    pub id: String,
    pub wasm_module: String,
    pub stats: HashMap<String, Value>,
    pub inventory: Vec<String>,
    #[serde(default)]
    pub input_script: Option<String>,
    #[serde(default)]
    pub ai_prompt: Option<String>,
    #[serde(default)]
    pub properties: HashMap<String, Value>,
}

/// Response from simulation execution
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SimulationResponse {
    pub status: SimulationStatus,
    pub final_ticks: u32,
    pub world_state: WorldState,
    pub events: Vec<SimulationEvent>,
    pub metrics: SimulationMetrics,
    pub request_id: Uuid,
}

/// Simulation execution status
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SimulationStatus {
    Completed,
    Running,
    Failed(String),
    Timeout,
}

/// Event emitted during simulation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SimulationEvent {
    pub tick: u32,
    pub event_type: String,
    pub source: Option<String>,
    pub target: Option<String>,
    pub value: Option<Value>,
    #[serde(default)]
    pub flavor_text: Option<String>,
    #[serde(default)]
    pub properties: HashMap<String, Value>,
}

/// Metrics collected during simulation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SimulationMetrics {
    pub total_damage_dealt: f32,
    pub total_damage_received: f32,
    pub accuracy_percentage: f32,
    pub ticks_per_second: f32,
    #[serde(default)]
    pub custom: HashMap<String, Value>,
}

impl Default for SimulationResponse {
    fn default() -> Self {
        Self {
            status: SimulationStatus::Running,
            final_ticks: 0,
            world_state: WorldState {
                seed: 0,
                terrain: String::new(),
                weather: String::new(),
                properties: HashMap::new(),
            },
            events: Vec::new(),
            metrics: SimulationMetrics {
                total_damage_dealt: 0.0,
                total_damage_received: 0.0,
                accuracy_percentage: 0.0,
                ticks_per_second: 0.0,
                custom: HashMap::new(),
            },
            request_id: Uuid::new_v4(),
        }
    }
}

impl Default for SimulationMetrics {
    fn default() -> Self {
        Self {
            total_damage_dealt: 0.0,
            total_damage_received: 0.0,
            accuracy_percentage: 0.0,
            ticks_per_second: 0.0,
            custom: HashMap::new(),
        }
    }
}
