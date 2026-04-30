#![forbid(unsafe_code)]

use bevy::prelude::*;
use kernel_api::{SimulationRequest, SimulationResponse, WorldState};
use std::collections::HashMap;
use std::io::{BufRead, BufReader, Write};
use std::net::TcpStream;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

// Shared state resource
#[derive(Resource, Clone)]
struct KernelResponse {
    response: Arc<Mutex<Option<SimulationResponse>>>,
}

fn main() {
    let shared_response = KernelResponse {
        response: Arc::new(Mutex::new(None)),
    };

    let response_clone = shared_response.clone();

    // Spawn thread to connect to kernel
    thread::spawn(move || {
        loop {
            match TcpStream::connect("127.0.0.1:6969") {
                Ok(mut stream) => {
                    info!("Connected to Kernel!");

                    // Send request
                    let request = SimulationRequest {
                        tick_rate: 60,
                        max_ticks: 100,
                        scenario_id: "bevy_test".to_string(),
                        world_state: WorldState {
                            seed: 42,
                            terrain: "flat".to_string(),
                            weather: "clear".to_string(),
                            properties: HashMap::new(),
                        },
                        agents: vec![],
                        metadata: HashMap::new(),
                    };

                    if let Ok(json) = serde_json::to_string(&request) {
                        if stream.write_all(json.as_bytes()).is_ok()
                            && stream.write_all(b"\n").is_ok()
                        {
                            info!("Sent request to kernel");
                        }
                    }

                    // Read response
                    let mut reader = BufReader::new(stream);
                    let mut line = String::new();
                    if reader.read_line(&mut line).is_ok() && !line.is_empty() {
                        if let Ok(response) = serde_json::from_str::<SimulationResponse>(&line)
                        {
                            if let Ok(mut guard) = response_clone.response.lock() {
                                *guard = Some(response);
                            }
                        }
                    }

                    break; // One shot for now
                }
                Err(e) => {
                    warn!("Kernel not available: {}. Retrying...", e);
                    thread::sleep(Duration::from_secs(2));
                }
            }
        }
    });

    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "Mana Core - Kernel Client".into(),
                ..default()
            }),
            ..default()
        }))
        .insert_resource(shared_response)
        .add_systems(Startup, setup)
        .add_systems(Update, (check_kernel_response, close_on_esc))
        .run();
}

fn setup(mut commands: Commands) {
    commands.spawn(Camera3d::default());
    commands.spawn(DirectionalLight {
        illuminance: 10000.0,
        ..default()
    });
    info!("Bevy client initialized - waiting for kernel...");
}

fn close_on_esc(
    input: Res<ButtonInput<KeyCode>>,
    mut exit: EventWriter<AppExit>,
) {
    if input.just_pressed(KeyCode::Escape) {
        exit.send(AppExit::Success);
    }
}

fn check_kernel_response(
    kernel_response: Res<KernelResponse>,
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    if let Ok(mut guard) = kernel_response.response.lock() {
        if let Some(ref response) = *guard {
            info!("Kernel response received: status={:?}", response.status);
            info!("Events: {}", response.events.len());

            // Spawn cubes for events with positions
            for event in &response.events {
                if let Some(value) = &event.value {
                    if let Some(pos) = value.get("pos").and_then(|p| p.as_array()) {
                        if pos.len() >= 3 {
                            let x = pos[0].as_f64().unwrap_or(0.0) as f32;
                            let y = pos[1].as_f64().unwrap_or(0.0) as f32;
                            let z = pos[2].as_f64().unwrap_or(0.0) as f32;

                            commands.spawn((
                                Mesh3d(meshes.add(Cuboid::new(1.0, 1.0, 1.0))),
                                MeshMaterial3d(materials.add(Color::srgb(0.2, 0.8, 0.6))),
                                Transform::from_translation(Vec3::new(x, y, z)),
                            ));

                            info!("Spawned entity at ({}, {}, {})", x, y, z);
                        }
                    }
                }
            }

            // Clear response after processing
            *guard = None;
        }
    }
}
