use crate::execute_simulation;
use kernel_api::SimulationRequest;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::net::TcpListener;

pub async fn run_server(port: u16) -> Result<(), Box<dyn std::error::Error>> {
    let listener = TcpListener::bind(format!("0.0.0.0:{}", port)).await?;
    tracing::info!("[Mana-Kernel] Listening on port {}", port);

    loop {
        let (mut socket, addr) = listener.accept().await?;
        tracing::info!("[Mana-Kernel] Connection from: {}", addr);

        tokio::spawn(async move {
            let (reader, mut writer) = socket.split();
            let mut buf_reader = BufReader::new(reader);
            let mut line = String::new();

            loop {
                line.clear();
                match buf_reader.read_line(&mut line).await {
                    Ok(0) => {
                        tracing::info!("[Mana-Kernel] Client {} disconnected", addr);
                        break;
                    }
                    Ok(_) => {
                        let request: SimulationRequest = match serde_json::from_str(&line) {
                            Ok(r) => r,
                            Err(e) => {
                                tracing::warn!("JSON Error: {}", e);
                                let err_resp = serde_json::json!({"error": e.to_string()});
                                if let (Ok(bytes), Ok(_)) = (serde_json::to_vec(&err_resp), writer.write_all(b"\n").await) {
                                    let _ = writer.write_all(&bytes).await;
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
                                tracing::error!("Serialization error: {}", e);
                                break;
                            }
                        }
                    }
                    Err(e) => {
                        tracing::warn!("Socket Error from {}: {}", addr, e);
                        break;
                    }
                }
            }
        });
    }
}
