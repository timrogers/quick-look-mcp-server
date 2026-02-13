# quick-look-mcp-server

An MCP server for macOS to allow agents to present files to users using macOS's Quick Look feature.

## Features

- **preview_file tool**: Preview any file using macOS Quick Look
  - Validates file existence before attempting to preview
  - Calls `qlmanage -p <path>` under the hood
  - Returns success/error messages

## Installation

### Prerequisites

- macOS (required for Quick Look functionality)
- Rust 1.70 or later

### Build from Source

```bash
cargo build --release
```

The compiled binary will be available at `target/release/quick-look-mcp-server`.

## Usage

This is an MCP (Model Context Protocol) server that communicates via stdio. It should be configured in your MCP client (e.g., Claude Desktop, VS Code with MCP extension).

### Configuration Example

Add this to your MCP client configuration:

```json
{
  "mcpServers": {
    "quick-look": {
      "command": "/path/to/quick-look-mcp-server/target/release/quick-look-mcp-server"
    }
  }
}
```

### Tool: preview_file

**Parameters:**
- `file_path` (string, required): The path to the file to preview

**Example usage:**
```json
{
  "tool": "preview_file",
  "arguments": {
    "file_path": "/Users/username/Documents/example.pdf"
  }
}
```

The tool will:
1. Validate that the file exists
2. Open the file using Quick Look (`qlmanage -p`)
3. Return a success or error message

## Development

### Running Tests

```bash
cargo test
```

### Running the Server Manually

```bash
cargo run
```

The server will wait for MCP protocol messages on stdin and respond on stdout.

## License

See LICENSE file for details.
