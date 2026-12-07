# Riscos de composição

O Contempla são seis contratos que se chamam. Este documento diz, para cada ligação, quem confia em quem, o que acontece se uma dependência mudar ou se comportar mal, e o que o código faz a respeito. Cada defesa aponta o teste que a confere.

> **English summary.** Six Soroban contracts: `brl` (test token), `registry` (accredited stores), `beacon` (drand quicknet verifier), `vault` (money, in buckets), `credit` (non-transferable credit letter) and `group` (installments, assemblies, member-approved code). Trust runs one way: money contracts (`vault`, `credit`, `brl`, `registry`) are immutable and only obey the `group` and `credit` addresses wired once; the `group` can change code in place and swap its `beacon`, but only to WASM hashes approved by a majority of active members, read on-chain with `Address::executable`. Reentrancy is blocked by the Soroban host and tested. Worst case, stated plainly: a malicious `group` code approved by the members, together with the registry admin accrediting a store they control, can drain the common fund through credit letters; the defenses are the member vote and the vault caps (a letter only spends what was reserved for it, and nothing is reserved beyond the free common fund).

## 1. O grafo e a direção da confiança

| Quem chama | Quem é chamado | O que pede | Como o chamado confere |
|---|---|---|---|
| `group` | `vault` | `deposit`, `escrow_bid`, `refund_bid`, `commit_bid` | `group.require_auth()`: só o endereço de grupo gravado no `set_authorities` (o `group` é o invocador direto, então a assinatura dele é automática) |
| `vault` | `brl` | `transfer` do membro para o cofre, do cofre para a loja e do cofre para quem perdeu o lance | a assinatura do membro, dada uma vez no `group.pay` ou no `group.bid`, cobre a transferência dois contratos abaixo (`payment_auth_tree_is_exact`) |
| `group` | `beacon` | `round_at` no fechamento e `verify` na assembleia | nenhuma: é só leitura, e o `verify` recusa assinatura falsa |
| `group` | `credit` | `issue`, `freeze` | `group.require_auth()` com o grupo gravado no `set_group` |
| `credit` | `vault` | `reserve` | assinatura da `credit` **e** do `group`. Como quem chama o cofre é a carta, o grupo autoriza essa subchamada antes, com `authorize_as_current_contract` (`assembly_contemplates_one_by_draw_and_one_by_bid_without_any_mocked_signature`, `issue_reserves_only_with_the_group_signature_on_the_reserve`) |
| `credit` | `vault` | `pay_seller` | `credit.require_auth()`, e só até o valor reservado (`pay_seller_only_by_credit_and_up_to_reserved`) |
| `credit` | `registry` | `is_accredited` | leitura |

A confiança corre num sentido só. Os contratos que guardam ou movem dinheiro (`vault`, `credit`) e os que definem o que o dinheiro vale e onde pode ser gasto (`brl`, `registry`) não têm função de atualização: o código deles não muda depois do deploy. Quem pode mudar é o `group`, e só com a aprovação dos membros.

## 2. Atualização de dependências

| Contrato | Política | Por quê | Onde está |
|---|---|---|---|
| `vault`, `credit`, `brl`, `registry` | **imutáveis** | Guardam ou movem dinheiro, ou definem onde ele pode ser gasto. Um bug aqui não se corrige: o grupo seguinte usa contratos novos. | sem função `upgrade` |
| `group` | **atualização no lugar** (`ctg upgrade group`), mesmo endereço e mesmo estado, só para um hash de WASM aprovado pela maioria dos membros ativos | O grupo tem estado (membros, parcelas, votos) que não pode se perder, e as regras podem precisar de correção durante o grupo. | `upgrade`, `approve_code`, `revoke_code`; testes `upgrade_needs_the_majority_and_keeps_the_state`, `upgrade_to_unapproved_code_is_refused_by_the_contract`, `only_the_admin_requests_the_upgrade_even_when_approved` |
| `beacon` | **troca por contrato novo** (`ctg deploy beacon --upgrade`, depois `ctg wire`), só para um contrato cujo código a maioria aprovou | Não tem estado: trocar o endereço é mais simples e mais fácil de auditar do que atualizar no lugar. O grupo lê o hash do código do sorteador novo (`Address::executable`) e confere com os votos. | `set_beacon`; testes `set_beacon_needs_an_approved_code_once_there_are_members`, `beacon_swap_applies_only_to_future_assemblies` |

Riscos e o que o código faz:

- **Dependência trocada por baixo.** Se alguém implantasse um sorteador viciado (sempre o mesmo número), ele só entraria no grupo pelo `set_beacon`, que exige o hash aprovado. Um contrato com outro código tem outro hash.
- **Troca no meio de uma assembleia.** O fechamento grava qual sorteador vale para aquela assembleia; trocar depois só vale para as próximas. Ninguém troca o sorteador depois de ver o número.
- **Rollback.** O `ctg rollback beacon --to <endereço antigo>` só muda o registro de artefatos; para o grupo voltar a usar o sorteador antigo, o `ctg wire` chama o `set_beacon`, que também exige o código aprovado. Voltar o `group` é outro `ctg upgrade` para o hash antigo, que também precisa de aprovação. Rollback não é atalho para fugir da votação.
- **Antes da primeira adesão** não há quem vote, e o admin liga o sorteador sozinho (é o primeiro `ctg wire`). Depois que entra o primeiro membro, acabou o atalho.
- **Ligações erradas.** As ligações feitas pelo `ctg wire` (`set_authorities`, `set_group`, `set_beacon`) são de uma vez: repetir com o mesmo endereço não muda nada, e outro endereço é recusado (`AlreadySet`), exceto o sorteador, que muda só pela regra acima. O `ctg smoke` confere cada ligação com leituras que recebem o endereço esperado (`vault.is_wired`, `credit.is_wired`, `group.is_beacon`) e fica vermelho se alguma estiver errada.

## 3. Reentrância

O host da Soroban não deixa um contrato ser chamado de novo enquanto ele está na pilha de chamadas ("Contract re-entry is not allowed"), direta ou indiretamente. O teste `reentrancy_is_blocked_by_the_host` usa uma moeda maliciosa que, dentro do `transfer`, tenta pagar de novo a parcela (`group.pay`, `vault.deposit`, `token.transfer`, `group.pay`): a chamada inteira é desfeita, e nem a parcela nem os baldes mudam.

Mesmo assim, o código segue checagens antes de efeitos: o cofre atualiza os baldes antes de transferir, a carta grava o gasto antes de pedir o pagamento ao cofre, e qualquer falha desfaz a transação inteira (a Soroban é atômica por transação).

## 4. O pior caso, dito com todas as letras

- **Código malicioso aprovado.** Se a maioria dos membros aprovar um código de grupo malicioso, esse código pode emitir cartas para quem quiser (até o fundo comum livre) e, com o admin do cadastro credenciando uma loja de fachada, gastar essas cartas. Os limites que continuam valendo: o cofre não reserva além do fundo comum livre, a carta não gasta além do reservado para ela, e o fundo de reserva, a taxa e os lances ficam fora do alcance da carta. A proteção é a votação dos membros e esses tetos.
- **Admin do cadastro.** O admin do `registry` decide onde a carta vale. Ele pode descredenciar uma loja (a carta deixa de valer lá) ou credenciar uma de fachada. Num uso real, o cadastro seria de uma entidade independente da administradora.
- **Admin do cofre.** Saca só o balde da taxa de administração (`fees_only_by_admin_and_only_the_fee_bucket`).
- **Moeda de teste.** O admin do `brl` emite à vontade: é a moeda da demonstração. Num uso real, o cofre usaria uma stablecoin existente (o `vault` recebe o endereço do token no construtor).
- **Sorteio.** O drand é mantido por uma rede de instituições (League of Entropy) e cada rodada é uma assinatura BLS conferida no contrato. Se a maioria dos nós da rede drand conspirasse, poderia escolher o número; é a confiança que se deposita no drand. A rodada é fixada no fechamento, cerca de 30 segundos no futuro, então nem quem fecha a assembleia conhece o número.
- **TTL.** Entradas e instâncias da Soroban expiram se ninguém estender o prazo. As escritas estendem por 120 dias, e as instâncias e o código foram estendidos antes da entrega (ver README).
