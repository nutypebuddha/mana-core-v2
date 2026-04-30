use kernel::net;
use kernel_api::SimulationRequest;
use std::io::{self, Read};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().collect();

    if args.len() > 1 && args[1] == "server" {
        // Run TCP Server Mode
        let port = if args.len() > 2 {
            args[2].parse().unwrap_or(6969)
        } else {
            6969
        };
        eprintln!("[Mana-Kernel] Running in Server mode on port {}", port);
        net::run_server(port).await?;
    } else {
        // Run Stdin/Stdout Mode
        eprintln!("[Mana-Kernel] Running in Stdin mode. Use 'server' arg for networking.");
        eprintln!("[Mana-Kernel] Pipe JSON input via stdin:");
        eprintln!("  echo '{{\"tick_rate\":60,...}}' | cargo run -p kernel");

        let mut input = String::new();
        io::stdin().read_to_string(&mut input)?;

        let mut json = input;
        let request: SimulationRequest = unsafe { simd_json::from_str(&mut json)? };

        let response = kernel::execute_simulation(request)?;
        let output = serde_json::to_string_pretty(&response)?;
        println!("{}", output);
    }

    Ok(())
}
