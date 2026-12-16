#!/bin/bash

set -euo pipefail

target="${2:-x86_64-unknown-linux-musl}"
release_pattern="${1:-target/$target/release}"
release_dir=${release_pattern//%s/spin}
source_bin="$release_dir/containerd-shim-spin-v2"
shim_path="deployments/kind/.tmp/containerd-shim-spin-v2"

mkdir -p "$(dirname "$shim_path")"
if [ ! -e "$shim_path" ] || [ ! "$source_bin" -ef "$shim_path" ]; then
    cp "$source_bin" "$shim_path"
fi
echo ">>> staged shim from $source_bin"