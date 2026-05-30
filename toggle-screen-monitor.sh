#!/bin/bash

# Required parameters:
# @raycast.schemaVersion 1
# @raycast.title Screen Monitor Service
# @raycast.mode compact

# Optional parameters:
# @raycast.icon 🖥️
# @raycast.argument1 { "type": "text", "placeholder": "status | t: toggle", "optional": true }

# Documentation:
# @raycast.author krsntn
# @raycast.authorURL https://raycast.com/krsntn

# --- Configuration ---
PROJECT_DIR="/Users/karson.tan/Projects/screen-monitor-service"
BINARY_PATH="$PROJECT_DIR/target/release/screen-monitor"
PID_FILE="/tmp/screen-monitor.pid"
LOG_FILE="/tmp/screen-monitor.log"

cd "$PROJECT_DIR" || exit 1

CMD="${1:-status}"

is_running() {
  if [ -f "$PID_FILE" ]; then
    PID=$(cat "$PID_FILE")
    # Verify the process exists AND it's our binary
    if ps -p "$PID" -o command= | grep -q "screen-monitor"; then
      return 0
    else
      rm -f "$PID_FILE"
    fi
  fi
  return 1
}

start_service() {
  if is_running; then
    echo "🟢 Already running (PID: $(cat "$PID_FILE"))"
    exit 0
  fi

  if [ ! -f "$BINARY_PATH" ]; then
    echo "🛠️ Building Rust project..."
    cargo build --release > /dev/null 2>&1
    if [ ! -f "$BINARY_PATH" ]; then
      echo "❌ Build failed. Please run 'cargo build --release' manually."
      exit 1
    fi
  fi

  # Start the Rust binary
  nohup "$BINARY_PATH" > "$LOG_FILE" 2>&1 &
  echo $! > "$PID_FILE"

  sleep 1

  if is_running; then
    echo "🟢 Started (PID: $(cat "$PID_FILE"))"
  else
    echo "❌ Failed to start. Check $LOG_FILE"
  fi
}

stop_service() {
  if is_running; then
    PID=$(cat "$PID_FILE")
    kill "$PID"
    rm -f "$PID_FILE"
    echo "🔴 Stopped"
  else
    echo "🔴 Already stopped"
  fi
}

status() {
  if is_running; then
    echo "Status: 🟢 Running (PID: $(cat "$PID_FILE"))"
  else
    echo "Status: 🔴 Stopped"
  fi
}

toggle() {
  if is_running; then
    stop_service
  else
    start_service
  fi
}

case "$CMD" in
t) toggle ;;
*) status ;;
esac
