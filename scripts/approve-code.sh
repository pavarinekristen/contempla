#!/usr/bin/env bash
# Membros do grupo aprovam um código (hash do WASM) para a próxima atualização do group ou
# troca do beacon. Cada membro assina o próprio voto.
#
#   bash scripts/approve-code.sh <hash-do-wasm> ana bruno carla
#   bash scripts/approve-code.sh "$(sha256sum target/wasm32v1-none/release/group.wasm | cut -d' ' -f1)" ana bruno carla
set -euo pipefail
cd "$(dirname "$0")/.."
# shellcheck source=scripts/env.sh
source scripts/env.sh
hash=${1:?uso: bash scripts/approve-code.sh <hash-do-wasm> <membro>...}
shift
[[ $hash =~ ^[0-9a-f]{64}$ ]] || { echo "hash inválido: $hash"; exit 2; }
# O hash leva uma barra invertida na frente: sem ela, o Caatinga 3.14.1 o trata como apelido
# de identidade (issue #356). Os membros são apelidos de verdade e são resolvidos.
for m in "$@"; do
  out=$(npx ctg invoke group.approve_code --network testnet --source "$m" -- --member "$m" --hash "\\$hash" 2>&1) || {
    echo "✗ voto de $m:"
    grep -E "Error|Hint" <<<"$out" | sed 's/^/  /'
    exit 1
  }
  echo "✓ $m aprovou ${hash:0:12}…"
done
echo "votos: $(npx ctg read group.votes --network testnet --source admin -- --hash "\\$hash" 2>&1 | tail -1 | sed 's/^ℹ //'), aprovado: $(npx ctg read group.is_approved --network testnet --source admin -- --hash "\\$hash" 2>&1 | tail -1 | sed 's/^ℹ //')"
