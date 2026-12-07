# Contempla

**O consórcio brasileiro na Stellar.** Um grupo paga parcelas num cofre; a cada assembleia, alguém é contemplado por um sorteio público que o próprio contrato confere (drand) ou pelo maior lance, e recebe uma carta de crédito que só vale em loja credenciada. As regras do grupo só mudam se a maioria dos membros aprovar o código novo. São seis contratos Soroban que se chamam, implantados, ligados e versionados com o [Caatinga](https://github.com/Dione-b/caatinga).

Projeto da trilha **Multi-Contract & Composable DeFi** do Latam Caatinga Bounties.

> **English summary.** Contempla brings the Brazilian *consórcio* (a regulated group-savings scheme: members pay monthly installments into a common fund, and each assembly awards credit letters by lottery and by bid) to Stellar as six composable Soroban contracts:
>
> - `brl` (SEP-41 test token), `registry` (accredited stores), `beacon` (verifies drand quicknet rounds on-chain with the BLS12-381 host functions), `vault` (holds the money in buckets: common fund, reserved, reserve fund, fee, bids), `credit` (non-transferable credit letter, redeemable only at accredited stores) and `group` (members, installments, assemblies, defaults and member-approved code).
> - **Real cross-contract calls with cross-contract authorization:** one member signature on `group.pay` covers `vault.deposit` and the `brl.transfer` two contracts below; the `group` uses `authorize_as_current_contract` so that the `credit` can reserve value in the `vault`, which requires both signatures.
> - **Caatinga does the wiring and the versions:** `dependsOn` and `deployArgs` resolve the deployment order and constructor addresses; `postDeploy` hooks run by `ctg wire` close the cycles (the vault learns the group and credit addresses after they exist) and are idempotent; `ctg smoke` checks every edge with boolean getters; `ctg upgrade`, `ctg deploy --upgrade`, `ctg rollback`, `ctg regression` and `ctg ci run` are used on testnet, and the contracts only accept new code (group upgrade, beacon swap) whose WASM hash a majority of members approved on-chain.
> - Composability risks (dependency upgrades, reentrancy, worst case) are in [`docs/COMPOSABILITY_RISKS.md`](docs/COMPOSABILITY_RISKS.md). How each rule maps to the Brazilian consórcio law: [`docs/LEI.md`](docs/LEI.md).

## Como funciona

```mermaid
flowchart LR
    M([membro]) -- "pay, bid, join<br/>(uma assinatura)" --> G[group]
    G -- "deposit, escrow_bid,<br/>refund_bid, commit_bid<br/>(group é o invocador)" --> V[vault]
    V -- "transfer<br/>(assinatura do membro,<br/>dada no group.pay)" --> B[brl]
    G -- "round_at, verify<br/>(leitura)" --> D[beacon<br/>drand quicknet]
    G -- "issue, freeze" --> C[credit]
    C -- "reserve<br/>(credit + group,<br/>authorize_as_current_contract)" --> V
    C -- "pay_seller<br/>(só credit, até o reservado)" --> V
    C -- "is_accredited<br/>(leitura)" --> R[registry]
    T([titular da carta]) -- "redeem<br/>(assinatura do titular)" --> C
    V -- "transfer" --> L([loja credenciada])
```

1. **Adesão.** Quatro pessoas entram no grupo (4 cotas). O admin começa a primeira assembleia quando o grupo está cheio.
2. **Parcela.** Cada membro paga 560 tBRL: 500 para o fundo comum, 50 de taxa de administração e 10 de fundo de reserva. Uma assinatura dele no `group.pay` cobre a transferência do tBRL para o cofre, dois contratos abaixo.
3. **Lance.** Quem está em dia pode oferecer um lance (antecipar parcelas). O dinheiro fica no cofre até a assembleia.
4. **Assembleia.** Depois do prazo, qualquer pessoa fecha a assembleia: o grupo fixa uma rodada futura do drand, que ninguém conhece ainda, e grava qual sorteador vale. Quando a rodada sai, qualquer pessoa entrega a assinatura dela; o sorteador confere a assinatura BLS dentro do contrato e o grupo sorteia. A 1ª vaga vai por sorteio, a 2ª pelo maior lance, e cada uma só se o fundo comum cobrir a carta (Lei 11.795/2008, art. 23). Lances perdedores voltam.
5. **Carta de crédito.** O contemplado recebe uma carta de 1.000 tBRL, reservada no cofre na mesma transação. Ele compra numa loja credenciada e o cofre paga a loja direto; fora do cadastro, a compra é recusada.
6. **Inadimplência.** Quem não paga é marcado como inadimplente por qualquer pessoa, sai do sorteio e da votação, e a carta dele, se ainda não usada, é congelada.
7. **Código novo.** O código do grupo só muda (no mesmo endereço) e o sorteador só é trocado para um código cujo hash a maioria dos membros ativos aprovou.

Com 4 cotas e 2 assembleias, cada assembleia tem 2 vagas, e o grupo termina com todos contemplados, se todos pagarem.

## Na testnet

O grafo da demonstração, depois do roteiro de versões (o `group` na v2, atualizado no lugar; o `beacon` de volta à v1, depois de um rollback). O estado completo está em [`caatinga.artifacts.json`](caatinga.artifacts.json), com o histórico de cada contrato.

| Contrato | Endereço | Hash do WASM | Versão |
|---|---|---|---|
| `brl` | [`CAEGKRF3…TOCMB`](https://stellar.expert/explorer/testnet/contract/CAEGKRF3BKFKZBCZGTSFHMOEKRQTLXEXZMX2K63GVI2OZ6MCOTITOCMB) | `5b3a8b4f` | imutável |
| `registry` | [`CCVOKW2G…WBELYB`](https://stellar.expert/explorer/testnet/contract/CCVOKW2G2CHNN2ISIX7QJUXDEQPE3TSZHFQUR7L2CZFKSCOSYHWBELYB) | `9c30dfc4` | imutável |
| `beacon` | [`CDMFATIO…TFPCIP5`](https://stellar.expert/explorer/testnet/contract/CDMFATIOBBPRBNDLSBBSIPNNIHXE3PFBQ7W6CCQ47T3PNCZJTTFPCIP5) | `66bb8464` | v1 (troca por contrato novo, com aprovação) |
| `vault` | [`CATOKAGW…RWV5YP`](https://stellar.expert/explorer/testnet/contract/CATOKAGW3XB4PK4H7NJQH4AVF56PYXOK34LKNPUMMXHOTN2JUWRWV5YP) | `73732b3b` | imutável |
| `credit` | [`CDJAGVCG…TDK2UVI`](https://stellar.expert/explorer/testnet/contract/CDJAGVCGESDSLQSWMQ5NVNJ4K66VQCJGKIBY6H7VEOS6WD5FQTDK2UVI) | `af2284fa` | imutável |
| `group` | [`CDYTW4TR…KBNRA`](https://stellar.expert/explorer/testnet/contract/CDYTW4TR3YO435LU3R2FIVKKY6UCTSHJ2BJP6QLEGDP5TY7PCXJKBNRA) | `b7549769` | v2 (atualização no lugar, com aprovação) |

- **Demonstração de ponta a ponta** (duas assembleias, quatro contemplados, compra recusada fora do cadastro): [`docs/DEMO_TXS.md`](docs/DEMO_TXS.md), com o link de cada transação, e a saída completa em [`docs/evidencias/demo/demo.log`](docs/evidencias/demo/demo.log).
- **Prazo de vida (TTL):** instâncias e códigos estendidos em 7/12/2026 até o ledger 7.130.611 ou mais (cerca de 58 dias; `scripts/extend-ttl.sh`, saída em [`docs/evidencias/ttl/extend-ttl.log`](docs/evidencias/ttl/extend-ttl.log)).

## Como o Caatinga foi usado

| O quê | Como | Evidência |
|---|---|---|
| Ordem de implantação e ligações de construtor | `dependsOn` e `deployArgs` com `${contracts.<nome>.contractId}` e `${source.address}` no [`caatinga.config.ts`](caatinga.config.ts): `vault` depende de `brl`; `credit` de `registry` e `vault`; `group` de `brl`, `vault`, `credit` e `beacon` | [`deploy-no-wire.log`](docs/evidencias/base/deploy-no-wire.log) |
| Ligações que fecham ciclos ou mudam (`ctg wire`) | `postDeploy`: `vault.set_authorities`, `credit.set_group`, `group.set_beacon`, `registry.accredit`. Os setters aceitam o mesmo valor de novo, então o wire roda quantas vezes for preciso | [`wire-1.log`](docs/evidencias/base/wire-1.log), [`wire-2.log`](docs/evidencias/base/wire-2.log) |
| Conferência de cada ligação | `postDeployRead` e `smoke` com leituras que recebem o endereço esperado (`vault.is_wired`, `credit.is_wired`, `group.is_beacon`): o smoke fica vermelho de verdade quando uma ligação está errada | [`smoke.log`](docs/evidencias/grafo/smoke.log), [`6-smoke-vermelho.log`](docs/evidencias/versoes/6-smoke-vermelho.log) |
| Artefatos versionados | `caatinga.artifacts.json` (versão 2, com histórico por contrato) e os bindings de cada contrato em [`bindings/`](bindings/); `ctg status --strict` confere que estão em dia | [`status.log`](docs/evidencias/grafo/status.log) |
| Duas versões do mesmo código | `buildFeatures: ["--features", "v2"]` compila a v2 do `group` e do `beacon` a partir do mesmo crate | [`caatinga.config.ts`](caatinga.config.ts) |
| Atualização no lugar | `ctg upgrade group --expected-hash`, recusada pelo contrato sem os votos e aceita depois da aprovação | [`docs/evidencias/versoes/`](docs/evidencias/versoes/) |
| Troca de dependência e rollback | `ctg deploy beacon --upgrade`, `ctg wire` recusado e depois aceito, `ctg rollback beacon --to <anterior>` (lido do histórico com `jq`), `ctg generate`, `ctg inspect` | [`docs/evidencias/versoes/`](docs/evidencias/versoes/) |
| Regressão e CI | `ctg regression --skip-deploy` depois do ciclo de versões; no GitHub Actions, `ctg regression`, `ctg ci run` e `ctg status --strict` contra o grafo implantado, com uma identidade descartável do friendbot | [`15-regression.log`](docs/evidencias/versoes/15-regression.log), [`.github/workflows/ci.yml`](.github/workflows/ci.yml) |
| Demonstração | só `ctg invoke` e `ctg read` ([`scripts/demo.sh`](scripts/demo.sh)) | [`demo.log`](docs/evidencias/demo/demo.log) |

O que travou e quanto tempo custou, inclusive um bug do `ctg rollback` com a causa no código e uma proposta de correção: [`docs/FRICTION_LOG.md`](docs/FRICTION_LOG.md). Tempos e comandos: [`docs/METRICS.md`](docs/METRICS.md).

## Versões governadas, na testnet

| Tag | O que aconteceu | Evidência |
|---|---|---|
| `v1.0.0` | grafo de seis contratos e a demonstração completa | [`demo.log`](docs/evidencias/demo/demo.log) |
| `v1.1.0` | `ctg upgrade group` para a v2 recusado sem votos (`Error(Contract, #1)`); três membros aprovam o hash; o mesmo upgrade passa, no mesmo endereço e com o estado do grupo | [`1-upgrade-sem-votos.log`](docs/evidencias/versoes/1-upgrade-sem-votos.log) a [`4-smoke-v1.1.0.log`](docs/evidencias/versoes/4-smoke-v1.1.0.log) |
| `v1.2.0` | sorteador v2 num endereço novo; smoke vermelho; `ctg wire` recusado pelo contrato; três membros aprovam; wire, smoke e status verdes | [`5-deploy-beacon-v2.log`](docs/evidencias/versoes/5-deploy-beacon-v2.log) a [`9-wire-e-smoke-verdes.log`](docs/evidencias/versoes/9-wire-e-smoke-verdes.log) |
| `v1.2.1` | `ctg rollback` do sorteador; smoke vermelho; o wire de volta também é recusado até os membros aprovarem o código v1; depois tudo verde e `ctg regression` | [`10-rollback-beacon.log`](docs/evidencias/versoes/10-rollback-beacon.log) a [`15-regression.log`](docs/evidencias/versoes/15-regression.log) |

Política por contrato: o `vault`, a `credit`, o `brl` e o `registry` não têm função de atualização; o `group` se atualiza no lugar; o `beacon` é trocado por contrato novo. Os dois últimos, só para códigos aprovados pelos membros. Por quê, e o que acontece se uma dependência mudar: [`docs/COMPOSABILITY_RISKS.md`](docs/COMPOSABILITY_RISKS.md).

## Rodar do zero

Precisa de Node 22, Rust 1.100.1 com o alvo `wasm32v1-none`, Stellar CLI 28.0.0, `jq` e `shellcheck`. O script [`scripts/clean-deploy.sh`](scripts/clean-deploy.sh) faz exatamente estes passos num clone novo, com identidades novas (saída em [`docs/evidencias/clean-deploy/clean-deploy.log`](docs/evidencias/clean-deploy/clean-deploy.log)).

```bash
git clone https://github.com/pavarinekristen/contempla && cd contempla
npm ci
source scripts/env.sh        # identidades do projeto num diretório próprio
bash scripts/identities.sh   # admin, ana, bruno, carla, davi, loja e golpe, pelo friendbot
npm run build                # ctg build dos seis contratos e as duas versões do group e do beacon
cargo test                   # 51 testes
bash scripts/check-wasm.sh   # o WASM que você compilou é o que a testnet executa no grafo registrado

# Um grafo seu: zere o registro (senão o ctg deploy reaproveita os endereços registrados)
printf '{"project":"contempla","networks":{"testnet":{"contracts":{},"dependencyGraph":{}}},"version":2}\n' > caatinga.artifacts.json
npx ctg deploy --network testnet --source admin    # grafo inteiro, wire e bindings
npx ctg wire --network testnet --source admin      # de novo: nada muda
npx ctg smoke --network testnet --source admin
npx ctg status --network testnet --strict
bash scripts/demo.sh                               # cerca de 10 minutos, só com ctg invoke e ctg read
```

## Testes

| Onde | O que prova |
|---|---|
| `contracts/group/src/test.rs` (20) | Com os outros cinco contratos em WASM e duas rodadas reais do drand: árvore exata de assinaturas da parcela (`env.auths()`); só o membro paga, uma vez por assembleia; fechamento só depois do prazo, com rodada futura; assembleia por sorteio e lance **sem nenhuma assinatura simulada** (a reserva no cofre passa porque o grupo a autoriza de verdade com `authorize_as_current_contract`); quem não pagou nunca é sorteado; regras do lance; lance vencedor antecipa a parcela; sem dinheiro, sem contemplação (art. 23); rodada errada ou repetida recusada; inadimplência congela a carta; o grupo termina com todos contemplados e o dinheiro conservado; upgrade só com a maioria (com os WASM v1 e v2) e mantendo o estado; votos de não membro, repetidos, revogados e de inadimplentes não contam; troca de sorteador só com código aprovado, e só para assembleias futuras; reentrância barrada pelo host |
| `contracts/vault/src/test.rs` (10) | Impostor não deposita nem mexe em lances; ligação de uma vez só e idempotente; reserva exige a carta e o grupo; reserva só do valor da carta e só do fundo comum livre; pagamento só pela carta e até o reservado; lance só volta para quem deu; taxa só pelo admin e só do balde dela; valores inválidos; os baldes sempre batem com o saldo e doação direta não entra neles |
| `contracts/credit/src/test.rs` (7) | Só o grupo emite e congela; a reserva exige a assinatura do grupo dentro da emissão; uma carta por membro; só o titular usa, e só em loja credenciada; até o valor da carta; carta congelada não paga e carta usada não congela; ligação idempotente |
| `contracts/beacon/src/test.rs` (8, 9 com a v2) | Três rodadas reais da quicknet conferidas; compressão igual à do drand; assinatura de outra rodada e ponto válido que não é assinatura recusados; ponto malformado vira erro, não derruba a chamada; `round_at` e `publication_time`; custo de 27,5 milhões de instruções (7% do limite); a v2 publica o evento |
| `contracts/brl/src/test.rs` (4), `contracts/registry/src/test.rs` (2) | Nome e símbolo fixos; só o admin emite; transferência exige o remetente; saldo insuficiente; só o admin credencia e descredencia |

Os pontos críticos foram conferidos com mutações (o código quebrado de propósito, um de cada vez): sem o `authorize_as_current_contract`, sem a assinatura do grupo na reserva, sem a conta do fundo livre, sem a assinatura do titular na compra, troca de sorteador e upgrade sem aprovação, e sorteio aceitando quem não pagou. Cada mutação derrubou o teste que a guarda.

## Documentos

- [`docs/COMPOSABILITY_RISKS.md`](docs/COMPOSABILITY_RISKS.md): quem confia em quem, atualização de dependências, reentrância e o pior caso.
- [`docs/LEI.md`](docs/LEI.md): da Lei 11.795/2008 para o contrato, artigo por artigo, e o que ficou de fora.
- [`docs/DEMO_TXS.md`](docs/DEMO_TXS.md): as transações da demonstração.
- [`docs/FRICTION_LOG.md`](docs/FRICTION_LOG.md) e [`docs/METRICS.md`](docs/METRICS.md).
- [`docs/doctor-first.txt`](docs/doctor-first.txt) e [`docs/doctor-last.txt`](docs/doctor-last.txt).

## Licença e código de terceiros

Apache-2.0. A moeda de teste é adaptada do exemplo de token do `stellar/soroban-examples`, e a conferência das rodadas do drand, do `nema1502/stellar-randomness-examples`, ambos Apache-2.0: detalhes em [`THIRD_PARTY.md`](THIRD_PARTY.md).
