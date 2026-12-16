#!/usr/bin/env bash
set -euo pipefail

# Antigravity SmartDNS Desktop — Cross-Platform Installer (Linux & macOS)
# Repository: https://github.com/naderloocodelab/antigravity-smartdns-desktop | License: MIT

REPO="naderloocodelab/antigravity-smartdns-desktop"
BIN_NAME="antigravity-smartdns-desktop"
ALIAS_NAME="ag-smartdns"
INSTALL_DIR="${INSTALL_DIR:-/usr/local/bin}"
UI_LANG="${AG_BYPASS_LANG:-fa}"

say() {
  if [[ "$UI_LANG" == "fa" ]]; then
    printf '%b\n' "$2"
  else
    printf '%b\n' "$1"
  fi
}

say "\033[1;32m==> Installing Antigravity Bypass Desktop ($REPO)...\033[0m" "\033[1;32m==> در حال نصب آنتی‌گراویتی بایپس دسکتاپ ($REPO)...\033[0m"

TMP_DIR="$(mktemp -d)"
trap 'rm -rf "$TMP_DIR"' EXIT

if command -v cargo >/dev/null 2>&1; then
  say "Building release binary with embedded bilingual UI..." "در حال ساخت فایل اجرایی با رابط گرافیکی دوزبانه..."
  git clone --depth 1 "https://github.com/${REPO}.git" "$TMP_DIR/repo"
  (cd "$TMP_DIR/repo" && cargo build --release)
  BUILT_BIN="$TMP_DIR/repo/target/release/${BIN_NAME}"
else
  OS="$(uname -s | tr '[:upper:]' '[:lower:]')"
  ARCH="$(uname -m)"
  case "$ARCH" in
    x86_64|amd64) ARCH_TAG="x64" ;;
    arm64|aarch64) ARCH_TAG="arm64" ;;
    *) say "Unsupported architecture: $ARCH" "معماری پشتیبانی نمی‌شود: $ARCH"; exit 1 ;;
  esac
  ASSET_URL="https://github.com/${REPO}/releases/latest/download/${BIN_NAME}-${OS}-${ARCH_TAG}"
  BUILT_BIN="$TMP_DIR/${BIN_NAME}"
  curl -fsSL "$ASSET_URL" -o "$BUILT_BIN"
fi

USE_SUDO=0
if [[ ! -w "$INSTALL_DIR" ]]; then USE_SUDO=1; fi

TARGET="${INSTALL_DIR}/${BIN_NAME}"
ALIAS_TARGET="${INSTALL_DIR}/${ALIAS_NAME}"

if [[ "$USE_SUDO" -eq 1 ]]; then
  sudo mkdir -p "$INSTALL_DIR"
  sudo cp "$BUILT_BIN" "$TARGET"
  sudo chmod 755 "$TARGET"
  sudo ln -sf "$TARGET" "$ALIAS_TARGET"
else
  mkdir -p "$INSTALL_DIR"
  cp "$BUILT_BIN" "$TARGET"
  chmod 755 "$TARGET"
  ln -sf "$TARGET" "$ALIAS_TARGET"
fi

say "\n\033[32m✔ Installed! Run 'ag-bypass' to launch the Bilingual Desktop UI.\033[0m" "\n\033[32m✔ نصب انجام شد! دستور 'ag-bypass' را برای باز کردن رابط گرافیکی دوزبانه اجرا کنید.\033[0m"
