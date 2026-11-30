#!/usr/bin/env bash

set -euo pipefail

repo_url="https://github.com/srussier-luna/weathr.git"
source_dir="$HOME/.weathr"
bin_dir="$HOME/.local/bin"
path_line='export PATH="$HOME/.local/bin:$PATH"'

say() {
    printf '[weathr] %s\n' "$1"
}

fail() {
    say "$1" >&2
    exit 1
}

require_git() {
    if git --version >/dev/null 2>&1; then
        return
    fi
    if [ "$(uname -s)" = "Darwin" ]; then
        fail "Il faut git. Lance xcode-select --install, puis relance l'installation."
    fi
    fail "Il faut git. Installe le paquet git, puis relance l'installation."
}

require_rust() {
    if command -v cargo >/dev/null 2>&1; then
        return
    fi
    say "Installation de Rust…"
    curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y
    . "$HOME/.cargo/env"
}

shell_profile() {
    case "$(basename "${SHELL:-}")" in
        zsh) printf '%s\n' "$HOME/.zshrc" ;;
        *) printf '%s\n' "$HOME/.bashrc" ;;
    esac
}

add_to_path() {
    local profile
    profile="$(shell_profile)"
    if [ -f "$profile" ] && grep -qxF "$path_line" "$profile"; then
        return 1
    fi
    printf '\n%s\n' "$path_line" >>"$profile"
    say "~/.local/bin ajouté au PATH dans ${profile/#$HOME/~}."
}

main() {
    require_git

    if [ -e "$source_dir" ]; then
        say "weathr est déjà installé, il se met à jour tout seul."
        exit 0
    fi

    require_rust

    say "Téléchargement de weathr…"
    git clone --quiet -b main "$repo_url" "$source_dir"

    say "Compilation, ça prend quelques minutes…"
    if ! cargo build --release --manifest-path "$source_dir/Cargo.toml"; then
        rm -rf "$source_dir"
        fail "La compilation a échoué. Relance l'installation."
    fi

    mkdir -p "$bin_dir"
    cp "$source_dir/target/release/weathr" "$bin_dir/weathr"

    case ":$PATH:" in
        *":$bin_dir:"*) say "C'est installé. Lance weathr." ;;
        *)
            add_to_path || true
            say "Ouvre un nouveau terminal, puis lance weathr."
            ;;
    esac
}

main "$@"
