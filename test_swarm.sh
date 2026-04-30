#!/bin/bash
# Test script: Send swarm payload to kernel and display response

# Start kernel if not running
if ! ss -tlnp 2>/dev/null | grep -q 6969; then
    echo "Starting kernel server..."
    cd /home/nutypebuddha/Projects/Mana-Core-V2
    ./target/release/kernel server 6969 > /tmp/kernel.log 2>&1 &
    sleep 2
fi

# Create swarm payload
cat > /tmp/swarm.json << 'EOF'
{
  "tick_rate": 60,
  "max_ticks": 100,
  "scenario_id": "swarm_test",
  "world_state": {
    "seed": 42,
    "terrain": "flat",
    "weather": "clear"
  },
  "agents": [
    {"id": "bot_01", "wasm_module": "patrol_bot.wasm", "stats": {"hp": 100}, "inventory": []},
    {"id": "bot_02", "wasm_module": "patrol_bot.wasm", "stats": {"hp": 100}, "inventory": []},
    {"id": "bot_03", "wasm_module": "patrol_bot.wasm", "stats": {"hp": 100}, "inventory": []},
    {"id": "bot_04", "wasm_module": "patrol_bot.wasm", "stats": {"hp": 100}, "inventory": []},
    {"id": "bot_05", "wasm_module": "patrol_bot.wasm", "stats": {"hp": 100}, "inventory": []},
    {"id": "bot_06", "wasm_module": "patrol_bot.wasm", "stats": {"hp": 100}, "inventory": []},
    {"id": "bot_07", "wasm_module": "patrol_bot.wasm", "stats": {"hp": 100}, "inventory": []},
    {"id": "bot_08", "wasm_module": "patrol_bot.wasm", "stats": {"hp": 100}, "inventory": []},
    {"id": "bot_09", "wasm_module": "patrol_bot.wasm", "stats": {"hp": 100}, "inventory": []},
    {"id": "bot_10", "wasm_module": "patrol_bot.wasm", "stats": {"hp": 100}, "inventory": []}
  ]
}
EOF

echo "Sending swarm payload to kernel on port 6969..."
cat /tmp/swarm.json | nc -w 5 -q 2 localhost 6969 | head -100

echo ""
echo "Swarm test complete!"
