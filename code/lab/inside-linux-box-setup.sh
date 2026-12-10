#!/bin/sh
# Runs inside the Linux box (linux-box.sh create|setup): the tools a reader on
# Ubuntu 24.04 installs, and nothing else. Safe to repeat. (curl is for
# rustup and the lab's pinned downloads; python3-venv only for the VDAF
# Python reference, a referee. The VDAF clone, its venv and the Bristol
# circuits come from each checkout's lab script, like on the Mac.)
set -e
sudo apt-get update -q
sudo DEBIAN_FRONTEND=noninteractive apt-get install -y -q --no-install-recommends \
  curl ca-certificates build-essential git python3 python3-venv xxd
if [ ! -x "$HOME/.cargo/bin/rustup" ]; then
  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs |
    sh -s -- -y -q --profile minimal --default-toolchain "$RUST"
fi
. "$HOME/.cargo/env"
rustup toolchain install "$RUST" --profile minimal -c rustfmt -c clippy
# The versions the chapters' "Tested on" lists quote for Linux:
. /etc/os-release && echo "os: $PRETTY_NAME ($(uname -m))"
echo "rust: $(rustc +"$RUST" --version)"
echo "python: $(python3 --version)"
echo "VDAF vectors, its Python reference and the Bristol circuits: from the lab script in each checkout"
