#!/usr/bin/env bash
# Membros do grupo aprovam um código (hash do WASM) para uma finalidade: `grupo` (a próxima
# atualização do group) ou `sorteador` (a próxima troca do beacon). Cada voto vale só para a
# finalidade dele e some quando é usado. Cada membro assina o próprio voto.
#
#   bash scripts/approve-code.sh grupo <hash-do-wasm> ana bruno carla
#   bash scripts/approve-code.sh sorteador <hash-do-wasm> ana bruno carla
#
# O hash de um WASM compilado: sha256sum (Linux) ou shasum -a 256 (macOS) do arquivo.
set -euo pipefail
cd "$(dirname "$0")/.."
# shellcheck source=scripts/env.sh
source scripts/env.sh
usage="uso: bash scripts/approve-code.sh <grupo|sorteador> <hash-do-wasm> <membro>..."
name=${1:?$usage}
case $name in
  grupo) purpose=1 ;;
  sorteador) purpose=2 ;;
  *) echo "$usage"; exit 2 ;;
esac
hash=${2:?$usage}
shift 2
[[ $hash =~ ^[0-9a-f]{64}$ ]] || { echo "hash inválido: $hash"; exit 2; }
# O hash e a finalidade levam uma barra invertida na frente: sem ela, o Caatinga 3.14.1 os
# trata como apelidos de identidade (issue #356). Os membros são apelidos de verdade e são
# resolvidos.
for m in "$@"; do
  out=$(npx ctg invoke group.approve_code --network testnet --source "$m" -- --member "$m" --purpose "\\$purpose" --hash "\\$hash" 2>&1) || {
    echo "✗ voto de $m:"
    grep -E "Error|Hint" <<<"$out" | sed 's/^/  /'
    exit 1
  }
  echo "✓ $m aprovou ${hash:0:12}… para a finalidade $name ($purpose)"
done
read_group() {
  npx ctg read "group.$1" --network testnet --source admin -- --purpose "\\$purpose" --hash "\\$hash" 2>&1 | tail -1 | sed 's/^ℹ //'
}
echo "votos para $name: $(read_group votes), aprovado: $(read_group is_approved)"
