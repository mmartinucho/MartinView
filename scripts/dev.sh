#!/bin/bash
# MartinView - Development Server Script
set -e

# Colors
GREEN='\033[0;32m'
BLUE='\033[0;34m'
NC='\033[0m'

echo "🎬 MartinView - Starting Development Environment"
echo "================================================"

# Function to kill all child processes on exit
cleanup() {
    echo ""
    echo "🛑 Shutting down servers..."
    kill $(jobs -p) 2>/dev/null
    exit
}
trap cleanup SIGINT SIGTERM

# Check config
if [ ! -f "config.toml" ]; then
    if [ -f "config.example.toml" ]; then
        echo "⚙️  Creating config.toml from example..."
        cp config.example.toml config.toml
    fi
fi

# Ensure backend config exists
if [ ! -f "backend/config.toml" ]; then
    cp config.toml backend/
fi

# 1. Start Backend (Background)
echo -e "${GREEN}🦀 Starting Rust Backend on internal port 8080...${NC}"
cd backend
source "$HOME/.cargo/env"
cargo run --quiet &
BACKEND_PID=$!
cd ..

# Wait a bit for backend to initialize
sleep 2

# 2. Start Frontend (Foreground, but concurrent)
echo -e "${BLUE}⚛️  Starting React Frontend on http://localhost:5173...${NC}"
cd web
pnpm dev &
FRONTEND_PID=$!
cd ..

echo ""
echo "✅ Environment Ready!"
echo "   Frontend: http://localhost:5173"
echo "   Backend:  http://localhost:8080"
echo "   Press Ctrl+C to stop both."
echo ""

# Wait for both processes
wait $BACKEND_PID $FRONTEND_PID
