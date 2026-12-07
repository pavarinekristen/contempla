# Métricas de uso do Caatinga

## Versões

| Ferramenta | Versão |
|---|---|
| `@caatinga/cli` e `@caatinga/core` | 3.14.1 (fixadas no `package.json`) |
| Stellar CLI | 28.0.0 (a última testada pelo Caatinga 3.14.1) |
| Rust | 1.100.1, alvo `wasm32v1-none` |
| soroban-sdk e soroban-token-sdk | 27.0.6 |
| Node | 22 |
| Rede | testnet da Stellar (protocolo 30) |
| Máquina | Ubuntu 24.04 (VM no GCP), 8 vCPU |

## Tempo até o primeiro deploy

Ponto de partida: `ctg init contempla --minimal` (o scaffold mínimo, sem frontend), às 17:15 UTC de 7/12/2026.

| Horário (UTC) | Passo | Duração |
|---|---|---|
| 17:15 | `ctg init contempla --minimal` | segundos |
| 17:17 | `npm install` e o primeiro `ctg doctor` ([`doctor-first.txt`](doctor-first.txt)) | 4 s de instalação |
| 17:20 | identidades da demonstração criadas e financiadas pelo friendbot (`scripts/identities.sh`) | cerca de 1 min |
| 17:21 | `ctg build` dos seis contratos (workspace Cargo) | 40 s |
| 17:22 | **`ctg deploy --no-wire` do grafo de seis contratos** | 63 s |

**Do `ctg init` ao primeiro deploy do grafo: cerca de 7 minutos**, com as ferramentas já instaladas na máquina (Rust, Stellar CLI e Node vinham de um projeto anterior).

## Comandos do Caatinga usados

| Comando | Para quê | Evidência |
|---|---|---|
| `ctg init --minimal` | ponto de partida do repositório | commit `2e179bb` |
| `ctg doctor` | primeira e última execução | [`doctor-first.txt`](doctor-first.txt), `doctor-last.txt` |
| `ctg build` | os seis contratos, cada um com o `stellar contract build` da sua pasta; `buildFeatures` para a versão 2 do group e do beacon | |
| `ctg deploy --no-wire` | o grafo sem as ligações, para ver o wire separado | [`evidencias/base/deploy-no-wire.log`](evidencias/base/deploy-no-wire.log) |
| `ctg wire` | as ligações que fecham ciclos (cofre, carta, sorteador, loja), rodado duas vezes seguidas para mostrar que é idempotente | [`evidencias/base/wire-1.log`](evidencias/base/wire-1.log), [`wire-2.log`](evidencias/base/wire-2.log) |
| `ctg deploy --force` | o grafo com o código de verdade, com wire e bindings | [`evidencias/grafo/deploy.log`](evidencias/grafo/deploy.log) |
| `ctg deploy beacon --upgrade` | sorteador novo, com o anterior no histórico do `caatinga.artifacts.json` | [`evidencias/sorteador/`](evidencias/sorteador/) |
| `ctg smoke` | cada ligação conferida com leituras que recebem o endereço esperado | [`evidencias/grafo/smoke.log`](evidencias/grafo/smoke.log) |
| `ctg status --strict` | contratos implantados e bindings em dia | [`evidencias/grafo/status.log`](evidencias/grafo/status.log) |
| `ctg invoke` e `ctg read` | toda a demonstração (`scripts/demo.sh`) | [`evidencias/demo/demo.log`](evidencias/demo/demo.log) |
| `ctg read --no-resolve-aliases` | conferir uma rodada do drand no sorteador implantado | [`evidencias/sorteador/verify-testnet.log`](evidencias/sorteador/verify-testnet.log) |
| `ctg upgrade group --expected-hash --generate` | atualização no lugar, recusada pelo contrato sem os votos e aceita depois | [`evidencias/versoes/1-upgrade-sem-votos.log`](evidencias/versoes/1-upgrade-sem-votos.log), [`3-upgrade-aprovado.log`](evidencias/versoes/3-upgrade-aprovado.log) |
| `ctg rollback beacon --to` | volta do sorteador, com o endereço lido do histórico por `jq` | [`evidencias/versoes/10-rollback-beacon.log`](evidencias/versoes/10-rollback-beacon.log) |
| `ctg generate beacon` | bindings de novo em dia depois do rollback | [`evidencias/versoes/14-wire-e-smoke-verdes.log`](evidencias/versoes/14-wire-e-smoke-verdes.log) |
| `ctg inspect beacon` | contrato do registro respondendo na rede, com o hash local conferido | [`evidencias/versoes/14-wire-e-smoke-verdes.log`](evidencias/versoes/14-wire-e-smoke-verdes.log) |
| `ctg regression --skip-deploy` | build, smoke e status depois do ciclo de versões, sem reimplantar | [`evidencias/versoes/15-regression.log`](evidencias/versoes/15-regression.log) |
| `ctg ci run`, `ctg regression` e `ctg status --strict` | no GitHub Actions, contra o grafo implantado, com identidade descartável | [`.github/workflows/ci.yml`](../.github/workflows/ci.yml) |

## Comandos não usados, e por quê

| Comando | Por quê |
|---|---|
| `ctg zk` | o projeto não usa provas de conhecimento zero |
| `ctg sync-env` | não há frontend |
| `ctg migrate` | o projeto nasceu na versão 2 do registro de artefatos |
| `ctg estimate` | os custos que importavam (o sorteador, 27,5 milhões de instruções) foram medidos nos testes |
| `ctg identity export` | o CI cria a própria identidade descartável pelo friendbot; não há chave para levar |
| `ctg dev` | indisponível nesta versão ("Reserved, not available in pre-v1") |

## Implantação do zero

`scripts/clean-deploy.sh` repete o procedimento do README num clone novo, com identidades novas e o registro de artefatos vazio: [`evidencias/clean-deploy/clean-deploy.log`](evidencias/clean-deploy/clean-deploy.log).
