use crate::execute_simulation;
use kernel_api::SimulationRequest;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::net::TcpListener;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

pub async fn run_server(port: u16) -> Result<(), Box<dyn std::error::Error>> {
    let listener = match TcpListener::bind(format!("0.0.0.0:{}", port)).await {
        Ok(l) => {
            eprintln!("[Mana-Kernel] Listening on port {}", port);
            l
        }
        Err(e) => {
            eprintln!("[Mana-Kernel] Failed to bind to port {}: {}", port, e);
            return Err(e.into());
        }
    };

    eprintln!("[Mana-Kernel] Server ready, waiting for connections...");

    let running = Arc::new(AtomicBool::new(true));
    let running_clone = running.clone();

    tokio::spawn(async move {
        if let Ok(()) = tokio::signal::ctrl_c().await {
            eprintln!("[Mana-Kernel] Shutdown signal received");
            running_clone.store(false, Ordering::SeqCst);
        }
    });

    while running.load(Ordering::SeqCst) {
        tokio::select! {
            result = listener.accept() => {
                match result {
                    Ok((socket, addr)) => {
                        eprintln!("[Mana-Kernel] Connection from: {}", addr);
                        let running_clone = running.clone();

                        tokio::spawn(async move {
                            let (reader, mut writer) = socket.into_split();
                            let mut buf_reader = BufReader::new(reader);
                            let mut line = String::new();

                            loop {
                                line.clear();
                                match buf_reader.read_line(&mut line).await {
                                    Ok(0) => {
                                        eprintln!("[Mana-Kernel] Client {} disconnected", addr);
                                        break;
                                    }
                                    Ok(_) => {
                                        let request: SimulationRequest = match serde_json::from_str(&line) {
                                            Ok(r) => r,
                                            Err(e) => {
                                                eprintln!("[Mana-Kernel] JSON Error: {}", e);
                                                let err_resp = serde_json::json!({"error": e.to_string()});
                                                if let Ok(bytes) = serde_json::to_vec(&err_resp) {
                                                    let _ = writer.write_all(&bytes).await;
                                                    let _ = writer.write_all(b"\n").await;
                                                }
                                                continue;
                                            }
                                        };

                                        let response = execute_simulation(request);

                                        match serde_json::to_string(&response) {
                                            Ok(resp_json) => {
                                                if writer.write_all(resp_json.as_bytes()).await.is_err() ||
                                                   writer.write_all(b"\n").await.is_err() {
                                                    break;
                                                }
                                            }
                                            Err(e) => {
                                                eprintln!("[Mana-Kernel] Serialization error: {}", e);
                                                break;
                                            }
                                        }
                                    }
                                    Err(e) => {
                                        eprintln!("[Mana-Kernel] Socket Error from {}: {}", addr, e);
                                        break;
                                    }
                                }
                            }
                        });
                    }
                    Err(e) => {
                        eprintln!("[Mana-Kernel] Accept error: {}", e);
                    }
                }
            }
            _ = tokio::signal::ctrl_c() => {
                eprintln!("[Mana-Kernel] Shutdown signal received");
                break;
            }
        }
    }

    eprintln!("[Mana-Kernel] Server stopped gracefully");
    Ok(())
}
