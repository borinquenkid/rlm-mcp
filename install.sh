#!/bin/sh
# Installs what rlm-mcp needs. Run it yourself, once; the MCP server never installs anything.
#   ./install.sh          from a clone of this repository (macOS or Linux)
set -eu

src="$(cd "$(dirname "$0")" && pwd)"
dir="${XDG_CACHE_HOME:-$HOME/.cache}/rlm-mcp/bridge"

need() {
    command -v "$1" >/dev/null 2>&1 && return 0
    echo "Missing: $1. Install it first ($2), then run this script again." >&2
    exit 1
}
need ollama "https://ollama.com/download"
need uv "https://docs.astral.sh/uv/getting-started/installation/"

echo "Setting up the Python bridge in $dir"
mkdir -p "$dir"
cp "$src/rlm_bridge.py" "$src/pyproject.toml" "$src/uv.lock" "$dir/"
(cd "$dir" && uv sync --frozen)

echo "Downloading a small model (about 1.3 GB; set RLM_MODEL for another)"
ollama list >/dev/null 2>&1 || { echo "Start Ollama first (open the app, or run: ollama serve)." >&2; exit 1; }
ollama pull "${RLM_MODEL:-llama3.2:1b}"

echo "Done. Add the rlm-mcp binary to your MCP client."
