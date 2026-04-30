# Mana-Core V2: Headless Simulation Kernel

A high-performance, engine-agnostic **Simulation Kernel** for AI-driven worlds. The Kernel owns the "Truth" via JSON protocol, while engines like Bevy/Unity/Source are just dumb renderers.

![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)
![License: Apache 2.0](https://img.shields.io/badge/License-Apache%202.0-blue.svg)
![Rust Version](https://img.shields.io/badge/rust-1.85%2B-blue.svg)
![Workspace](https://img.shields.io/badge/workspace-kernel-orange.svg)

## Architecture: Logic vs Rendering

```
[Bevy/Unity/Source] <--(JSON)--> [Mana-Core Kernel]
                                      |
                                      v
                              [WASM Swarm] (Logic/Physics)
                                      |
                                      v
                              [Narrator] (Ollama LLM)
                                      |
                                      v
[Bevy/Unity/Source] <--(JSON)--> [Mana-Core Kernel]
```

## Features

- **Headless Kernel**: No rendering, pure simulation logic
- **JSON Protocol**: Engine-agnostic `SimulationRequest`/`SimulationResponse`
- **WASM Runtime**: `wasmtime` for sandboxed agent logic
- **Batch Processing**: `Rayon` parallel execution for thousands of test cases
- **LLM Narration**: `Ollama` integration for flavor text generation
- **Zero-Copy JSON**: `simd-json` for high-throughput parsing
- **WASM Pool**: Hot-reload WASM modules without reallocation

## Workspace Structure

```
mana-core/
├── kernel/              # Simulation runtime
│   ├── src/
│   │   ├── lib.rs     # Entry point
│   │   ├── executor.rs # WASM runner
│   │   ├── scheduler.rs # Rayon batcher
│   │   ├── narrator.rs # Ollama LLM
│   │   └── wasm_pool.rs # WASM instance pool
│   └── Cargo.toml
│
├── kernel-api/          # JSON protocol schemas
│   └── Cargo.toml
│
├── bevy-client/         # Dumb renderer (optional)
│   └── src/main.rs
│
├── agents/              # WASM logic modules
│   └── *.wasm
│
└── tests/               # Test suites (JSONL)
    └── suite_*.jsonl
```

## Quick Start

### Prerequisites

- [Rust](https://www.rust-lang.org/tools/install) 1.85.0+
- [Ollama](https://ollama.ai) for narration (optional)
- [wasmtime](https://wasmtime.dev) for WASM execution

### Running the Kernel

```bash
# Build the kernel
cargo build -p kernel --release

# Run a single simulation from JSON
echo '{"tick_rate":60,"max_ticks":1000,...}' | cargo run -p kernel --

# Batch process JSONL test suite
cargo run -p kernel -- --batch tests/suite_01.jsonl
```

### Running the Bevy Client

```bash
cargo run -p bevy-client
```

## JSON Protocol

### Input: `SimulationRequest`

```json
{
  "tick_rate": 60,
  "max_ticks": 1000,
  "scenario_id": "combat_01",
  "world_state": {
    "seed": 12345,
    "terrain": "forest_mud",
    "weather": "raining"
  },
  "agents": [
    {
      "id": "player_01",
      "wasm_module": "humanoid_combat_v1",
      "stats": { "hp": 100, "pos": [10, 0, 10] },
      "inventory": ["rusty_sword"],
      "input_script": "move_forward(), attack()"
    }
  ]
}
```

### Output: `SimulationResponse`

```json
{
  "status": "completed",
  "final_ticks": 450,
  "events": [
    {
      "tick": 120,
      "type": "damage",
      "source": "player_01",
      "target": "enemy_01",
      "value": 15,
      "flavor_text": "The rusty sword bites deep into the mud-soaked fur."
    }
  ],
  "metrics": {
    "total_damage_dealt": 450,
    "accuracy_percentage": 0.85
  }
}
```

## Performance

- **Batch Processing**: 1000+ scenarios in parallel via `Rayon`
- **JSON Throughput**: 2-4x faster with `simd-json`
- **WASM Reuse**: `WasmPool` avoids allocation overhead

## Integration with Other Engines

### Unity (C#)

```csharp
// ManaKernel.cs
using UnityEngine;
using System.Net.Http;

public class ManaKernel {
    public SimulationResponse RunSimulation(SimulationRequest req) {
        var json = JsonUtility.ToJson(req);
        // Send to kernel via HTTP/TCP
        var response = SendToKernel(json);
        return JsonUtility.FromJson<SimulationResponse>(response);
    }
}
```

### Source Engine (C++)

```cpp
// Use nlohmann/json or json11
#include <nlohmann/json.hpp>
```

## Development

### Build Everything

```bash
cargo build --workspace
```

### Run Tests

```bash
cargo test --workspace
```

### Benchmark

```bash
cargo bench -p kernel
```

## Roadmap

- [x] JSON protocol definition
- [x] WASM runtime with wasmtime
- [x] Rayon batch processing
- [x] Ollama narrator integration
- [ ] TCP/HTTP server for kernel
- [ ] Unity client example
- [ ] Source Engine client example
- [ ] WebAssembly System Interface (WASI) support

## License

Dual-licensed under MIT or Apache-2.0.

## Hosting

This project is hosted on [Codeberg](https://codeberg.org/yourusername/mana-core) - an open-source, non-profit Git hosting platform.
