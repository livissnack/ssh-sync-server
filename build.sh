#!/usr/bin/env bash
set -euo pipefail

cd "$(dirname "$0")"

echo "==> cargo build --release"
cargo build --release

echo "==> docker build"
docker build -t ssh-sync-server:latest .

echo "==> done: ssh-sync-server:latest"
