#!/usr/bin/env bash
# Confere que cada WASM compilado (npm run build) é, byte a byte, o registrado no
# caatinga.artifacts.json e o que a testnet executa no endereço registrado (baixado com
# `stellar contract fetch`).
set -euo pipefail
cd "$(dirname "$0")/.."
NET=testnet
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
fail=0
for c in brl registry beacon vault credit group; do
  local_hash=$(sha256sum "target/wasm32v1-none/release/$c.wasm" | cut -d' ' -f1)
  registered=$(jq -r ".networks.$NET.contracts.$c.wasmHash" caatinga.artifacts.json)
  id=$(jq -r ".networks.$NET.contracts.$c.contractId" caatinga.artifacts.json)
  stellar contract fetch --id "$id" --network "$NET" --out-file "$tmp/$c.wasm" >/dev/null 2>&1
  onchain=$(sha256sum "$tmp/$c.wasm" | cut -d' ' -f1)
  if [[ $local_hash == "$registered" && $onchain == "$local_hash" ]]; then
    echo "✓ $c  $local_hash  igual ao registrado e ao código on-chain ($id)"
  else
    echo "✗ $c  local $local_hash, registrado $registered, on-chain $onchain ($id)"
    fail=1
  fi
done
exit $fail
