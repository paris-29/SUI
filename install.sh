#!/usr/bin/env bash
set -euo pipefail

BOLD='\033[1m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
RED='\033[0;31m'
NC='\033[0m'

info()  { echo -e "${GREEN}[SUI]${NC} $1"; }
warn()  { echo -e "${YELLOW}[WARN]${NC} $1"; }
err()   { echo -e "${RED}[ERR]${NC} $1"; }
step()  { echo -e "\n${BOLD}━━━ $1 ━━━${NC}"; }

DIR="$(cd "$(dirname "$0")" && pwd)"
cd "$DIR"

step "Checking prerequisites"

if ! command -v cargo &>/dev/null; then
    err "Rust/Cargo not found. Install it first:"
    echo "  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh"
    exit 1
fi
info "cargo found: $(cargo --version)"

RUST_VERSION=$(rustc --version | cut -d' ' -f2)
RUST_MAJOR=$(echo "$RUST_VERSION" | cut -d'.' -f1)
RUST_MINOR=$(echo "$RUST_VERSION" | cut -d'.' -f2)
if [ "$RUST_MAJOR" -lt 1 ] || { [ "$RUST_MAJOR" -eq 1 ] && [ "$RUST_MINOR" -lt 74 ]; }; then
    err "Rust 1.74+ required (found $RUST_VERSION). Run 'rustup update'."
    exit 1
fi
info "rustc version: $RUST_VERSION"

INSTALL_DIR="/usr/local/bin"
USE_SUDO=""
FALLBACK_DIR="$HOME/.local/bin"
if [ ! -w "$INSTALL_DIR" ]; then
    if command -v sudo &>/dev/null && sudo -n true 2>/dev/null; then
        USE_SUDO="sudo"
        warn "No write access to $INSTALL_DIR. Trying with sudo..."
    else
        INSTALL_DIR="$FALLBACK_DIR"
        mkdir -p "$INSTALL_DIR"
        warn "No write access to $INSTALL_DIR and no passwordless sudo."
        warn "Installing to $INSTALL_DIR instead."
        info "Make sure $INSTALL_DIR is in your PATH (e.g. export PATH=\"\$PATH:$INSTALL_DIR\")"
    fi
fi

step "Building SUI (release)"

cargo build --release
info "Build complete: target/release/sui"

step "Installing binary"

if [ -n "$USE_SUDO" ]; then
    $USE_SUDO cp target/release/sui "$INSTALL_DIR/sui"
    $USE_SUDO chmod +x "$INSTALL_DIR/sui"
else
    mkdir -p "$INSTALL_DIR" 2>/dev/null || true
    cp target/release/sui "$INSTALL_DIR/sui"
    chmod +x "$INSTALL_DIR/sui"
fi
info "Installed to $INSTALL_DIR/sui"

step "Verifying installation"

if command -v sui &>/dev/null; then
    info "sui is now available: $(which sui)"
    sui --version 2>/dev/null || true
else
    warn "Installed but not in PATH. Add $INSTALL_DIR to your PATH or re-source your shell config."
fi

step "Initializing git"

if [ ! -d ".git" ]; then
    git init
    info "Git repository initialized"
else
    info "Git repository already exists"
fi

if [ ! -f ".gitignore" ]; then
    cat > .gitignore << 'GITEOF'
target/
*.zip
*.tar.gz
.DS_Store
*.swp
*.swo
*~
GITEOF
    info ".gitignore created"
fi

step "Creating distribution archive"

ZIP_NAME="sui-$(date +%Y%m%d).zip"
if command -v zip &>/dev/null; then
    zip -r "$ZIP_NAME" . -x 'target/*' '.git/*' '*.zip' '*.tar.gz' > /dev/null
    info "Archive created: $ZIP_NAME"
else
    TAR_NAME="sui-$(date +%Y%m%d).tar.gz"
    tar -czf "$TAR_NAME" --exclude='target' --exclude='.git' --exclude='*.zip' --exclude='*.tar.gz' .
    info "Archive created: $TAR_NAME (zip not available, used tar.gz)"
fi

step "Done"

echo ""
echo -e "  ${BOLD}SUI ${GREEN}v0.1.0${NC} installed successfully."
echo ""
echo -e "  Run:  ${BOLD}sui${NC}"
echo ""
echo -e "  ${YELLOW}Tip:${NC} Open a terminal of adequate size (≥80×24) for best experience."
echo -e "       Mouse support requires a terminal that supports SGR mouse sequences."
echo ""
