#!/usr/bin/env bash
# Implantação do zero, como no README: num clone novo, com identidades novas e o registro de
# artefatos vazio, compila, testa, implanta o grafo, liga, confere e roda a demonstração
# inteira. Cria um grafo novo de seis contratos na testnet; o grafo registrado no
# repositório não muda.
#
#   bash scripts/clean-deploy.sh [origem-do-clone]   # padrão: este repositório
#
# Precisa de Node 22, Rust 1.100.1 com wasm32v1-none, Stellar CLI 28.0.0, git, curl e jq.
set -euo pipefail
SRC=${1:-$(cd "$(dirname "$0")/.." && pwd)}
WORK=$(mktemp -d)
trap 'rm -rf "$WORK"' EXIT
export CONTEMPLA_CONFIG_HOME="$WORK/identidades"
step() { printf '\n== %s (%s)\n' "$1" "$(date -u +%H:%M:%SZ)"; }

step "clone novo de $SRC"
git clone -q "$SRC" "$WORK/contempla"
cd "$WORK/contempla"
git log --format="commit %h: %s" -1
# Identidades num diretório novo, só deste clone (CONTEMPLA_CONFIG_HOME, acima).
# shellcheck source=scripts/env.sh
source scripts/env.sh

step "registro de artefatos vazio e sem bindings: este clone implanta um grafo próprio"
printf '{\n  "project": "contempla",\n  "networks": { "testnet": { "contracts": {}, "dependencyGraph": {} } },\n  "version": 2\n}\n' > caatinga.artifacts.json
rm -rf bindings

step "npm ci"
npm ci --no-fund --no-audit 2>&1 | tail -1

step "identidades novas, financiadas pelo friendbot"
bash scripts/identities.sh | sed -E 's/ G[A-Z0-9]{55}$/ (endereço novo)/'

step "build (os seis contratos e as duas versões do group e do beacon) e testes"
npm run -s build > /dev/null 2>&1
cargo test -q 2>&1 | grep "test result" | awk '{s += $4; f += $6} END {print "testes:", s, "falhas:", f}'
cargo test -q --manifest-path contracts/beacon/Cargo.toml --features v2 2>&1 | grep "test result" | awk '{print "testes do sorteador v2:", $4, "falhas:", $6}'

step "ctg deploy do grafo inteiro (com o wire e os bindings)"
npx ctg deploy --network testnet --source admin 2>&1 | grep -E "deployed|Contract ID|Wire complete|Bindings generated|Error|Hint"

step "ctg wire de novo: nada muda, nada falha"
npx ctg wire --network testnet --source admin 2>&1 | grep -E "Wire complete|Error|Hint"

step "ctg smoke"
npx ctg smoke --network testnet --source admin 2>&1 | grep -E "✔|✖"

step "ctg status --strict"
npx ctg status --network testnet --strict 2>&1 | grep -E "^ℹ (brl|registry|beacon|vault|credit|group) |^✔|Error"

step "WASM implantado igual ao compilado neste clone"
bash scripts/check-wasm.sh

step "demonstração inteira no grafo deste clone (uns 12 minutos)"
bash scripts/demo.sh

step "fim"
