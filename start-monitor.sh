#!/bin/bash

# Required parameters:
# @raycast.schemaVersion 1
# @raycast.title Start Screen Monitor
# @raycast.mode silent

# Optional parameters:
# @raycast.icon 🖥️
# @raycast.packageName Screen Monitor

# Documentation:
# @raycast.description Starts the Rust screen monitor service in the background.
# @raycast.author Karson Tan

BINARY_PATH="./target/release/screen-monitor"

if [ ! -f "$BINARY_PATH" ]; then
  echo "Error: Binary not found. Please run 'cargo build --release' first."
  exit 1
fi

# Run the binary in the background and disown it so it keeps running after the script exits
nohup "$BINARY_PATH" > /dev/null 2>&1 &

echo "Screen Monitor started!"
