# rlm-mcp: The Recursive Project Brain

`rlm-mcp` is an advanced Model Context Protocol (MCP) server that transforms your local repository into a **"Shared Project Brain."** It uses recursive reasoning (via [RLM](https://github.com/alexzhang13/rlm)) and local LLMs (Ollama) to analyze, reason, and remember your project's architecture, helping teams maintain deep understanding of complex codebases like Grails Core.

## Features
- **You control installs:** `install.sh` sets things up. The server only checks, and never installs, downloads or updates anything.
- **Persistent Knowledge:** Distills recursive reasoning into portable YAML knowledge bases that can be checked into Git.
- **Workspace-Aware:** Automatically discovers project configurations in `.mcp/` or `.rlm/` folders.
- **Recursive Reasoning:** Uses multi-step LLM loops to trace complex class hierarchies and architectural patterns.

## Installation

First install [Ollama](https://ollama.com/download) and [uv](https://docs.astral.sh/uv/), start Ollama, then from a clone of this repository run:
```bash
./install.sh
```
It sets up the Python bridge in `~/.cache/rlm-mcp/bridge` and downloads a small model (about 1.3 GB; set `RLM_MODEL` for another, and pass the same name as `model_name`). Then get the server binary one of these ways.

### For Developers (via Cargo)
If you have [Rust](https://rustup.rs/) installed:
```bash
cargo install --git https://github.com/borinquenkid/rlm-mcp
```

### For Users (Pre-compiled Binaries)
1. Download the latest binary for your OS from the [Releases page](https://github.com/borinquenkid/rlm-mcp/releases).
2. Rename the file to `rlm-mcp` and move it to your `/usr/local/bin` (or equivalent).
3. Ensure the binary is executable: `chmod +x rlm-mcp`.

## Using a hosted model instead of Ollama
Set three variables in your MCP client's `env` for this server. Any OpenAI-compatible service works.

| Variable | Claude example |
|---|---|
| `RLM_BASE_URL` | `https://api.anthropic.com/v1/` |
| `RLM_MODEL` | `claude-haiku-5-5` |
| `RLM_API_KEY` | your key (keep it out of files you commit) |

Your prompts and the code context they include are sent to that service. Code written by the model still runs on your machine.

## Project Structure
- `.mcp/`: Configuration and project-specific knowledge base.
- `knowledge_base/`: Distilled "permanent facts" about your project (version-controlled).
- `trajectories/`: Raw logs of every "thinking" session (ignored by Git).

## Multi-Agent Configuration
`rlm-mcp` is designed to orchestrate multiple specialized AI tools. You can "inject" sub-MCP servers into the Master Brain by adding them to `.mcp/rlm_config.json`:

```json
{
  "sub_servers": {
    "git": {
      "command": "npx",
      "args": ["-y", "@modelcontextprotocol/server-git", "--repository", "."]
    }
  }
}
```

Once defined, `rlm-mcp` will automatically discover these tools, making them available to your recursive reasoning engine (e.g., `mcp.git.get_diff()`).

## Usage with MCP Clients
To use `rlm-mcp` in your IDE (like Claude Desktop), add this to your MCP configuration:

```json
{
  "mcpServers": {
    "rlm-mcp": {
      "command": "/path/to/rlm-mcp"
    }
  }
}
```
If something is missing, the server still starts and the tool call tells you to run `install.sh`.
