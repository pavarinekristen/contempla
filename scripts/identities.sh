#!/usr/bin/env bash
# Cria (ou reabastece pelo friendbot) as identidades da demonstração na testnet.
# admin implanta e administra; ana, bruno, carla e davi são os membros do grupo;
# loja é a loja credenciada; golpe faz os papéis de impostor e de loja não credenciada.
set -euo pipefail
cd "$(dirname "$0")/.."
# shellcheck source=scripts/env.sh
source scripts/env.sh
for name in admin ana bruno carla davi loja golpe; do
  if stellar keys address "$name" >/dev/null 2>&1; then
    stellar keys fund "$name" --network testnet >/dev/null 2>&1 || true
  else
    stellar keys generate "$name" --network testnet --fund
  fi
  echo "$name $(stellar keys address "$name")"
done
