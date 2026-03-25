# Diffspace

[中文版](README_zh.md)

A local text and directory comparison tool with web UI.

[![CI](https://github.com/diffspace/diffspace/actions/workflows/ci.yml/badge.svg)](https://github.com/diffspace/diffspace/actions/workflows/ci.yml)

## Features

- **Directory Comparison**: Compare two directories and visualize differences
- **File Comparison**: View line-by-line differences between files
- **Mirror Mode**: Automatically select corresponding files in both spaces
- **Benchmark Mode**: Compare against a reference space, hiding extra files
- **Theme System**: Light/dark themes with 7 accent colors
- **Drag & Drop**: Drop folders or files to create spaces

## Quick Start

### Prerequisites

- Rust 1.75+
- Node.js 18+
- npm 9+

### Build & Run

```bash
# Clone the repository
git clone https://github.com/cskujou/diffspace.git
cd diffspace

# Build the project
cargo build --release

# Run the application
cargo run -- --port 3000
```

Or use the built binary:

```bash
./target/release/diffspace --port 3000
```

### Frontend Development

```bash
# Install dependencies
cd frontend
npm install

# Start dev server
npm run dev

# Build for production
npm run build
```

## Usage

### Command Line

```bash
# Start GUI, manually select spaces
diffspace

# Start with one directory as Space A
diffspace /path/to/dir1

# Start with two directories, auto-compare
diffspace /path/to/dir1 /path/to/dir2

# Start with files
diffspace file1.txt file2.txt
```

### Web Interface

1. Open `http://127.0.0.1:3000` in your browser
2. Drag & drop folders or files to create spaces
3. Select Space A and Space B from the panels
4. Click "Compare" or use auto-compare
5. Browse directory tree and view file differences

### Theme & Modes

- **Light/Dark Theme**: Click the theme button in header
- **Accent Colors**: Click color buttons to change accent (gray, white, pink, blue, green, yellow, purple)
- **Mirror Mode**: Toggle to auto-select corresponding files
- **Benchmark Mode**: Select A or B as reference to hide extra items

## Project Structure

```
diffspace/
├── src/                    # Rust backend
│   ├── main.rs            # Entry point
│   ├── server.rs          # HTTP server
│   ├── space.rs           # Space management
│   ├── scanner.rs         # Directory scanning
│   ├── comparator.rs      # Directory comparison
│   ├── diff.rs            # Text diff algorithm
│   ├── file_reader.rs     # File content reading
│   └── logger.rs           # Structured logging
├── frontend/              # React frontend
│   ├── src/
│   │   ├── components/    # React components
│   │   ├── store.ts       # Zustand state
│   │   └── index.css      # Styles
├── scripts/               # Code quality scripts
├── .github/workflows/     # CI configuration
└── LICENSE                # MIT License
```

## Tech Stack

- **Backend**: Rust + Axum + tokio + similar
- **Frontend**: React 18 + TypeScript + Zustand + Vite
- **Styling**: CSS Variables

## Code Quality

```bash
# Run all checks
bash scripts/check.sh

# Format code
bash scripts/format.sh

# Individual checks
bash scripts/check-rust-fmt.sh
bash scripts/check-rust-clippy.sh
bash scripts/check-frontend-ts.sh
bash scripts/check-frontend-lint.sh
```

## License

MIT License - see [LICENSE](LICENSE) for details.
