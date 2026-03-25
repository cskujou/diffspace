#!/bin/bash
# Run Rust clippy check

echo "Running cargo clippy..."
cargo clippy --all-targets --allow warnings
