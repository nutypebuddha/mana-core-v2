use crate::{KernelError, narrator::Narrator};
use kernel_api::{
    SimulationEvent, SimulationRequest, SimulationResponse, SimulationStatus, WorldState,
};
use std::collections::HashMap;

/// Execute a single simulation request
/// This is a simplified version that generates events without full WASM integration
/// Full WASM hosting can be added incrementally
pub fn execute_simulation(request: SimulationRequest) -> Result<SimulationResponse, KernelError> {
    let mut response = SimulationResponse {
        status: SimulationStatus::Running,
        final_ticks: 0,
        world_state: request.world_state.clone(),
        events: Vec::new(),
        metrics: Default::default(),
        request_id: uuid::Uuid::new_v4(),
    };

    let mut narrator = Narrator::new();

    // Main simulation loop
    for tick in 0..request.max_ticks {
        response.final_ticks = tick;

        // Process each agent
        for agent in &request.agents {
            // Simulate agent action
            // In production: call WASM module's update function
            // For now, generate movement events every 10 ticks
            if tick % 10 == 0 {
                let event = SimulationEvent {
                    tick,
                    event_type: "move".to_string(),
                    source: Some(agent.id.clone()),
                    target: None,
                    value: Some(serde_json::json!({
                        "action": "move",
                        "pos": [tick as f32, 0.0, 0.0],
                        "agent_id": agent.id
                    })),
                    flavor_text: None,
                    properties: HashMap::new(),
                };
                response.events.push(event);
            }
        }

        // Generate narration every 100 ticks
        if tick % 100 == 0 && tick > 0 {
            let events: Vec<&SimulationEvent> = response
                .events
                .iter()
                .filter(|e| e.tick > tick - 100)
                .collect();

            if !events.is_empty() {
                match narrator.generate_flavor(&events) {
                    Ok(text) => {
                        if let Some(last_event) = response.events.last_mut() {
                            last_event.flavor_text = Some(text);
                        }
                    }
                    Err(e) => tracing::warn!("Narrator error: {}", e),
                }
            }
        }

        // Check termination conditions
        if tick >= request.max_ticks - 1 {
            response.status = SimulationStatus::Timeout;
            break;
        }
    }

    if matches!(response.status, SimulationStatus::Running) {
        response.status = SimulationStatus::Completed;
    }

    // Calculate metrics
    response.metrics.ticks_per_second = request.tick_rate as f32;
    response.metrics.total_damage_dealt = response
        .events
        .iter()
        .filter(|e| e.event_type == "damage")
        .filter_map(|e| e.value.as_ref())
        .filter_map(|v| v.get("value"))
        .filter_map(|v| v.as_f64())
        .sum::<f64>() as f32;

    Ok(response)
}
