#!/bin/bash
# MartinView - Development Server Script
set -e

echo "🎬 MartinView - Starting Development Server"
echo "=========================================="

# Check if config exists
if [ ! -f "config.toml" ]; then
    if [ -f "config.example.toml" ]; then
        echo "⚙️  Creating config.toml from example..."
        cp config.example.toml config.toml
        echo "⚠️  Don't forget to add your TMDb API key to config.toml!"
    else
        echo "❌ config.example.toml not found"
        exit 1
    fi
fi

# Copy config to backend if needed
if [ ! -f "backend/config.toml" ]; then
    cp config.toml backend/
fi

# Source Rust environment
source "$HOME/.cargo/env"

echo ""
echo "🦀 Starting Rust backend..."
cd backend
cargo run
