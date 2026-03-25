#!/bin/bash
# Format all code (Rust and Frontend)

set -e

echo "Formatting Rust code..."
cargo fmt

echo "Formatting Frontend code..."
cd frontend
npm run format
cd ..

echo "All code formatted!"
