#!/usr/bin/env bash
# Estende o prazo de vida (TTL) da instância e do código (WASM) de cada contrato registrado no
# caatinga.artifacts.json, para o grafo da demonstração não ser arquivado antes da avaliação.
# Os contratos já estendem as próprias entradas a cada uso (120 dias), exceto o brl, que segue
# o exemplo oficial (7 dias); o código WASM nasce com o mínimo da rede.
#
#   bash scripts/extend-ttl.sh [ledgers]   # padrão: 1.000.000 de ledgers, cerca de 58 dias
set -euo pipefail
cd "$(dirname "$0")/.."
# shellcheck source=scripts/env.sh
source scripts/env.sh
LEDGERS=${1:-1000000}
NET=(--network testnet --source-account admin)
for c in brl registry beacon vault credit group; do
  id=$(jq -r ".networks.testnet.contracts.$c.contractId" caatinga.artifacts.json)
  hash=$(jq -r ".networks.testnet.contracts.$c.wasmHash" caatinga.artifacts.json)
  inst=$(stellar contract extend --id "$id" --ledgers-to-extend "$LEDGERS" --ttl-ledger-only "${NET[@]}" 2>/dev/null)
  code=$(stellar contract extend --wasm-hash "$hash" --ledgers-to-extend "$LEDGERS" --ttl-ledger-only "${NET[@]}" 2>/dev/null)
  echo "$c: instância até o ledger $inst, código ${hash:0:12}… até o ledger $code"
done
latest=$(curl -fsS -X POST -H 'Content-Type: application/json' -d '{"jsonrpc":"2.0","id":1,"method":"getLatestLedger"}' https://soroban-testnet.stellar.org | jq -r .result.sequence)
echo "ledger atual: $latest (cada ledger leva cerca de 5 s)"
