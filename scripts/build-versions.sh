#!/usr/bin/env bash
# Compila as duas versões do group e do beacon em target/versions/v1 e target/versions/v2,
# para os testes de atualização. O `ctg build` compila só a versão que o caatinga.config.ts
# pede (buildFeatures). A v2 sai primeiro e a v1 por último, para o target/.../release, que
# os testes dos outros contratos importam, terminar com a v1.
set -euo pipefail
cd "$(dirname "$0")/.."
for c in group beacon; do
  (cd "contracts/$c" && stellar contract build --features v2 --out-dir ../../target/versions/v2 >/dev/null)
  (cd "contracts/$c" && stellar contract build --out-dir ../../target/versions/v1 >/dev/null)
done
ls -1 target/versions/v1 target/versions/v2
