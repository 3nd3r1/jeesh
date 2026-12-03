#!/usr/bin/env bash
set -euo pipefail

# Self-contained interactive demo of jeesh on an isolated tmux socket.
# Never touches your live tmux server or runtime hook state.

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
TMPDIR_DEMO="$(mktemp -d /tmp/jd-XXXXXX)"
SOCKET="jeesh-demo-$$"
RUNTIME_DIR="$TMPDIR_DEMO/runtime"
CLAUDE_DIR="$TMPDIR_DEMO/claude-sessions"
mkdir -p "$RUNTIME_DIR" "$CLAUDE_DIR" "$TMPDIR_DEMO/projects/api" "$TMPDIR_DEMO/projects/web" "$TMPDIR_DEMO/projects/infra"

cleanup() {
  TMUX= TMUX_PANE= TMUX_TMPDIR="$TMPDIR_DEMO" tmux -L "$SOCKET" kill-server >/dev/null 2>&1 || true
  rm -rf "$TMPDIR_DEMO"
}
trap cleanup EXIT

if [ -n "${JEESH_BIN:-}" ] && [ -x "$JEESH_BIN" ]; then
  :
elif [ -x "$ROOT/target/debug/jeesh" ]; then
  JEESH_BIN="$ROOT/target/debug/jeesh"
elif [ -x "$ROOT/target/release/jeesh" ]; then
  JEESH_BIN="$ROOT/target/release/jeesh"
elif command -v jeesh >/dev/null 2>&1; then
  JEESH_BIN="$(command -v jeesh)"
else
  echo "Building jeesh..."
  (cd "$ROOT" && cargo build --quiet)
  JEESH_BIN="$ROOT/target/debug/jeesh"
fi

cat > "$TMPDIR_DEMO/pane_api.sh" << 'EOF'
printf '\033[1mclaude\033[0m · api-auth\n\n'
printf '\033[97m●\033[39m Updated JWT refresh middleware and added rotation tests.\n\n'
printf '\033[33m● Permission requested\033[39m\n'
printf '  Bash: \033[36mcargo test --package auth\033[39m\n\n'
printf '  \033[32m❯ 1. Yes, allow once\033[39m\n'
printf '    2. Yes, allow for this session\n'
printf '    3. No, tell Claude what to do differently\n'
while IFS= read -r line; do
  printf '\n\033[32m✓ Received:\033[39m %s\n' "$line"
done
EOF

cat > "$TMPDIR_DEMO/pane_ui.sh" << 'EOF'
printf '\033[1magy\033[0m · web-checkout\n\n'
printf '\033[32m●\033[39m \033[1m\033[33mRan\033[0m 4 commands (npm test, tsc --noEmit)\n'
printf '\033[36m◐\033[39m Refactoring CartSummary responsive layout...\n'
printf '\033[90m──────────────────────────────────────────────\033[39m\n'
printf '\033[94m>\033[39m '
while IFS= read -r line; do
  printf '\n\033[36m→ Prompt:\033[39m %s\n' "$line"
done
EOF

cat > "$TMPDIR_DEMO/pane_infra.sh" << 'EOF'
printf '\033[1mclaude\033[0m · nixos-deploy\n\n'
printf '\033[32m✓\033[39m All 14 checks passed on staging flake.\n'
printf '\033[2m\033[37mWaiting for next instruction.\033[0m\n\n'
printf '\033[39m❯ '
while IFS= read -r line; do
  printf '\n\033[32m✓ Received:\033[39m %s\n' "$line"
done
EOF

tmux_demo() {
  TMUX= TMUX_PANE= TMUX_TMPDIR="$TMPDIR_DEMO" tmux -L "$SOCKET" -f /dev/null "$@"
}

PANE_API="$(tmux_demo new-session -d -s api -c "$TMPDIR_DEMO/projects/api" -P -F '#{pane_id}' "bash -c 'exec -a claude bash $TMPDIR_DEMO/pane_api.sh'")"
PANE_UI="$(tmux_demo new-session -d -s web -c "$TMPDIR_DEMO/projects/web" -P -F '#{pane_id}' "bash -c 'exec -a agy bash $TMPDIR_DEMO/pane_ui.sh'")"
PANE_INFRA="$(tmux_demo new-session -d -s infra -c "$TMPDIR_DEMO/projects/infra" -P -F '#{pane_id}' "bash -c 'exec -a claude bash $TMPDIR_DEMO/pane_infra.sh'")"
tmux_demo select-pane -t "$PANE_UI" -T "web-checkout"

cat > "$CLAUDE_DIR/1001.json" << EOF
{"pid":1001,"sessionId":"demo-api","cwd":"/code/api","name":"api-auth","startedAt":1700000000,"tmux":"api:@0.${PANE_API}"}
EOF

cat > "$CLAUDE_DIR/1002.json" << EOF
{"pid":1002,"sessionId":"demo-infra","cwd":"/code/infra","name":"nixos-deploy","startedAt":1700000010,"tmux":"infra:@0.${PANE_INFRA}"}
EOF

# Give the mock panes a moment to exec with argv[0] = claude / agy.
sleep 0.25

printf '{"hook_event_name":"Stop"}' \
  | XDG_RUNTIME_DIR="$RUNTIME_DIR" "$JEESH_BIN" hook Stop --pane "$PANE_INFRA" >/dev/null
printf '{"hookEventName":"PreInvocation","lastUserInput":"Refactor CartSummary"}' \
  | XDG_RUNTIME_DIR="$RUNTIME_DIR" "$JEESH_BIN" hook PreInvocation --pane "$PANE_UI" >/dev/null
printf '{"hook_event_name":"Notification","message":"Allow cargo test?"}' \
  | XDG_RUNTIME_DIR="$RUNTIME_DIR" "$JEESH_BIN" hook Notification --pane "$PANE_API" >/dev/null

JEESH_TMUX_SOCKET="$SOCKET" \
TMUX_TMPDIR="$TMPDIR_DEMO" \
XDG_RUNTIME_DIR="$RUNTIME_DIR" \
JEESH_CLAUDE_SESSIONS_DIR="$CLAUDE_DIR" \
JEESH_CONFIG="$TMPDIR_DEMO/config.toml" \
  "$JEESH_BIN"
