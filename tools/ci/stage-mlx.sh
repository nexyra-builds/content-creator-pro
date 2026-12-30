#!/bin/bash
# CC-143 / CC-214-sub-1. Native, model-free Apple silicon runtime.
set -euo pipefail
[[ $(uname -s) == Darwin && $(uname -m) == arm64 ]]
payload=${1:-build/payload}
manifest="$payload/runtime-manifest.json"
root="$PWD/build/ccpro-mlx"
mkdir -p "$root"
cd "$root"
curl --fail --location --retry 3 https://codeload.github.com/ml-explore/mlx-c/tar.gz/refs/tags/v0.4.1 -o binding.tar.gz
curl --fail --location --retry 3 https://codeload.github.com/ml-explore/mlx/tar.gz/refs/tags/v0.30.1 -o core.tar.gz
shasum -a 256 -c <<'CHECKSUMS'
e22b51b810b9c3bdce8c0df0d6112ca8e8a49ce0ea78b504e1bdbb59d731f5d8  binding.tar.gz
889a37d791947e0633aa55da65d2f1c4a20cba7b0bcf41acfdfa2af2efca417b  core.tar.gz
CHECKSUMS
tar -xzf binding.tar.gz
tar -xzf core.tar.gz
# CC-143.03. MLX 0.30.1 resolves colocated files from libmlx.dylib via
# dladdr. The signed app keeps Metal data in the sibling Resources folder.
# Replace the native build-directory fallback, never rely on the worker cwd.
python3 - <<'PY'
from pathlib import Path

loader = Path("mlx-0.30.1/mlx/backend/metal/device.cpp")
source = loader.read_text(encoding="utf-8")
for original, replacement in (
    ("constexpr const char* default_mtllib_path = METAL_PATH;",
     '// Nexyra: resolve the signed application resource relative to libmlx.\n'
     'constexpr const char* default_mtllib_path = "../Resources/mlx.metallib";'),
    ('load_colocated_library(device, "mlx");',
     'load_colocated_library(device, default_mtllib_path);'),
    ("load_library_from_path(device, default_mtllib_path);",
     'load_colocated_library(device, "mlx");'),
):
    if source.count(original) != 1:
        raise SystemExit("Pinned MLX Metal loader changed. Review the bundle paths before signing.")
    source = source.replace(original, replacement)
loader.write_text(source, encoding="utf-8")
PY
xcrun -sdk macosx metal -v || xcodebuild -downloadComponent MetalToolchain
cmake -S mlx-c-0.4.1 -B native -DCMAKE_BUILD_TYPE=Release -DCMAKE_OSX_ARCHITECTURES=arm64 \
  -DCMAKE_OSX_DEPLOYMENT_TARGET="$MACOSX_DEPLOYMENT_TARGET" -DBUILD_SHARED_LIBS=ON \
  -DCMAKE_SHARED_LINKER_FLAGS="-Wl,-headerpad_max_install_names" -DCMAKE_SKIP_BUILD_RPATH=ON \
  -DFETCHCONTENT_SOURCE_DIR_MLX="$root/mlx-0.30.1" -DMLX_METAL_PATH="$root/native" \
  -DMLX_C_BUILD_EXAMPLES=OFF -DMLX_BUILD_METAL=ON -DMLX_BUILD_CUDA=OFF \
  -DMLX_BUILD_GGUF=OFF -DMLX_BUILD_SAFETENSORS=OFF -DMLX_BUILD_PYTHON_BINDINGS=OFF
cmake --build native --target mlxc --parallel 4
cd - >/dev/null
mkdir -p "$payload/Frameworks"
cp "$root/native/libmlxc.dylib" "$root/native/_deps/mlx-build/libmlx.dylib" "$payload/Frameworks/"
cp "$root/native/mlx.metallib" "$payload/mlx.metallib"
cp "$root/mlx-c-0.4.1/LICENSE" "$payload/notices/MLX-C-LICENSE"
cp "$root/mlx-0.30.1/LICENSE" "$payload/notices/MLX-LICENSE"
cp "$root/native/_deps/fmt-src/LICENSE" "$payload/notices/MLX-fmt-LICENSE"
cp "$root/native/_deps/json-src/LICENSE.MIT" "$payload/notices/MLX-json-LICENSE"
# Preserve the exact payload inventory required by the signing step.
for path in Frameworks/{libmlxc.dylib,libmlx.dylib} mlx.metallib notices/MLX{,-C,-fmt,-json}-LICENSE; do
  file="$payload/$path"
  jq --arg path "$path" --arg sha "$(shasum -a 256 "$file" | cut -d' ' -f1)" \
    --argjson size "$(stat -f %z "$file")" \
    '.files += [{path:$path,sha256:$sha,size:$size}]' "$manifest" > "$root/manifest.json"
  mv "$root/manifest.json" "$manifest"
done
