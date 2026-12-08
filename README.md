# Contempla

**O consórcio brasileiro na Stellar.** Um grupo paga parcelas num cofre; a cada assembleia, alguém é contemplado por um sorteio público que o próprio contrato confere (drand) ou pelo maior lance, e recebe uma carta de crédito que só vale em loja credenciada. No fim, a sobra é dividida entre quem pagou tudo. As regras do grupo só mudam se a maioria das cotas aprovar o código novo, para aquela finalidade e uma vez só. São seis contratos Soroban que se chamam, implantados, ligados e versionados com o [Caatinga](https://github.com/Dione-b/caatinga).

Projeto da trilha **Multi-Contract & Composable DeFi** do Latam Caatinga Bounties.

> **English summary.** Contempla brings the Brazilian *consórcio* (a regulated group-savings scheme: members pay monthly installments into a common fund, and each assembly awards credit letters by lottery and by bid) to Stellar as six composable Soroban contracts:
>
> - `brl` (SEP-41 test token), `registry` (accredited stores), `beacon` (verifies drand quicknet rounds on-chain with the BLS12-381 host functions), `vault` (holds the money in buckets: common fund, reserved, reserve fund, fee, bids), `credit` (non-transferable credit letter, redeemable only at accredited stores) and `group` (invited members, installments, assemblies, defaults, final settlement and member-approved code).
> - **Real cross-contract calls with cross-contract authorization:** one member signature on `group.pay` covers the `brl.transfer` two contracts below (the `vault` itself only checks that the `group` is calling); the `group` uses `authorize_as_current_contract` so that the `credit` can reserve value in the `vault`, which requires both signatures.
> - **Caatinga does the wiring and the versions:** `dependsOn` and `deployArgs` resolve the deployment order and constructor addresses; `postDeploy` hooks run by `ctg wire` close the cycles and are idempotent; `ctg smoke` reads every edge, constructor edges included, so a redeployed dependency that the rest still ignores turns it red; `ctg upgrade`, `ctg deploy --upgrade`, `ctg rollback`, `ctg regression` and `ctg ci run` are used on testnet. The contracts only accept new code (group upgrade, beacon swap) whose WASM hash a majority of **all quotas** approved on-chain **for that purpose**; approvals expire when any code changes and are consumed when used. Nothing changes while a draw is pending; if the round is not delivered within an hour, anyone can execute an approved change (a beacon with different code, or a group upgrade that fixes a new future round at the same time), so the code that draws is never chosen after the number is known.
> - Nothing pays a list of people in one transaction (losing bids and the final settlement are pulled by each member), and a 100-member group runs end to end within the network's per-transaction limits (measured in a test with the group as WASM). Every stuck-money case we know of has a way out: a defaulter's letter stays reserved for them until they pay or the group ends; after the last assembly there is a grace period for late installments; members who paid everything but were never contemplated are paid first, up to the credit value; those who stopped paying get back what they put into the common fund (minus what they spent of a letter, if they had one); holders who paid everything can take an unused letter balance in cash at the end; the number of awards per assembly adapts, so a slot lost for lack of funds comes back later (up to 4 per assembly; in a group already planned at 4, whoever is left is paid in the settlement instead); the settlement keeps up with money that arrives later and, if nobody paid everything, splits by installments paid.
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
4. **Assembleia.** Depois do prazo, qualquer pessoa fecha a assembleia: o grupo fixa uma rodada futura do drand, que ninguém conhece ainda, e grava qual sorteador vale. Quando a rodada sai, qualquer pessoa entrega a assinatura dela; o sorteador confere a assinatura BLS dentro do contrato e o grupo sorteia. As vagas da assembleia são o que falta contemplar dividido pelas assembleias que faltam (até 4), então uma vaga perdida por falta de dinheiro volta depois, se houver folga até 4 (num grupo planejado com 4 por assembleia, quem sobrar recebe em dinheiro no acerto). A 1ª vaga vai por sorteio, a seguinte pelo maior lance (o lance sempre tem essa vaga, se houver dinheiro) e as que sobrarem por novos sorteios, cada uma só se o fundo comum cobrir a carta (Lei 11.795/2008, art. 23). O lance que não venceu fica no cofre até quem o deu retirar.
5. **Carta de crédito.** O contemplado recebe uma carta de 1.000 tBRL, reservada no cofre na mesma transação. Ele compra numa loja credenciada e o cofre paga a loja direto; fora do cadastro, a compra é recusada.
6. **Inadimplência.** Quem não paga é marcado como inadimplente por qualquer pessoa e sai do sorteio e da votação. A carta dele é congelada, mesmo se já foi usada em parte, e o saldo continua reservado para ele: se ele pagar o que deve, sai da inadimplência e a carta volta a valer. Se terminar o grupo inadimplente, depois da carência qualquer pessoa cancela a carta: do saldo dela, ele recebe de volta o que pôs no fundo comum menos o que gastou, e o resto entra na sobra.
7. **Carência e acerto final.** Depois da última assembleia há uma carência de um período para as parcelas atrasadas. Depois dela, qualquer pessoa fecha o acerto, que divide o fundo de reserva e a sobra do fundo comum em três faixas, nesta ordem: quem pagou tudo e nunca foi contemplado recebe o valor da carta em dinheiro, até o que pôs no fundo comum (art. 31); quem nunca foi contemplado e não pagou tudo recebe de volta o que pôs no fundo comum (art. 30); o resto vai em partes iguais para quem pagou todas as parcelas (art. 32) ou, se ninguém pagou tudo, na proporção das parcelas pagas. Cada um resgata a sua parte, e o dinheiro que entrar depois (uma carta cancelada) também é dividido. Quem tem carta e pagou tudo pode, depois da carência, receber em dinheiro o saldo que não usou (art. 31).
8. **Código novo.** O código do grupo só muda (no mesmo endereço) e o sorteador só é trocado para um código cujo hash a maioria de todas as cotas aprovou para essa finalidade (membros marcados como inadimplentes não votam, mas a cota deles conta). Os votos valem só na assembleia em que foram dados (ou até o acerto, depois da última) e até a próxima mudança de código, e são consumidos quando usados; depois que o primeiro membro entra, nenhuma mudança sem votos, nem se o admin esvaziar o grupo antes do início. Enquanto uma assembleia espera a rodada do sorteio, nada muda. Se a rodada não sair em 1 hora (o drand parou, o sorteio falha), todas as cotas votam, inclusive as inadimplentes, e qualquer um executa a mudança aprovada: outro sorteador, com outro código, com o qual se fixa uma rodada nova; ou uma atualização do grupo, que fixa a rodada nova junto. O código que vai sortear nunca é escolhido com o número já conhecido. Uma rodada nova com o mesmo código de sorteador é recusada, mas uma maioria que aprove outro código ainda poderia refazer o sorteio depois de 1 hora sem entrega: a proteção de verdade é alguém entregar a rodada assim que ela sai, o que qualquer um pode fazer.

Com 4 cotas e 2 assembleias, cada assembleia tem 2 vagas, e o grupo termina com todos contemplados, se todos pagarem em dia. Se um atraso deixar sem carta alguém que pagou tudo, ele recebe primeiro, no acerto, até o valor dela em dinheiro (o que houver na sobra). O contrato aceita até 100 cotas e até 4 contemplações por assembleia: tetos medidos contra os limites de transação da rede (ver [`docs/COMPOSABILITY_RISKS.md`](docs/COMPOSABILITY_RISKS.md), seção 5).

## Na testnet

O grafo atual (tag `v3.0.0`), depois do ciclo de versões: o `group` na v2, atualizado no lugar; o `beacon` de volta à v1, depois de um rollback. O estado completo está em [`caatinga.artifacts.json`](caatinga.artifacts.json), com o histórico de cada contrato, inclusive os grafos anteriores (`reason: force-redeploy`).

| Contrato | Endereço | Hash do WASM | Versão |
|---|---|---|---|
| `brl` | [`CDJVJ6QO…V2PSKN4P`](https://stellar.expert/explorer/testnet/contract/CDJVJ6QO56NVP5EV47FICVBAMLPSYJKQH6ZYFA4NCOMYI7RAV2PSKN4P) | `5b3a8b4f` | imutável |
| `registry` | [`CCXEIAD6…UFSEUOG`](https://stellar.expert/explorer/testnet/contract/CCXEIAD6NMBKWN324MVGMJXXDGPQLBJ5QWGLWPI5OFJXFLVLBUFSEUOG) | `a7c9dddc` | imutável |
| `beacon` | [`CAFNO65M…S6FYZHHK`](https://stellar.expert/explorer/testnet/contract/CAFNO65MOH6MS5GBVHCSNKGOZMMDUV3SBBNZWLNJN352YUPHS6FYZHHK) | `c40e44f3` | v1 (troca por contrato novo, com aprovação) |
| `vault` | [`CAERLBGC…RFAWCKXL`](https://stellar.expert/explorer/testnet/contract/CAERLBGC7PCW672DVBZSDVGWZOBN3AO66K4IKMW6VE6W5TIWRFAWCKXL) | `cefe7b77` | imutável |
| `credit` | [`CDTZLEAW…JCJISD2`](https://stellar.expert/explorer/testnet/contract/CDTZLEAW4FF66RDGAGVZE35PYLOYQC77T2SWYAE4Q554MXXZWJCJISD2) | `b638ca88` | imutável |
| `group` | [`CAKZ3DDI…44EJXOYH`](https://stellar.expert/explorer/testnet/contract/CAKZ3DDIQ4K3FIVJXW6PLVNUK2JA7G3BBJG4SCI3AWYNKHQ444EJXOYH) | `89fa026a` | v2 (atualização no lugar, com aprovação) |

- **Demonstração de ponta a ponta**, rodada no bash 3.2.57 (o do macOS): convites, duas assembleias, quatro contemplados (Bruno por sorteio e Carla por lance na 1ª, com o lance do Bruno retirado; Ana e Davi por sorteio na 2ª), compra recusada fora do cadastro, a carência (acerto e saldo em dinheiro recusados antes do fim dela), o Davi recebendo em dinheiro os 1.000 tBRL da carta que não usou (art. 31), e o acerto final, com 20 tBRL resgatados por cada um. Cada transação em [`docs/DEMO_TXS.md`](docs/DEMO_TXS.md); a saída completa em [`docs/evidencias/demo/demo.log`](docs/evidencias/demo/demo.log).
- **Prazo de vida (TTL):** instâncias e códigos estendidos em 8/12/2026 até o ledger 7.136.990 ou mais (cerca de 58 dias; `scripts/extend-ttl.sh`, saída em [`docs/evidencias/ttl/extend-ttl.log`](docs/evidencias/ttl/extend-ttl.log)).
- **Os grafos anteriores** continuam na testnet, encerrados, e as evidências deles ficam como histórico: o primeiro (tags `v1.x`), com a falha de governança que a primeira revisão encontrou, em [`docs/evidencias/v1/`](docs/evidencias/v1/); o segundo (tags `v2.x`), antes das revisões cegas do código, em [`docs/evidencias/v2/`](docs/evidencias/v2/).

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
| `v1.0.0` a `v1.2.1` | o primeiro grafo e o primeiro ciclo de versões (o voto ainda não dizia para que servia) | [`docs/evidencias/v1/versoes/`](docs/evidencias/v1/versoes/) |
| `v2.0.0` a `v2.2.1` | o segundo grafo: voto por finalidade, acerto final e escala medida, antes das revisões cegas do código | [`docs/evidencias/v2/versoes/`](docs/evidencias/v2/versoes/) |
| `v3.0.0` | o grafo atual, com as correções das revisões cegas, e a demonstração completa | [`grafo/`](docs/evidencias/grafo/), [`demo.log`](docs/evidencias/demo/demo.log) |
| `v3.1.0` | `ctg upgrade group` para a v2 recusado sem votos (`Error(Contract, #1)`); três membros aprovam o hash **como sorteador** e o upgrade continua recusado; eles retiram esses votos, aprovam para atualizar o grupo, e o mesmo upgrade passa, no mesmo endereço e com o estado do grupo (na testnet, com o grupo já encerrado; com o grupo em andamento, nos testes); os votos usados somem | [`1-upgrade-sem-votos.log`](docs/evidencias/versoes/1-upgrade-sem-votos.log) a [`5-smoke-v3.1.0.log`](docs/evidencias/versoes/5-smoke-v3.1.0.log) |
| `v3.2.0` | sorteador v2 num endereço novo; smoke vermelho; `ctg wire` recusado pelo contrato; três membros aprovam como sorteador; wire, smoke e status verdes, e os votos usados somem | [`6-deploy-beacon-v2.log`](docs/evidencias/versoes/6-deploy-beacon-v2.log) a [`10-wire-e-smoke-verdes.log`](docs/evidencias/versoes/10-wire-e-smoke-verdes.log) |
| `v3.2.1` | `ctg rollback` do sorteador; smoke vermelho; o wire de volta também é recusado até os membros aprovarem de novo o código v1; depois tudo verde, `check-wasm` igual nos seis e `ctg regression` | [`11-rollback-beacon.log`](docs/evidencias/versoes/11-rollback-beacon.log) a [`16-regression.log`](docs/evidencias/versoes/16-regression.log) |

Política por contrato: o `vault`, a `credit`, o `brl` e o `registry` não têm função de atualização; o `group` se atualiza no lugar; o `beacon` é trocado por contrato novo. Os dois últimos, só para códigos aprovados pelos membros para essa finalidade. Por quê, e o que acontece se uma dependência mudar: [`docs/COMPOSABILITY_RISKS.md`](docs/COMPOSABILITY_RISKS.md).

## Rodar do zero

Precisa de bash (o 3.2 do macOS serve), git, curl, jq, Node 22, Rust 1.100.1 com o alvo `wasm32v1-none` e Stellar CLI 28.0.0. O script [`scripts/clean-deploy.sh`](scripts/clean-deploy.sh) faz estes passos, inclusive a demonstração inteira, num clone novo, com identidades novas (saída em [`docs/evidencias/clean-deploy/clean-deploy.log`](docs/evidencias/clean-deploy/clean-deploy.log)).

```bash
git clone https://github.com/pavarinekristen/contempla && cd contempla
npm ci
source scripts/env.sh        # identidades do projeto num diretório próprio
bash scripts/identities.sh   # admin, ana, bruno, carla, davi, loja e golpe, pelo friendbot
npm run build                # ctg build dos seis contratos e as duas versões do group e do beacon
cargo test                   # 85 testes (uns 4 minutos, por causa do grupo de 100 cotas)
cargo test --manifest-path contracts/beacon/Cargo.toml --features v2   # 9 testes do sorteador v2
bash scripts/check-wasm.sh   # o WASM que você compilou é o que a testnet executa no grafo registrado

# Um grafo seu: zere o registro (senão o ctg deploy reaproveita os endereços registrados)
printf '{"project":"contempla","networks":{"testnet":{"contracts":{},"dependencyGraph":{}}},"version":2}\n' > caatinga.artifacts.json
npx ctg deploy --network testnet --source admin    # grafo inteiro, wire e bindings
npx ctg wire --network testnet --source admin      # de novo: nada muda
npx ctg smoke --network testnet --source admin
npx ctg status --network testnet --strict
bash scripts/demo.sh                               # uns 15 minutos, só com ctg invoke e ctg read
```

## Testes

| Onde | O que prova |
|---|---|
| `contracts/group/src/test.rs` (51) | Com os outros cinco contratos em WASM e duas rodadas reais do drand: adesão só por convite, remoção antes do início, e grupo esvaziado não volta a aceitar mudança sem votos; construtor recusa parâmetros fora dos limites e um cofre com outro valor de carta ou outra moeda; árvore exata de assinaturas da parcela (`env.auths()`); só o membro paga, uma parcela de cada vez; fechamento só depois do prazo, com rodada futura; parcela e lance esperam o sorteio; rodada nova só depois de 1 hora sem entrega e com outro sorteador aprovado (nem um gêmeo do mesmo código serve); assembleia por sorteio e lance **sem nenhuma assinatura simulada** (a reserva no cofre passa porque o grupo a autoriza de verdade com `authorize_as_current_contract`); quem não pagou nunca é sorteado; regras do lance, e contemplado não dá lance; o maior lance vence entre quem não foi sorteado, e com uma vaga só por assembleia o lance ainda pode vencer; uma vaga perdida por falta de dinheiro volta na assembleia seguinte; lance que perdeu só volta a quem deu, por retirada ou no lance seguinte; lance vencedor antecipa a parcela; sem dinheiro, sem contemplação (art. 23); rodada errada ou repetida recusada; inadimplência congela até carta usada em parte, com o saldo ainda reservado, e a carta é cancelada no fim, mesmo de quem nunca foi marcado; pagamento atrasado regulariza e descongela, mesmo com o fundo livre zerado; carência depois da última assembleia; quem pagou tudo e ficou sem carta recebe primeiro no acerto, e o atraso de outro não tira o lugar dele; quem nunca foi contemplado e deixou de pagar recebe de volta o que pôs no fundo comum, e o contemplado que deixou de pagar recebe, do saldo da carta cancelada, o que pôs menos o que gastou; a carta não usada vira dinheiro no fim, só para quem pagou tudo e só a pedido do titular; acerto que acompanha o dinheiro que chega depois, cada parte paga uma vez, e divisão proporcional quando ninguém pagou tudo; grupo termina com todos contemplados e o dinheiro conservado; voto para sorteador não atualiza o grupo; maioria de todas as cotas, e inadimplente não vota, salvo para destravar um sorteio preso; votos valem só na assembleia em que foram dados e perdem a validade quando outro código muda e no início do grupo; ninguém entra antes de o sorteador estar ligado; upgrade só com a maioria (com os WASM v1 e v2), mantendo o estado e consumindo os votos; aprovação não conta antes do início; só o admin pede a mudança, a não ser com o sorteio preso; votos de não membro, repetidos e revogados não contam; o código do grupo não muda durante o sorteio, e com o sorteio preso a atualização aprovada fixa uma rodada nova; troca de sorteador só com código aprovado, só para assembleias futuras; reentrância barrada pelo host (o teste confere o erro de reentrada); e um grupo de 100 cotas inteiro, com o group em WASM e uma atualização aprovada, dentro dos limites de transação da rede |
| `contracts/vault/src/test.rs` (12) | Impostor não deposita nem mexe em lances, mesmo com saldo e assinando a própria transferência; ligação de uma vez só e idempotente; cofre sem ligação recusa tudo; reserva exige a carta e o grupo, exatamente o valor da carta e só do fundo comum livre; liberação só pela carta e até o reservado; acerto só pelo grupo, primeiro do fundo de reserva, nunca do reservado nem da taxa; pagamento só pela carta e até o reservado; lance só volta para quem deu; taxa só pelo admin e só do balde dela; valores inválidos; os baldes sempre batem com o saldo e doação direta não entra neles |
| `contracts/credit/src/test.rs` (8) | Só o grupo emite, congela, descongela, cancela e paga o saldo em dinheiro; a reserva exige a assinatura do grupo dentro da emissão; uma carta por membro; só o titular usa, e só em loja credenciada; até o valor da carta; congelar mantém o saldo reservado, descongelar devolve o uso, cancelar uma carta congelada devolve o saldo ao fundo, o cancelamento devolve ao titular no máximo o saldo da carta, e o saldo em dinheiro vai para o titular, uma vez, e nunca de carta congelada; ligação idempotente, de uma vez e só pelo admin |
| `contracts/beacon/src/test.rs` (8, 9 com a v2) | Três rodadas reais da quicknet conferidas; compressão igual à do drand; assinatura de outra rodada e ponto válido que não é assinatura recusados; ponto malformado vira erro, não derruba a chamada; `round_at` e `publication_time`; custo de 27,5 milhões de instruções (7% do limite); a v2 publica o evento (no CI, com `--features v2`) |
| `contracts/brl/src/test.rs` (4), `contracts/registry/src/test.rs` (2) | Nome e símbolo fixos; só o admin emite; transferência exige o remetente; saldo insuficiente; só o admin credencia e descredencia |

**Testes de mutação.** O [`scripts/mutations.py`](scripts/mutations.py) quebra de propósito, uma de cada vez, 73 defesas: cada `require_auth` entre contratos e de pessoas (cofre, carta e grupo), o voto por finalidade, a maioria das cotas, a validade e o consumo dos votos, o bloqueio durante o sorteio e a saída do sorteio preso, a rodada nova só com outro código de sorteador, parcela e lance esperando o sorteio, o convite e o sorteador ligado antes da adesão, o prazo do fechamento, a condição da inadimplência, as vagas que se ajustam, a vaga do lance e o maior lance, a carência, as três faixas do acerto, a parte paga uma vez, o cancelamento da carta e a devolução ao titular, o saldo em dinheiro, a retirada do lance, os tetos e a moeda no construtor, a loja credenciada, a validação do ponto e a conferência BLS, entre outras. Para cada uma, roda os testes e confere que algum teste com nome falha (o registro diz quais); uma mutação que não compila conta como buraco. Nas mutações do cofre e da carta, o WASM é recompilado e os testes de ponta a ponta do grupo rodam também. Registro em [`docs/evidencias/mutacoes/mutations.log`](docs/evidencias/mutacoes/mutations.log).

## Documentos

- [`docs/COMPOSABILITY_RISKS.md`](docs/COMPOSABILITY_RISKS.md): quem confia em quem, atualização e dessincronização de dependências, reentrância, onde o dinheiro pode ficar preso, escala e o pior caso.
- [`docs/LEI.md`](docs/LEI.md): da Lei 11.795/2008 para o contrato, artigo por artigo, e o que ficou de fora.
- [`docs/DEMO_TXS.md`](docs/DEMO_TXS.md): as transações da demonstração.
- [`docs/FRICTION_LOG.md`](docs/FRICTION_LOG.md) e [`docs/METRICS.md`](docs/METRICS.md).
- [`docs/doctor-first.txt`](docs/doctor-first.txt) e [`docs/doctor-last.txt`](docs/doctor-last.txt).
- [`docs/evidencias/v1/`](docs/evidencias/v1/) e [`docs/evidencias/v2/`](docs/evidencias/v2/): as evidências dos grafos anteriores (tags `v1.x` e `v2.x`).

## Licença e código de terceiros

Apache-2.0. A moeda de teste é adaptada do exemplo de token do `stellar/soroban-examples`, e a conferência das rodadas do drand, do `nema1502/stellar-randomness-examples`, ambos Apache-2.0: detalhes em [`THIRD_PARTY.md`](THIRD_PARTY.md).
