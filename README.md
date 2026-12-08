# Contempla

**O consórcio brasileiro na Stellar.** Um grupo paga parcelas num cofre; a cada assembleia, alguém é contemplado por um sorteio público que o próprio contrato confere (drand) ou pelo maior lance, e recebe uma carta de crédito que só vale em loja credenciada. No fim, a sobra é dividida entre quem pagou tudo. As regras do grupo só mudam se a maioria dos membros aprovar o código novo, para aquela finalidade e uma vez só. São seis contratos Soroban que se chamam, implantados, ligados e versionados com o [Caatinga](https://github.com/Dione-b/caatinga).

Projeto da trilha **Multi-Contract & Composable DeFi** do Latam Caatinga Bounties.

> **English summary.** Contempla brings the Brazilian *consórcio* (a regulated group-savings scheme: members pay monthly installments into a common fund, and each assembly awards credit letters by lottery and by bid) to Stellar as six composable Soroban contracts:
>
> - `brl` (SEP-41 test token), `registry` (accredited stores), `beacon` (verifies drand quicknet rounds on-chain with the BLS12-381 host functions), `vault` (holds the money in buckets: common fund, reserved, reserve fund, fee, bids), `credit` (non-transferable credit letter, redeemable only at accredited stores) and `group` (invited members, installments, assemblies, defaults, final settlement and member-approved code).
> - **Real cross-contract calls with cross-contract authorization:** one member signature on `group.pay` covers the `brl.transfer` two contracts below (the `vault` itself only checks that the `group` is calling); the `group` uses `authorize_as_current_contract` so that the `credit` can reserve value in the `vault`, which requires both signatures.
> - **Caatinga does the wiring and the versions:** `dependsOn` and `deployArgs` resolve the deployment order and constructor addresses; `postDeploy` hooks run by `ctg wire` close the cycles and are idempotent; `ctg smoke` reads every edge, constructor edges included, so a redeployed dependency that the rest still ignores turns it red; `ctg upgrade`, `ctg deploy --upgrade`, `ctg rollback`, `ctg regression` and `ctg ci run` are used on testnet. The contracts only accept new code (group upgrade, beacon swap) whose WASM hash a majority of active members approved on-chain **for that purpose**; approvals are consumed when used and nothing changes while a draw is pending (unless the round is not delivered within an hour, so a stalled drand cannot freeze the group).
> - Nothing pays a list of people in one transaction (losing bids and the final settlement are pulled by each member), and a 100-member group runs end to end within the network's per-transaction limits (measured in a test with the group as WASM).
> - Composability risks (dependency upgrades, desync, reentrancy, stuck money, scale, worst case) are in [`docs/COMPOSABILITY_RISKS.md`](docs/COMPOSABILITY_RISKS.md). How each rule maps to the Brazilian consórcio law: [`docs/LEI.md`](docs/LEI.md).

## Como funciona

```mermaid
flowchart LR
    M([membro]) -- "join, pay, bid,<br/>withdraw_bid<br/>(uma assinatura)" --> G[group]
    G -- "deposit, escrow_bid,<br/>refund_bid, commit_bid,<br/>settle_to<br/>(group é o invocador)" --> V[vault]
    V -- "transfer<br/>(assinatura do membro,<br/>dada no group.pay)" --> B[brl]
    G -- "round_at, verify<br/>(leitura)" --> D[beacon<br/>drand quicknet]
    G -- "issue, freeze, unfreeze" --> C[credit]
    C -- "reserve<br/>(credit + group,<br/>authorize_as_current_contract)" --> V
    C -- "pay_seller, release<br/>(só credit, até o reservado)" --> V
    C -- "is_accredited<br/>(leitura)" --> R[registry]
    T([titular da carta]) -- "redeem<br/>(assinatura do titular)" --> C
    V -- "transfer" --> L([loja credenciada])
```

1. **Adesão.** O admin convida quatro pessoas (o papel da análise da administradora) e elas entram no grupo (4 cotas). Quem não foi convidado não entra. Antes do início, o admin pode tirar quem ocupou a cota e sumiu. O admin começa a primeira assembleia quando o grupo está cheio.
2. **Parcela.** Cada membro paga 560 tBRL: 500 para o fundo comum, 50 de taxa de administração e 10 de fundo de reserva. Uma assinatura dele no `group.pay` cobre a transferência do tBRL para o cofre, dois contratos abaixo. Quem atrasou paga a parcela em aberto mais antiga e volta a ficar em dia.
3. **Lance.** Quem está em dia pode oferecer um lance (antecipar parcelas). O dinheiro fica no cofre até a assembleia.
4. **Assembleia.** Depois do prazo, qualquer pessoa fecha a assembleia: o grupo fixa uma rodada futura do drand, que ninguém conhece ainda, e grava qual sorteador vale. Quando a rodada sai, qualquer pessoa entrega a assinatura dela; o sorteador confere a assinatura BLS dentro do contrato e o grupo sorteia. A 1ª vaga vai por sorteio, a 2ª pelo maior lance, e cada uma só se o fundo comum cobrir a carta (Lei 11.795/2008, art. 23). O lance que não venceu fica no cofre até quem o deu retirar.
5. **Carta de crédito.** O contemplado recebe uma carta de 1.000 tBRL, reservada no cofre na mesma transação. Ele compra numa loja credenciada e o cofre paga a loja direto; fora do cadastro, a compra é recusada.
6. **Inadimplência.** Quem não paga é marcado como inadimplente por qualquer pessoa, sai do sorteio e da votação, e a carta dele é congelada, mesmo se já foi usada em parte: o saldo volta ao fundo comum livre. Se ele pagar o que deve, sai da inadimplência e a carta é descongelada, se o fundo comum livre ainda cobrir o saldo dela (senão, ela continua congelada: limitação desta versão, ver [`docs/COMPOSABILITY_RISKS.md`](docs/COMPOSABILITY_RISKS.md), seção 4).
7. **Acerto final.** Depois da última assembleia, qualquer pessoa fecha o acerto: o fundo de reserva e a sobra do fundo comum são divididos em partes iguais entre quem pagou todas as parcelas (art. 32), e cada um resgata a sua.
8. **Código novo.** O código do grupo só muda (no mesmo endereço) e o sorteador só é trocado para um código cujo hash a maioria dos membros ativos aprovou para essa finalidade. Os votos são consumidos quando usados, e nada muda enquanto uma assembleia espera a rodada do sorteio, salvo se a rodada não for entregue em 1 hora (para o grupo não travar se o drand parar; aí o número já pode ser público, e por isso quem participa deve realizar a assembleia logo que a rodada sai).

Com 4 cotas e 2 assembleias, cada assembleia tem 2 vagas, e o grupo termina com todos contemplados, se todos pagarem. O contrato aceita até 100 cotas e até 4 contemplações por assembleia: tetos medidos contra os limites de transação da rede (ver [`docs/COMPOSABILITY_RISKS.md`](docs/COMPOSABILITY_RISKS.md), seção 5).

## Na testnet

O grafo com as correções da revisão (tag `v2.0.0`), depois do ciclo de versões: o `group` na v2, atualizado no lugar; o `beacon` de volta à v1, depois de um rollback. O estado completo está em [`caatinga.artifacts.json`](caatinga.artifacts.json), com o histórico de cada contrato, inclusive o grafo anterior (`reason: force-redeploy`).

| Contrato | Endereço | Hash do WASM | Versão |
|---|---|---|---|
| `brl` | [`CBTP2TAP…45AGEC`](https://stellar.expert/explorer/testnet/contract/CBTP2TAPOV4X6BYRUCAQSPTZCLRYINFF3DFZSST2UT2ZIXZYHC45AGEC) | `5b3a8b4f` | imutável |
| `registry` | [`CBO4CDSS…BVIYLF`](https://stellar.expert/explorer/testnet/contract/CBO4CDSSVD6ASKXUFSIO5ZHUFMZWXG3JOI6N5HYCSFCQRLEMKHBVIYLF) | `9c30dfc4` | imutável |
| `beacon` | [`CC2FZXQ3…O645WS`](https://stellar.expert/explorer/testnet/contract/CC2FZXQ3MWSCMO7F4OYG7RSJ5RTP5DDCGFT2KP5JILIDGQ4KTEO645WS) | `66bb8464` | v1 (troca por contrato novo, com aprovação) |
| `vault` | [`CAU6D37H…IDB77SR`](https://stellar.expert/explorer/testnet/contract/CAU6D37HPG6YQMHVQQOCNYUC7W23UMKFVPKTKEMQDMMYMFA57IDB77SR) | `2352f71c` | imutável |
| `credit` | [`CC37ML4J…JJY7Y36`](https://stellar.expert/explorer/testnet/contract/CC37ML4JRXEVKOBEVVZ267RYIHWO7NHAUWIN44KVN7AHVCPHZJJY7Y36) | `c36eb0eb` | imutável |
| `group` | [`CC35V2E4…KWNX4XT`](https://stellar.expert/explorer/testnet/contract/CC35V2E42XERMWQIGAIPJGIU3CQQ2OT3QY53M7DS47BACD4QVKWNX4XT) | `5fbd678b` | v2 (atualização no lugar, com aprovação) |

- **Demonstração de ponta a ponta**, rodada no bash 3.2.57 (o do macOS): convites, duas assembleias, quatro contemplados (Bruno por lance e Carla por sorteio na 1ª; Ana e Davi por sorteio na 2ª), o lance que não precisou ser usado retirado, compra recusada fora do cadastro, e o acerto final, com 20 tBRL resgatados por cada um. Cada transação em [`docs/DEMO_TXS.md`](docs/DEMO_TXS.md); a saída completa em [`docs/evidencias/demo/demo.log`](docs/evidencias/demo/demo.log).
- **Prazo de vida (TTL):** instâncias e códigos estendidos em 8/12/2026 até o ledger 7.134.170 ou mais (cerca de 58 dias; `scripts/extend-ttl.sh`, saída em [`docs/evidencias/ttl/extend-ttl.log`](docs/evidencias/ttl/extend-ttl.log)).
- **O grafo anterior** (tags `v1.0.0` a `v1.2.1`), com a falha de governança que a revisão encontrou, continua na testnet, encerrado, com o fundo comum e os lances zerados (sobraram lá os 400 tBRL de taxa e os 80 tBRL de fundo de reserva da demonstração antiga, que aquela versão não sabia dividir); as evidências dele estão em [`docs/evidencias/v1/`](docs/evidencias/v1/).

## Como o Caatinga foi usado

| O quê | Como | Evidência |
|---|---|---|
| Ordem de implantação e ligações de construtor | `dependsOn` e `deployArgs` com `${contracts.<nome>.contractId}` e `${source.address}` no [`caatinga.config.ts`](caatinga.config.ts): `vault` depende de `brl`; `credit` de `registry` e `vault`; `group` de `brl`, `vault`, `credit` e `beacon` | [`deploy.log`](docs/evidencias/grafo/deploy.log); no grafo anterior, [`deploy-no-wire.log`](docs/evidencias/v1/base/deploy-no-wire.log) |
| Ligações que fecham ciclos ou mudam (`ctg wire`) | `postDeploy`: `vault.set_authorities`, `credit.set_group`, `group.set_beacon`, `registry.accredit`. Os setters aceitam o mesmo valor de novo, então o wire roda quantas vezes for preciso | [`wire-de-novo.log`](docs/evidencias/grafo/wire-de-novo.log) |
| Conferência de cada ligação | `postDeployRead` e `smoke` com uma leitura por ligação, que recebe o endereço esperado: as do wire (`vault.is_wired`, `credit.is_wired`, `group.is_beacon`, `registry.is_accredited`) e as do construtor (`group.is_wired`, que também confere a moeda e o valor de carta do cofre, e `credit.is_linked`). Com uma dependência reimplantada e o resto apontando para a antiga, o smoke fica vermelho | [`smoke.log`](docs/evidencias/grafo/smoke.log), [`leituras-com-endereco-errado.log`](docs/evidencias/grafo/leituras-com-endereco-errado.log), [`7-smoke-vermelho.log`](docs/evidencias/versoes/7-smoke-vermelho.log) |
| Artefatos versionados | `caatinga.artifacts.json` (versão 2, com histórico por contrato, inclusive o grafo anterior) e os bindings de cada contrato em [`bindings/`](bindings/); `ctg status --strict` confere que estão em dia | [`status.log`](docs/evidencias/grafo/status.log) |
| Duas versões do mesmo código | `buildFeatures: ["--features", "v2"]` no `caatinga.config.ts` compila a v2 de um contrato a partir do mesmo crate: hoje, a do `group`; no ciclo de versões, também a do `beacon` (e de volta à v1 no rollback). O [`scripts/build-versions.sh`](scripts/build-versions.sh) compila as duas versões dos dois para os testes | [`caatinga.config.ts`](caatinga.config.ts) |
| Atualização no lugar | `ctg upgrade group --expected-hash`, recusada pelo contrato sem os votos, recusada de novo com votos na finalidade errada, e aceita depois da aprovação para atualizar o grupo | [`docs/evidencias/versoes/`](docs/evidencias/versoes/) |
| Troca de dependência e rollback | `ctg deploy beacon --upgrade`, `ctg wire` recusado e depois aceito, `ctg rollback beacon --to <anterior>` (lido do histórico com `jq`), `ctg generate`, `ctg inspect` | [`docs/evidencias/versoes/`](docs/evidencias/versoes/) |
| Regressão e CI | `ctg regression --skip-deploy` depois do ciclo de versões; no GitHub Actions, `ctg regression`, `ctg ci run` e `ctg status --strict` contra o grafo implantado, com uma identidade descartável do friendbot | [`16-regression.log`](docs/evidencias/versoes/16-regression.log), [`.github/workflows/ci.yml`](.github/workflows/ci.yml) |
| Demonstração | só `ctg invoke` e `ctg read` ([`scripts/demo.sh`](scripts/demo.sh)) | [`demo.log`](docs/evidencias/demo/demo.log) |

O que travou e quanto tempo custou, inclusive um bug do `ctg rollback` com a causa no código e uma proposta de correção: [`docs/FRICTION_LOG.md`](docs/FRICTION_LOG.md). Tempos e comandos: [`docs/METRICS.md`](docs/METRICS.md).

## Versões governadas, na testnet

| Tag | O que aconteceu | Evidência |
|---|---|---|
| `v1.0.0` a `v1.2.1` | o primeiro grafo e o primeiro ciclo de versões, antes das correções da revisão (o voto ainda não dizia para que servia) | [`docs/evidencias/v1/versoes/`](docs/evidencias/v1/versoes/) |
| `v2.0.0` | grafo novo com as correções da revisão e a demonstração completa | [`grafo/`](docs/evidencias/grafo/), [`demo.log`](docs/evidencias/demo/demo.log) |
| `v2.1.0` | `ctg upgrade group` para a v2 recusado sem votos (`Error(Contract, #1)`); três membros aprovam o hash **como sorteador** e o upgrade continua recusado; eles retiram esses votos, aprovam para atualizar o grupo, e o mesmo upgrade passa, no mesmo endereço e com o estado do grupo (na testnet, com o grupo já encerrado; com o grupo em andamento, nos testes); os votos usados somem | [`1-upgrade-sem-votos.log`](docs/evidencias/versoes/1-upgrade-sem-votos.log) a [`5-smoke-v2.1.0.log`](docs/evidencias/versoes/5-smoke-v2.1.0.log) |
| `v2.2.0` | sorteador v2 num endereço novo; smoke vermelho; `ctg wire` recusado pelo contrato; três membros aprovam como sorteador; wire, smoke e status verdes, e os votos usados somem | [`6-deploy-beacon-v2.log`](docs/evidencias/versoes/6-deploy-beacon-v2.log) a [`10-wire-e-smoke-verdes.log`](docs/evidencias/versoes/10-wire-e-smoke-verdes.log) |
| `v2.2.1` | `ctg rollback` do sorteador; smoke vermelho; o wire de volta também é recusado até os membros aprovarem de novo o código v1; depois tudo verde, `check-wasm` igual nos seis e `ctg regression` | [`11-rollback-beacon.log`](docs/evidencias/versoes/11-rollback-beacon.log) a [`16-regression.log`](docs/evidencias/versoes/16-regression.log) |

Política por contrato: o `vault`, a `credit`, o `brl` e o `registry` não têm função de atualização; o `group` se atualiza no lugar; o `beacon` é trocado por contrato novo. Os dois últimos, só para códigos aprovados pelos membros para essa finalidade. Por quê, e o que acontece se uma dependência mudar: [`docs/COMPOSABILITY_RISKS.md`](docs/COMPOSABILITY_RISKS.md).

## Rodar do zero

Precisa de bash (o 3.2 do macOS serve), git, curl, jq, Node 22, Rust 1.100.1 com o alvo `wasm32v1-none` e Stellar CLI 28.0.0. O script [`scripts/clean-deploy.sh`](scripts/clean-deploy.sh) faz estes passos, inclusive a demonstração inteira, num clone novo, com identidades novas (saída em [`docs/evidencias/clean-deploy/clean-deploy.log`](docs/evidencias/clean-deploy/clean-deploy.log)).

```bash
git clone https://github.com/pavarinekristen/contempla && cd contempla
npm ci
source scripts/env.sh        # identidades do projeto num diretório próprio
bash scripts/identities.sh   # admin, ana, bruno, carla, davi, loja e golpe, pelo friendbot
npm run build                # ctg build dos seis contratos e as duas versões do group e do beacon
cargo test                   # 66 testes (uns 4 minutos, por causa do grupo de 100 cotas)
cargo test --manifest-path contracts/beacon/Cargo.toml --features v2   # 9 testes do sorteador v2
bash scripts/check-wasm.sh   # o WASM que você compilou é o que a testnet executa no grafo registrado

# Um grafo seu: zere o registro (senão o ctg deploy reaproveita os endereços registrados)
printf '{"project":"contempla","networks":{"testnet":{"contracts":{},"dependencyGraph":{}}},"version":2}\n' > caatinga.artifacts.json
npx ctg deploy --network testnet --source admin    # grafo inteiro, wire e bindings
npx ctg wire --network testnet --source admin      # de novo: nada muda
npx ctg smoke --network testnet --source admin
npx ctg status --network testnet --strict
bash scripts/demo.sh                               # uns 12 minutos, só com ctg invoke e ctg read
```

## Testes

| Onde | O que prova |
|---|---|
| `contracts/group/src/test.rs` (33) | Com os outros cinco contratos em WASM e duas rodadas reais do drand: adesão só por convite, remoção antes do início; construtor recusa parâmetros fora dos limites e um cofre com outro valor de carta; árvore exata de assinaturas da parcela (`env.auths()`); só o membro paga, uma parcela de cada vez; fechamento só depois do prazo, com rodada futura, e rodada nova só depois de 1 hora sem entrega; assembleia por sorteio e lance **sem nenhuma assinatura simulada** (a reserva no cofre passa porque o grupo a autoriza de verdade com `authorize_as_current_contract`); quem não pagou nunca é sorteado; regras do lance; lance que perdeu só volta a quem deu, por retirada ou no lance seguinte; lance vencedor antecipa a parcela; sem dinheiro, sem contemplação (art. 23); rodada errada ou repetida recusada; inadimplência congela até carta usada em parte e devolve o saldo; pagamento atrasado regulariza e descongela; grupo termina com todos contemplados e o dinheiro conservado; acerto final só depois da última assembleia, partes iguais para quem pagou tudo, cada uma resgatada uma vez; voto para sorteador não atualiza o grupo; upgrade só com a maioria (com os WASM v1 e v2), mantendo o estado e consumindo os votos; aprovação não conta antes do início; só o admin pede a mudança; votos de não membro, repetidos, revogados e de inadimplentes não contam; nada muda durante o sorteio; troca de sorteador só com código aprovado, só para assembleias futuras; reentrância barrada pelo host (o teste confere o erro de reentrada); e um grupo de 100 cotas inteiro, com o group em WASM, dentro dos limites de transação da rede |
| `contracts/vault/src/test.rs` (12) | Impostor não deposita nem mexe em lances; ligação de uma vez só e idempotente; cofre sem ligação recusa tudo; reserva exige a carta e o grupo, até o valor da carta e só do fundo comum livre; liberação só pela carta e até o reservado; acerto só pelo grupo, primeiro do fundo de reserva, nunca do reservado nem da taxa; pagamento só pela carta e até o reservado; lance só volta para quem deu; taxa só pelo admin e só do balde dela; valores inválidos; os baldes sempre batem com o saldo e doação direta não entra neles |
| `contracts/credit/src/test.rs` (7) | Só o grupo emite, congela e descongela; a reserva exige a assinatura do grupo dentro da emissão; uma carta por membro; só o titular usa, e só em loja credenciada; até o valor da carta; congelar devolve o saldo até de carta usada, e descongelar reserva de novo; ligação idempotente, de uma vez e só pelo admin |
| `contracts/beacon/src/test.rs` (8, 9 com a v2) | Três rodadas reais da quicknet conferidas; compressão igual à do drand; assinatura de outra rodada e ponto válido que não é assinatura recusados; ponto malformado vira erro, não derruba a chamada; `round_at` e `publication_time`; custo de 27,5 milhões de instruções (7% do limite); a v2 publica o evento (no CI, com `--features v2`) |
| `contracts/brl/src/test.rs` (4), `contracts/registry/src/test.rs` (2) | Nome e símbolo fixos; só o admin emite; transferência exige o remetente; saldo insuficiente; só o admin credencia e descredencia |

**Testes de mutação.** O [`scripts/mutations.py`](scripts/mutations.py) quebra de propósito, uma de cada vez, 23 defesas (a autorização do grupo na reserva, o voto por finalidade, o consumo dos votos, o bloqueio durante o sorteio, o convite, o acerto só para quem pagou tudo, a parte paga uma vez, a retirada do lance, os tetos do construtor, a assinatura do titular, a loja credenciada, a conferência BLS e outras), roda os testes e confere que algum falha. As 23 foram pegas: [`docs/evidencias/mutacoes/mutations.log`](docs/evidencias/mutacoes/mutations.log), com o nome dos testes que pegaram cada uma.

## Documentos

- [`docs/COMPOSABILITY_RISKS.md`](docs/COMPOSABILITY_RISKS.md): quem confia em quem, atualização e dessincronização de dependências, reentrância, onde o dinheiro pode ficar preso, escala e o pior caso.
- [`docs/LEI.md`](docs/LEI.md): da Lei 11.795/2008 para o contrato, artigo por artigo, e o que ficou de fora.
- [`docs/DEMO_TXS.md`](docs/DEMO_TXS.md): as transações da demonstração.
- [`docs/FRICTION_LOG.md`](docs/FRICTION_LOG.md) e [`docs/METRICS.md`](docs/METRICS.md).
- [`docs/doctor-first.txt`](docs/doctor-first.txt) e [`docs/doctor-last.txt`](docs/doctor-last.txt).
- [`docs/evidencias/v1/`](docs/evidencias/v1/): as evidências do grafo anterior (tags `v1.0.0` a `v1.2.1`), antes das correções da revisão.

## Licença e código de terceiros

Apache-2.0. A moeda de teste é adaptada do exemplo de token do `stellar/soroban-examples`, e a conferência das rodadas do drand, do `nema1502/stellar-randomness-examples`, ambos Apache-2.0: detalhes em [`THIRD_PARTY.md`](THIRD_PARTY.md).
