use serde::{Deserialize, Serialize};
use serde_json::json;

#[derive(Serialize, Deserialize, Debug, Clone)]
struct AgentState {
    x: i32,
    y: i32,
    z: i32,
    hp: i32,
}

// We'll use a simple approach: pass state in/out via parameters
// Since we can't easily share state between WASM calls in this simple model,
// we'll simulate movement based on tick count

#[no_mangle]
pub extern "C" fn update(tick: i32) -> i32 {
    // Return a value indicating we moved
    // In real implementation, this would update internal state
    // For demo, return tick % 10 to indicate periodic events
    tick % 10
}
