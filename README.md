> ⚠️ **Beta software** - Things might break or change

## Fork

This is a fork of [jhlee0409/claude-code-history-viewer](https://github.com/jhlee0409/claude-code-history-viewer) with the following changes:

- Converted from desktop app (Tauri) to web application (Axum)
- Remove update system
- Remove feedback system
- Some cleanup and organizational changes

## Why this exists

Claude Code stores conversation history in JSONL files scattered across `~/.claude/projects/`. These are hard to read and search through. This app gives you a proper interface to browse your conversations, see usage stats, and find old discussions.

## Screenshots & Demo

### Main Interface

Browse projects and view conversations with syntax-highlighted code blocks

<p align="center">
  <img width="49%" alt="Main Interface 1" src="https://github.com/user-attachments/assets/45719832-324c-40c3-8dfe-5c70ddffc0a9" />
  <img width="49%" alt="Main Interface 2" src="https://github.com/user-attachments/assets/bb9fbc9d-9d78-4a95-a2ab-a1b1b763f515" />
</p>

### Analytics Dashboard

Activity heatmap and tool usage statistics to understand your usage patterns

<img width="720" alt="Analytics Dashboard" src="https://github.com/user-attachments/assets/77dc026c-8901-47d1-a8ca-e5235b97e945" />

### Token Statistics

Per-project token usage breakdown and session-level analysis

<img width="720" alt="Token Statistics" src="https://github.com/user-attachments/assets/ec5b17d0-076c-435e-8cec-1c6fd74265db" />

### Demo

<img width="720" alt="Demo" src="https://github.com/user-attachments/assets/d3ea389e-a912-433e-b6e2-2e895eaa346d" />

## What it does

**Browse conversations**: Navigate through projects and sessions with a file tree on the left, conversation view on the right.

**Search and filter**: Find specific conversations or messages across your entire history.

**Usage analytics**: See which projects you use most, token usage over time, and activity patterns. Useful for understanding your Claude Code habits.

**Better reading experience**: Syntax highlighted code blocks, properly formatted diffs, and readable message threads instead of raw JSONL.

**Tool output visualization**: Web search results, git operations, and terminal output are displayed in a readable format.

The app also handles large conversation histories without freezing up, and auto-refreshes when new conversations are added.

## Installation

### Prerequisites

- **Node.js 18+** and **pnpm**
- **Rust toolchain** (install from [rustup.rs](https://rustup.rs/))

### Build and Run

```bash
git clone https://github.com/SaitoPhoenix/claude-code-history-viewer.git
cd claude-code-history-viewer
pnpm install
```

#### Development Mode
```bash
# Start frontend and backend separately
pnpm run dev:full

# Or start them individually:
pnpm run dev          # Frontend only (http://localhost:5173)
pnpm run dev:backend  # Backend only (http://localhost:3000)
```

#### Production Mode
```bash
# Build and start embedded web server
pnpm run start:prod   # Builds frontend and starts server at http://localhost:3000
```

## Usage

1. Start the application using one of the commands above
2. Open your browser to the displayed URL (typically http://localhost:3000)
3. The app automatically scans `~/.claude` for conversation data
4. Browse projects in the left sidebar
5. Click any session to view messages
6. Check the analytics tab for usage insights

## Current limitations

- **Beta software** - expect some rough edges
- Large conversation histories (thousands of messages) might be slow to load initially
- Requires manual startup (no system service yet)

## Data privacy

Everything runs locally. No data is sent to any servers. The app only reads files from your `~/.claude` directory.

## Claude directory structure

The app expects this structure:

```
~/.claude/
├── projects/          # Project conversations
│   └── [project-name]/
│       └── *.jsonl    # Conversation files
├── ide/              # IDE data
├── statsig/          # Analytics
└── todos/            # Todo lists
```

## Troubleshooting

**"No Claude data found"**: Make sure you've used Claude Code and have some conversation history. Check that `~/.claude` exists.

**Performance issues**: Try closing other apps if you have very large conversation histories. The app loads everything into memory for now.

**Port already in use**: If port 3000 is busy, kill the existing process or change the port in `src/backend/src/main.rs`.

**Build errors**: Ensure you have the latest Rust toolchain and Node.js 18+.

## Contributing

Pull requests welcome. This is a side project so response times might vary.

## Tech stack

- **Backend**: Rust with Axum web framework
- **Frontend**: React with TypeScript, Vite, Tailwind CSS, and Radix components
- **Architecture**: Web application with embedded frontend (single binary for production)

## License

MIT License - see [LICENSE](LICENSE) file.

---

**Questions or issues?** [Open an issue](https://github.com/SaitoPhoenix/claude-code-history-viewer/issues) with details about your setup and what went wrong.