#!/usr/bin/env bash
# Confere que cada WASM compilado (npm run build) é, byte a byte, o registrado no
# caatinga.artifacts.json e o que a testnet executa no endereço registrado (baixado com
# `stellar contract fetch`). Usa sha256sum (Linux) ou shasum (macOS), e jq.
set -euo pipefail
cd "$(dirname "$0")/.."
NET=testnet
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
sha256() {
  if command -v sha256sum >/dev/null 2>&1; then
    sha256sum "$1" | cut -d' ' -f1
  else
    shasum -a 256 "$1" | cut -d' ' -f1
  fi
}
fail=0
for c in brl registry beacon vault credit group; do
  local_hash=$(sha256 "target/wasm32v1-none/release/$c.wasm")
  registered=$(jq -r ".networks.$NET.contracts.$c.wasmHash" caatinga.artifacts.json)
  id=$(jq -r ".networks.$NET.contracts.$c.contractId" caatinga.artifacts.json)
  stellar contract fetch --id "$id" --network "$NET" --out-file "$tmp/$c.wasm" >/dev/null 2>&1
  onchain=$(sha256 "$tmp/$c.wasm")
  if [[ $local_hash == "$registered" && $onchain == "$local_hash" ]]; then
    echo "✓ $c  $local_hash  igual ao registrado e ao código on-chain ($id)"
  else
    echo "✗ $c  local $local_hash, registrado $registered, on-chain $onchain ($id)"
    fail=1
  fi
done
exit $fail
