#!/usr/bin/env bash
# Demonstração do Contempla na testnet, só com o Caatinga (ctg invoke e ctg read): um grupo
# de 4 cotas e 2 assembleias, com convites, parcelas, lance, sorteio pelo drand conferido no
# contrato, compra na loja credenciada, recusa na loja não credenciada, todos contemplados e,
# no fim, o acerto da sobra (art. 32), que cada membro resgata.
# Leva uns 15 minutos: cada assembleia tem prazo de 3 minutos (period_secs no
# caatinga.config.ts), o sorteio espera a rodada do drand fixada no fechamento, e o acerto
# espera a carência de mais um período depois da última assembleia.
#
# Precisa de um grafo recém-implantado (ctg deploy) e das identidades de scripts/identities.sh.
# Roda no bash 3.2 do macOS e no bash do Linux; usa curl, jq e node.
#
#   bash scripts/demo.sh 2>&1 | tee docs/evidencias/demo/demo.log
set -euo pipefail
cd "$(dirname "$0")/.."
# shellcheck source=scripts/env.sh
source scripts/env.sh

NET=(--network testnet)
MEMBROS=(ana bruno carla davi)
WON=("" "" "" "") # assembleia e forma em que cada membro foi contemplado, na ordem de MEMBROS
TBRL=10000000 # 1 tBRL, com 7 casas
GENESIS=1692803367
HORIZON=https://horizon-testnet.stellar.org

# Números grandes levam uma barra invertida na frente: sem ela, o Caatinga 3.14.1 os trata
# como apelidos de identidade (issue #356).
num() { printf '\\%s' "$1"; }

# Valor em tBRL (inteiro) de um número com 7 casas.
tbrl() { echo $(($1 / TBRL)); }

# Última transação de uma identidade, pelo Horizon.
last_tx() {
  curl -fsS "$HORIZON/accounts/$(stellar keys address "$1")/transactions?order=desc&limit=1" | jq -r '._embedded.records[0].hash // empty'
}

# Opções do ctg (antes do `--`) que podem vir como primeiro argumento.
split_opts() {
  OPTS=()
  if [[ ${1:-} == --no-resolve-aliases ]]; then OPTS=(--no-resolve-aliases); fi
}

# Envia uma transação; imprime o link dela no explorador, ou o erro e para. O `ctg invoke`
# só às vezes repete o link que o Stellar CLI imprime (ver FRICTION_LOG.md); quando falta,
# o hash vem do Horizon: a transação mais nova de quem assinou, que muda com esta.
tx() {
  local who=$1 target=$2
  shift 2
  split_opts "$@"
  ((${#OPTS[@]})) && shift
  local before out link=""
  before=$(last_tx "$who" || true)
  if ! out=$(npx ctg invoke "$target" "${NET[@]}" --source "$who" ${OPTS[@]+"${OPTS[@]}"} -- "$@" 2>&1); then
    echo "  ✗ $target falhou:"
    grep -E "Error|error|Hint|Code" <<<"$out" | sed 's/^/    /'
    exit 1
  fi
  link=$(grep -o 'https://stellar.expert[^ ]*' <<<"$out" | tail -1 || true)
  local i h
  for ((i = 0; i < 10 && ${#link} == 0; i++)); do
    h=$(last_tx "$who" || true)
    if [[ -n $h && $h != "$before" ]]; then link="https://stellar.expert/explorer/testnet/tx/$h"; else sleep 2; fi
  done
  echo "  ✓ $who: $target  ${link:-(hash não encontrado no Horizon)}"
}

# Tenta uma transação que tem de ser recusada; mostra o motivo.
refused() {
  local who=$1 target=$2
  shift 2
  split_opts "$@"
  ((${#OPTS[@]})) && shift
  local out
  if out=$(npx ctg invoke "$target" "${NET[@]}" --source "$who" ${OPTS[@]+"${OPTS[@]}"} -- "$@" 2>&1); then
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

# Quem tem lance que não venceu no cofre o retira: a assembleia não devolve lance por lance.
withdraw_losing_bids() {
  local m bid
  for m in "${MEMBROS[@]}"; do
    bid=$(rd vault.bid_of --member "$m" | jq -r .)
    if [[ $bid != 0 ]]; then
      tx "$m" group.withdraw_bid --member "$m"
      echo "    $m retirou o lance de $(tbrl "$bid") tBRL"
    fi
  done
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
  round=$(rd group.state | jq -r '.phase.Drawing[0]')
  echo "    (qualquer um fecha; aqui, a loja) rodada do drand fixada: $round, que ainda não saiu"
  wait_until $((GENESIS + (round - 1) * 3 + 4)) "a rodada $round do drand sair"
  local drand point
  drand=$(node scripts/drand-round.mjs "$round")
  point=$(jq -r .point <<<"$drand")
  [[ $point =~ ^[0-9a-f]{192}$ ]] || { echo "  ✗ ponto do drand inválido: $drand"; exit 1; }
  echo "  drand publicou a rodada $round com randomness $(jq -r .randomness <<<"$drand")"
  tx loja group.assemble --no-resolve-aliases --point "$point"
  local i m info prepaid how
  for i in "${!MEMBROS[@]}"; do
    m=${MEMBROS[$i]}
    info=$(rd group.member --member "$m")
    if [[ $(jq -r .contemplated <<<"$info") == true ]]; then
      if [[ -z ${WON[$i]} ]]; then
        how="sorteio"
        prepaid=$(jq -r .prepaid <<<"$info")
        [[ $prepaid != 0 ]] && how="lance, antecipou $(tbrl "$prepaid") tBRL"
        WON[i]="na assembleia $n ($how)"
      fi
      echo "    $m: contemplado ${WON[$i]} | carta $(rd credit.letter --holder "$m")"
    else
      echo "    $m: ainda não"
    fi
  done
  echo "  cofre: $(rd vault.buckets)"
}

echo "Contempla na testnet: $(date -u +%Y-%m-%dT%H:%M:%SZ), bash $BASH_VERSION"
npx ctg status "${NET[@]}" 2>&1 | grep -E "^ℹ (brl|registry|beacon|vault|credit|group) " | sed 's/^ℹ /  /'
echo "  loja credenciada (identidade loja): $(stellar keys address loja)"

echo
echo "== O admin convida os quatro; eles recebem tBRL de teste (só o admin emite) e entram"
for m in "${MEMBROS[@]}"; do
  tx admin group.invite --member "$m"
done
for m in "${MEMBROS[@]}"; do
  tx admin brl.mint --to "$m" --amount "$(num $((2000 * TBRL)))"
done
for m in "${MEMBROS[@]}"; do
  tx "$m" group.join --member "$m"
done
refused golpe group.join --member golpe
echo "    (#21: só entra quem foi convidado)"
tx admin group.start

echo
echo "== Parcelas da assembleia 1 (uma assinatura do membro cobre group, vault e brl)"
# Pagar pelo outro sem a assinatura dele é recusado pelo contrato (testes de autorização do
# group). Aqui não dá para encenar: o Stellar CLI assina a autorização de qualquer
# identidade cuja chave esteja nesta máquina (ver FRICTION_LOG.md).
for m in "${MEMBROS[@]}"; do
  tx "$m" group.pay --member "$m"
done
echo "== Lances (antecipação de parcelas): Bruno 300 tBRL, Carla 200 tBRL"
tx bruno group.bid --member bruno --amount "$(num $((300 * TBRL)))"
tx carla group.bid --member carla --amount "$(num $((200 * TBRL)))"
echo "  cofre: $(rd vault.buckets)"

assembly 1

echo
echo "== Lance que não venceu fica no cofre até quem o deu retirar"
withdraw_losing_bids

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
withdraw_losing_bids

echo
echo "== Fim do grupo: $(rd group.state)"
# Quem ainda não usou a carta compra na loja, menos o último deles, que vai pedir o saldo em
# dinheiro depois da carência (art. 31).
CASH=""
for m in "${MEMBROS[@]}"; do
  [[ $(rd credit.letter --holder "$m" | jq -r .spent) == 0 ]] && CASH=$m
done
for m in "${MEMBROS[@]}"; do
  [[ $m == "$CASH" ]] && continue
  if [[ $(rd credit.letter --holder "$m" | jq -r .spent) == 0 ]]; then
    tx "$m" credit.redeem --holder "$m" --store loja --amount "$(num $((1000 * TBRL)))"
  fi
done
echo "  loja recebeu: $(rd brl.balance --id loja)"
echo "  cofre: $(rd vault.buckets)"

echo
echo "== Carência: depois da última assembleia, um período para parcelas atrasadas"
refused loja group.settle
echo "    (#14: o acerto só abre depois da carência)"
if [[ -n $CASH ]]; then
  refused "$CASH" group.cash_out_letter --member "$CASH"
  echo "    (#14: a carta só vira dinheiro depois da carência)"
fi
wait_until $(($(rd group.state | jq -r .deadline) + 6)) "fim da carência"

if [[ -n $CASH ]]; then
  echo
  echo "== Carta não usada vira dinheiro (art. 31): $CASH pagou tudo e pede o saldo da carta"
  before=$(rd brl.balance --id "$CASH" | jq -r .)
  tx "$CASH" group.cash_out_letter --member "$CASH"
  echo "    $CASH recebeu $(tbrl $(($(rd brl.balance --id "$CASH" | jq -r .) - before))) tBRL em dinheiro"
fi

echo
echo "== Acerto final (art. 32): fundo de reserva e sobra do fundo comum, em partes iguais entre"
echo "   quem pagou tudo. Qualquer um fecha o acerto e pede o resgate; o dinheiro vai ao membro."
echo "  a dividir: $(tbrl "$(rd vault.settleable | jq -r .)") tBRL"
tx loja group.settle
echo "  divisão: $(rd group.settlement)"
echo "  parte de cada um: $(tbrl "$(rd group.claimable --member ana | jq -r .)") tBRL"
for m in "${MEMBROS[@]}"; do
  tx loja group.claim_share --member "$m"
done
refused loja group.claim_share --member ana
echo "    (#26: cada parte é paga uma vez só)"
echo "  cofre: $(rd vault.buckets)"
echo
npx ctg status "${NET[@]}" --strict 2>&1 | grep -E "^ℹ (brl|registry|beacon|vault|credit|group) |^✔" | sed 's/^ℹ /  /'
