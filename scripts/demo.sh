#!/usr/bin/env bash
# Demonstração do Contempla na testnet, só com o Caatinga (ctg invoke e ctg read): um grupo
# de 4 cotas e 2 assembleias, com parcelas, lance, sorteio pelo drand conferido no contrato,
# compra na loja credenciada, recusa na loja não credenciada e, no fim, todos contemplados.
# Leva uns 10 minutos: cada assembleia tem prazo de 3 minutos (period_secs no
# caatinga.config.ts) e o sorteio espera a rodada do drand fixada no fechamento.
#
# Precisa de um grafo recém-implantado (ctg deploy) e das identidades de scripts/identities.sh.
#
#   bash scripts/demo.sh 2>&1 | tee docs/evidencias/demo/demo.log
set -euo pipefail
cd "$(dirname "$0")/.."
# shellcheck source=scripts/env.sh
source scripts/env.sh

NET=(--network testnet)
MEMBROS=(ana bruno carla davi)
TBRL=10000000 # 1 tBRL, com 7 casas
GENESIS=1692803367

# Números grandes levam uma barra invertida na frente: sem ela, o Caatinga 3.14.1 os trata
# como apelidos de identidade (issue #356).
num() { printf '\\%s' "$1"; }

# Envia uma transação; imprime o link dela no explorador, ou o erro e para.
tx() {
  local who=$1 target=$2
  shift 2
  local out
  if ! out=$(npx ctg invoke "$target" "${NET[@]}" --source "$who" -- "$@" 2>&1); then
    echo "  ✗ $target falhou:"
    grep -E "Error|error|Hint|Code" <<<"$out" | sed 's/^/    /'
    exit 1
  fi
  echo "  ✓ $who: $target  $(grep -o 'https://stellar.expert[^ ]*' <<<"$out" | tail -1)"
}

# Tenta uma transação que tem de ser recusada; mostra o motivo.
refused() {
  local who=$1 target=$2
  shift 2
  local out
  if out=$(npx ctg invoke "$target" "${NET[@]}" --source "$who" -- "$@" 2>&1); then
    echo "  ✗ $target deveria ter sido recusado"
    exit 1
  fi
  local why
  why=$(grep -oE 'Error\(Contract, #[0-9]+\)|Error\(Auth, [A-Za-z]+\)' <<<"$out" | head -1)
  [[ -z $why ]] && why=$(grep -m1 -E 'error|Error' <<<"$out" | sed 's/^[[:space:]]*//' | cut -c1-140)
  echo "  ✓ recusado, $who: $target: $why"
}

# Lê um valor (simulação, nada é enviado) e imprime o JSON da resposta.
rd() {
  local target=$1
  shift
  npx ctg read "$target" "${NET[@]}" --source admin -- "$@" 2>&1 | grep -E '^ℹ ([[{"0-9-]|true|false|null)' | tail -1 | sed 's/^ℹ //'
}

wait_until() {
  local when=$1 what=$2
  local now
  now=$(date -u +%s)
  if ((now < when)); then
    echo "  … esperando $((when - now)) s ($what)"
    sleep $((when - now))
  fi
}

assembly() {
  local n=$1
  echo
  echo "== Assembleia $n"
  local deadline
  deadline=$(rd group.state | jq -r .deadline)
  wait_until $((deadline + 6)) "prazo da assembleia"
  tx loja group.close_assembly
  local round
  round=$(rd group.state | jq -r '.phase[1]')
  echo "    (qualquer um fecha; aqui, a loja) rodada do drand fixada: $round, que ainda não saiu"
  wait_until $((GENESIS + (round - 1) * 3 + 4)) "a rodada $round do drand sair"
  local drand point
  drand=$(node scripts/drand-round.mjs "$round")
  point=$(jq -r .point <<<"$drand")
  echo "  drand publicou a rodada $round com randomness $(jq -r .randomness <<<"$drand")"
  tx loja group.assemble --no-resolve-aliases --point "$point"
  for m in "${MEMBROS[@]}"; do
    local info
    info=$(rd group.member --member "$m")
    if [[ $(jq -r .contemplated <<<"$info") == true ]]; then
      local how="sorteio"
      [[ $(jq -r .prepaid <<<"$info") != 0 ]] && how="lance (antecipou $(($(jq -r .prepaid <<<"$info") / TBRL)) tBRL)"
      echo "    $m: contemplado ($how) | carta $(rd credit.letter --holder "$m")"
    else
      echo "    $m: ainda não"
    fi
  done
  echo "  cofre: $(rd vault.buckets)"
}

echo "Contempla na testnet: $(date -u +%Y-%m-%dT%H:%M:%SZ)"
npx ctg status "${NET[@]}" 2>&1 | grep -E "^ℹ (brl|registry|beacon|vault|credit|group) " | sed 's/^ℹ /  /'

echo
echo "== Membros recebem tBRL de teste (só o admin emite) e entram no grupo"
for m in "${MEMBROS[@]}"; do
  tx admin brl.mint --to "$m" --amount "$(num $((2000 * TBRL)))"
done
for m in "${MEMBROS[@]}"; do
  tx "$m" group.join --member "$m"
done
refused golpe group.join --member golpe
tx admin group.start

echo
echo "== Parcelas da assembleia 1 (uma assinatura do membro cobre group, vault e brl)"
for m in "${MEMBROS[@]}"; do
  tx "$m" group.pay --member "$m"
done
refused golpe group.pay --member ana
echo "== Lances (antecipação de parcelas): Bruno 300 tBRL, Carla 200 tBRL"
tx bruno group.bid --member bruno --amount "$(num $((300 * TBRL)))"
tx carla group.bid --member carla --amount "$(num $((200 * TBRL)))"
echo "  cofre: $(rd vault.buckets)"

assembly 1

echo
echo "== Compra com a carta: na loja credenciada paga; fora do cadastro, recusada"
for m in "${MEMBROS[@]}"; do
  if [[ $(rd group.member --member "$m" | jq -r .contemplated) == true ]]; then
    refused "$m" credit.redeem --holder "$m" --store golpe --amount "$(num $((1000 * TBRL)))"
    tx "$m" credit.redeem --holder "$m" --store loja --amount "$(num $((1000 * TBRL)))"
    break
  fi
done
echo "  loja recebeu: $(rd brl.balance --id loja)"

echo
echo "== Parcelas da assembleia 2 (quem venceu por lance já antecipou a parte do fundo comum)"
for m in "${MEMBROS[@]}"; do
  tx "$m" group.pay --member "$m"
done

assembly 2

echo
echo "== Fim do grupo: $(rd group.state)"
for m in "${MEMBROS[@]}"; do
  letter=$(rd credit.letter --holder "$m")
  if [[ $(jq -r .spent <<<"$letter") == 0 ]]; then
    tx "$m" credit.redeem --holder "$m" --store loja --amount "$(num $((1000 * TBRL)))"
  fi
done
echo "  loja recebeu: $(rd brl.balance --id loja)"
echo "  cofre: $(rd vault.buckets)"
echo
npx ctg status "${NET[@]}" --strict 2>&1 | grep -E "^ℹ (brl|registry|beacon|vault|credit|group) |^✔" | sed 's/^ℹ /  /'
