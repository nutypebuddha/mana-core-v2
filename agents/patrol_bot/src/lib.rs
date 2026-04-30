use serde::{Deserialize, Serialize};
use serde_json::json;

#[derive(Serialize, Deserialize, Debug)]
struct AgentState {
    x: i32,
    y: i32,
    direction: i32, // 0: North, 1: East, 2: South, 3: West
    hp: i32,
}

#[derive(Serialize, Deserialize, Debug)]
struct Action {
    action_type: String,
    dx: i32,
    dy: i32,
    flavor: String,
}

#[no_mangle]
pub extern "C" fn update(state_ptr: *const u8, state_len: usize) -> usize {
    let state_bytes = unsafe { std::slice::from_raw_parts(state_ptr, state_len) };

    let state: AgentState = match serde_json::from_slice(state_bytes) {
        Ok(s) => s,
        Err(_) => return 0,
    };

    let action = Action {
        action_type: "move".to_string(),
        dx: 1,
        dy: 0,
        flavor: "The automaton whirs and clanks forward.".to_string(),
    };

    let action_json = serde_json::to_string(&action).unwrap();
    let bytes = action_json.as_bytes();

    unsafe {
        std::ptr::copy_nonoverlapping(bytes.as_ptr(), state_ptr as *mut u8, bytes.len());
    }

    bytes.len()
}
