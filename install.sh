#!/bin/sh
# ula installer ♡
#
# From a checkout:
#   ./install.sh
#
# From the internet (no checkout needed):
#   curl -fsSL https://raw.githubusercontent.com/0xClumzZy/ula/main/install.sh | sh
#
# Options:
#   --prefix DIR    install into DIR/bin     (default: ~/.local, /usr/local as root)
#   --uninstall     remove the installed binary
#   -h, --help      show this help
#
# Env overrides:
#   ULA_REPO       git URL to clone when there is no checkout
#   ULA_PREFIX     same as --prefix
set -eu

REPO="${ULA_REPO:-https://github.com/0xClumzZy/ula.git}"
BIN_NAME="ula"

PREFIX="${ULA_PREFIX:-}"
UNINSTALL=0

usage() {
    cat <<'EOF'
ula installer

usage: install.sh [options]

options:
  --prefix DIR    install into DIR/bin     (default: ~/.local, /usr/local as root)
  --uninstall     remove the installed binary
  -h, --help      show this help

env:
  ULA_REPO       git URL to clone when run without a checkout
  ULA_PREFIX     same as --prefix
EOF
}

while [ $# -gt 0 ]; do
    case "$1" in
    --prefix)
        [ $# -ge 2 ] || { echo "ula: --prefix needs a directory" >&2; exit 1; }
        PREFIX="$2"
        shift 2
        ;;
    --prefix=*)
        PREFIX="${1#--prefix=}"
        shift
        ;;
    --uninstall)
        UNINSTALL=1
        shift
        ;;
    -h | --help)
        usage
        exit 0
        ;;
    *)
        echo "ula: unknown option: $1 (try --help)" >&2
        exit 1
        ;;
    esac
done

if [ -t 1 ] && [ -z "${NO_COLOR:-}" ] && [ "${TERM:-}" != "dumb" ]; then
    PINK=$(printf '\033[38;2;255;143;171m')
    LAVENDER=$(printf '\033[38;2;196;181;253m')
    RED=$(printf '\033[38;2;255;99;99m')
    DIM=$(printf '\033[2m')
    RESET=$(printf '\033[0m')
else
    PINK='' LAVENDER='' RED='' DIM='' RESET=''
fi

step() { printf '  %s %s\n' "${LAVENDER}→${RESET}" "$*"; }
ok() { printf '  %s %s\n' "${PINK}♡${RESET}" "$*"; }
die() {
    printf '  %s %s\n' "${RED}✖${RESET}" "$*" >&2
    exit 1
}

# ------------------------------------------------------------------ destination

if [ -z "$PREFIX" ]; then
    if [ "$(id -u)" = "0" ]; then
        PREFIX="/usr/local"
    else
        [ -n "${HOME:-}" ] || die "HOME is not set - pass --prefix"
        PREFIX="$HOME/.local"
    fi
fi
BIN_DIR="$PREFIX/bin"

printf '\n  %s %s\n\n' "${PINK}♡${RESET}" "ula installer"

if [ "$UNINSTALL" = "1" ]; then
    if [ -e "$BIN_DIR/$BIN_NAME" ]; then
        rm -f "$BIN_DIR/$BIN_NAME"
        ok "removed $BIN_DIR/$BIN_NAME"
    else
        printf '  %s\n' "${DIM}nothing to remove at $BIN_DIR/$BIN_NAME${RESET}"
    fi
    printf '\n'
    exit 0
fi

# ----------------------------------------------------------------- source tree

# When piped from curl, $0 is the shell itself - this resolves to the cwd,
# which is only used if it happens to be a ula checkout.
SCRIPT_DIR=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)

if [ -f "$SCRIPT_DIR/Cargo.toml" ] && grep -q '^name *= *"ula"' "$SCRIPT_DIR/Cargo.toml" 2>/dev/null; then
    SRC="$SCRIPT_DIR"
else
    command -v git >/dev/null 2>&1 ||
        die "git not found - clone the repo yourself and run ./install.sh"
    TMP=$(mktemp -d "${TMPDIR:-/tmp}/ula-install.XXXXXX")
    trap 'rm -rf "$TMP"' EXIT INT TERM
    step "fetching $REPO"
    GIT_TERMINAL_PROMPT=0 git clone --depth 1 "$REPO" "$TMP/ula" >/dev/null 2>&1 ||
        die "could not clone $REPO (set ULA_REPO to your fork)"
    SRC="$TMP/ula"
fi

command -v cargo >/dev/null 2>&1 ||
    die "ula needs Rust to build - install it from https://rustup.rs"

step "building ula (release mode, this can take a minute)"
(cd "$SRC" && cargo build --release --quiet) || die "cargo build failed"

[ -x "$SRC/target/release/$BIN_NAME" ] || die "build finished but the binary is missing"

# --------------------------------------------------------------------- install

mkdir -p "$BIN_DIR" || die "could not create $BIN_DIR"
TMP_BIN="$BIN_DIR/.$BIN_NAME.install.$$"
cp "$SRC/target/release/$BIN_NAME" "$TMP_BIN" || die "could not write to $BIN_DIR"
chmod 755 "$TMP_BIN"
mv -f "$TMP_BIN" "$BIN_DIR/$BIN_NAME" || {
    rm -f "$TMP_BIN"
    die "could not install to $BIN_DIR/$BIN_NAME"
}

ok "installed ula → $BIN_DIR/$BIN_NAME"

case ":${PATH:-}:" in
*":$BIN_DIR:"*) ;;
*)
    printf '\n  %s\n' "${DIM}your shell does not know about $BIN_DIR yet:${RESET}"
    printf '    export PATH="%s:$PATH"\n' "$BIN_DIR"
    printf '  %s\n' "${DIM}(add it to ~/.zshrc or ~/.bashrc)${RESET}"
    ;;
esac

printf '\n  %s\n' "${DIM}then hook it into your shell:${RESET}"
printf '    %s\n' "${LAVENDER}command -v ula >/dev/null && ula${RESET}"
printf '  %s\n\n' "${DIM}(add that line to ~/.zshrc or ~/.bashrc)${RESET}"
