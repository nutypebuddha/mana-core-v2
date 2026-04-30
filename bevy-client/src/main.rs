#![forbid(unsafe_code)]

use bevy::prelude::*;
use kernel_api::{SimulationRequest, SimulationResponse};
use std::fs;

fn main() {
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "Mana Core - Kernel Client".into(),
                ..default()
            }),
            ..default()
        }))
        .add_systems(Startup, setup)
        .add_systems(Update, update)
        .run();
}

fn setup(mut commands: Commands) {
    commands.spawn(Camera3d::default());
    commands.spawn(DirectionalLight {
        illuminance: 10000.0,
        ..default()
    });

    // Load and execute simulation
    if let Ok(json) = fs::read_to_string("tests/sample_request.json") {
        let mut json_clone = json.clone();
        match serde_json::from_str::<SimulationRequest>(&json_clone) {
            Ok(request) => {
                info!("Loaded simulation request");
                // In production: send to kernel via TCP/HTTP
                // For now, just log
                info!("Request: {:?}", request);
            }
            Err(e) => warn!("Failed to parse JSON: {}", e),
        }
    }

    info!("Mana Core Kernel Client initialized");
}

fn update() {
    // Render JSON output from kernel
}
