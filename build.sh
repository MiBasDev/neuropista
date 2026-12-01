#!/usr/bin/env sh
# Compila el motor Rust a wasm32 y lo embebe en base64 en js/motor-wasm.js.
#
# Embebido y no como .wasm suelto para que index.html siga funcionando con doble
# clic (file://), donde fetch() de un .wasm está prohibido por el navegador.
#
# Requisitos: rustup target add wasm32-unknown-unknown
set -eu
cd "$(dirname "$0")/sim"
cargo build --release --target wasm32-unknown-unknown --lib
WASM=target/wasm32-unknown-unknown/release/neuropista_sim.wasm
SALIDA=../js/motor-wasm.js
{
  printf '// Generado por build.sh a partir de sim/ — no editar a mano.\n'
  printf '// Motor Rust compilado a wasm32 y embebido en base64.\n'
  printf 'const NEUROPISTA_WASM = "'
  base64 < "$WASM" | tr -d '\n\r'
  printf '";\n'
} > "$SALIDA"
echo "OK: $SALIDA ($(wc -c < "$WASM" | tr -d ' ') bytes de wasm)"
