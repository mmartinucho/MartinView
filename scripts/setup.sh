#!/bin/bash
# MartinView - Setup Environment Script
set -e

echo "🦀 MartinView - Environment Setup"
echo "=================================="
echo ""

# Colors
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
NC='\033[0m' # No Color

# Check if running on WSL2
if grep -qi microsoft /proc/version; then
    echo "✅ Detected WSL2"
else
    echo "⚠️  Not running on WSL2, some features may not work"
fi

# 1. Check and Install Rust
echo ""
echo "📦  Checking Rust installation..."
if command -v rustc &> /dev/null; then
    RUST_VERSION=$(rustc --version)
    echo -e "${GREEN}✅ Rust is installed: $RUST_VERSION${NC}"
else
    echo -e "${YELLOW}⚠️  Rust not found. Installing...${NC}"
    curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y
    source "$HOME/.cargo/env"
    echo -e "${GREEN}✅ Rust installed successfully${NC}"
fi

# Add wasm32 target
echo ""
echo "🎯 Adding wasm32-unknown-unknown target..."
rustup target add wasm32-unknown-unknown

# Install cargo tools
echo ""
echo "🛠️  Installing useful cargo tools..."
cargo install cargo-watch 2>/dev/null || echo "cargo-watch already installed"
cargo install wasm-pack 2>/dev/null || echo "wasm-pack already installed"

# 2. Check Node.js and pnpm
echo ""
echo "📦 Checking Node.js and pnpm..."
if command -v node &> /dev/null; then
    NODE_VERSION=$(node --version)
    echo -e "${GREEN}✅ Node.js is installed: $NODE_VERSION${NC}"
else
    echo -e "${RED}❌ Node.js not found. Please install Node.js 18+${NC}"
    echo "   Install via: https://nodejs.org/ or use nvm"
    exit 1
fi

if command -v pnpm &> /dev/null; then
    PNPM_VERSION=$(pnpm --version)
    echo -e "${GREEN}✅ pnpm is installed: $PNPM_VERSION${NC}"
else
    echo -e "${YELLOW}⚠️  pnpm not found. Installing...${NC}"
    npm install -g pnpm
    echo -e "${GREEN}✅ pnpm installed${NC}"
fi

# 3. Mount D: drive if on WSL2
echo ""
echo "💾 Checking D: drive mount..."
if [ -d "/mnt/d" ]; then
    echo -e "${GREEN}✅ /mnt/d exists${NC}"
    if [ -d "/mnt/d/MartinView" ]; then
        echo -e "${GREEN}✅ /mnt/d/MartinView found!${NC}"
        echo "   Media files: $(find /mnt/d/MartinView -type f \( -name "*.mkv" -o -name "*.mp4" -o -name "*.avi" \) 2>/dev/null | wc -l) video files detected"
    else
        echo -e "${YELLOW}⚠️  /mnt/d/MartinView not found${NC}"
        echo "   Please create this directory or update config.toml"
    fi
else
    echo -e "${YELLOW}⚠️  /mnt/d not mounted${NC}"
    echo "   Run: sudo mkdir -p /mnt/d && sudo mount -t drvfs D: /mnt/d"
    echo "   See docs/WSL2-MOUNT-GUIDE.md for permanent mount setup"
fi

# 4. Clone stremio-core
echo ""
echo "📥 Setting up stremio-core..."
if [ ! -d "stremio-core" ]; then
    echo "   Cloning stremio-core repository..."
    git clone https://github.com/Stremio/stremio-core.git stremio-core
    echo -e "${GREEN}✅ stremio-core cloned${NC}"
else
    echo -e "${GREEN}✅ stremio-core already exists${NC}"
    cd stremio-core
    git pull origin development
    cd ..
fi

# 5. Create config.toml from example
echo ""
echo "⚙️  Setting up configuration..."
if [ ! -f "config.toml" ]; then
    cp config.example.toml config.toml
    echo -e "${GREEN}✅ Created config.toml from example${NC}"
    echo -e "${YELLOW}   Don't forget to add your TMDb API key!${NC}"
else
    echo -e "${GREEN}✅ config.toml already exists${NC}"
fi

# 6. Create necessary directories
echo ""
echo "📁 Creating project directories..."
mkdir -p data logs cache/thumbnails backend/src web/src

# 7. Summary
echo ""
echo "=================================="
echo -e "${GREEN}✅ Setup Complete!${NC}"
echo "=================================="
echo ""
echo "Next steps:"
echo "1. Add TMDb API key to config.toml"
echo "2. Run: ./scripts/dev.sh (to start development)"
echo "3. Or continue with implementation"
echo ""
echo "Documentation: docs/README.md"
echo "Development guide: docs/development/setup.md"
