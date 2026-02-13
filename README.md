# quick-look-mcp-server

🔎 MCP server for macOS allowing agents to present files to users using Quick Look

### Features

- ✅ Preview any file using macOS Quick Look
- ✅ Simple `preview_file` tool
- ✅ Fast, lightweight Rust implementation
- ✅ Validates file existence before previewing

## Installation

* **macOS via [Homebrew](https://brew.sh/)**: `brew tap timrogers/tap && brew install quick-look-mcp-server`
* **macOS via [Cargo](https://doc.rust-lang.org/cargo/), Rust's package manager**: `cargo install quick-look-mcp-server`
* **macOS via direct binary download**: Download the [latest release](https://github.com/timrogers/quick-look-mcp-server/releases/latest) for macOS, then copy the binary to `$PATH`

## Usage

### Visual Studio Code

Use the buttons below to install the server.

[![Install in VS Code](https://img.shields.io/badge/VS_Code-Install_Server-0098FF?style=flat-square&logo=visualstudiocode&logoColor=white)](https://insiders.vscode.dev/redirect/mcp/install?name=quick-look-mcp-server&config=%7B%22type%22%3A%20%22stdio%22%2C%20%22command%22%3A%20%22quick-look-mcp-server%22%7D) [![Install in VS Code Insiders](https://img.shields.io/badge/VS_Code_Insiders-Install_Server-24bfa5?style=flat-square&logo=visualstudiocode&logoColor=white)](https://insiders.vscode.dev/redirect/mcp/install?name=quick-look-mcp-server&config=%7B%22type%22%3A%20%22stdio%22%2C%20%22command%22%3A%20%22quick-look-mcp-server%22%7D&quality=insiders)

### Copilot CLI

1. Start the Copilot CLI by running `copilot`.
2. Run the `/mcp add` command to start adding an MCP server
3. Enter `quick-look` in the "Name" field.
4. Enter `quick-look-mcp-server` in the "Command" field.
5. Enter `"*"` in the "Tools" field.
6. Save by pressing <kbd>Ctrl</kbd>+<kbd>S</kbd>.
7. Check that the tool is working by using the prompt `Preview the file at /path/to/example.pdf`.

### Claude Code

1. Install the MCP server with the `claude mcp add-json` command

```bash
claude mcp add-json quick-look '{"type": "stdio", "command": "quick-look-mcp-server"}'
```

2. Start Claude Code by running `claude`.
3. Check that the tool is working by using the prompt `Preview the file at /path/to/example.pdf`.

### With Other MCP Clients

quick-look-mcp-server communicates via stdin/stdout using the MCP protocol, so it can be used with any MCP-compatible client. Simply configure your client to run the `quick-look-mcp-server` binary.

## Available Tools

### `preview_file`

Preview a file using macOS Quick Look.

**Parameters:**
- `file_path` (string, required): The path to the file to preview

**Example:**
```json
{
  "name": "preview_file",
  "arguments": {
    "file_path": "/Users/username/Documents/example.pdf"
  }
}
```

**Response:**
```
Successfully opened Quick Look preview for /Users/username/Documents/example.pdf
```

## Development

### Building

```bash
cargo build
```

### Testing

```bash
cargo test
```

### Running Locally

```bash
cargo run
```

## Platform Support

- **macOS**: Required (uses macOS Quick Look via `qlmanage`)

## License

MIT License - see [LICENSE](LICENSE) for details.
