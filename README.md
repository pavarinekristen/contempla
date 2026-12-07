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
