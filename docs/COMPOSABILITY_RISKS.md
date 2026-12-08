# Riscos de composição

O Contempla são seis contratos que se chamam. Este documento diz, para cada ligação, quem confia em quem, o que acontece se uma dependência mudar ou se comportar mal, onde o dinheiro pode ficar preso, até onde o grupo escala, e o que o código faz a respeito. Cada defesa aponta o teste que a confere.

> **English summary.** Six Soroban contracts: `brl` (test token), `registry` (accredited stores), `beacon` (drand quicknet verifier), `vault` (money, in buckets), `credit` (non-transferable credit letter) and `group` (installments, assemblies, member-approved code). Money contracts (`vault`, `credit`, `brl`, `registry`) are immutable and only obey the `group` and `credit` addresses wired once. The `group` can change code in place and swap its `beacon`, but only to a WASM hash approved by a majority of active members **for that purpose** (upgrade or beacon), read on-chain with `Address::executable`; approvals only count after the group starts, are consumed when used, and no code changes while a draw is pending. `ctg smoke` reads every edge, constructor edges included, so a redeployed dependency that the rest still ignores turns it red. Reentrancy is blocked by the Soroban host and tested. Nothing pays a list of people in one transaction (losing bids and the final settlement are pulled by each member), and a 100-member group runs end to end within the network's per-transaction limits. Worst case, stated plainly: malicious `group` code approved by the members can move everything but the fee bucket (free common fund and reserve fund through `settle_to`, escrowed bids through `commit_bid`, and unspent letters by freezing them); the defense is the purpose-scoped, single-use member vote on a public, reproducible WASM hash.

## 1. O grafo e a direção da confiança

| Quem chama | Quem é chamado | O que pede | Como o chamado confere |
|---|---|---|---|
| `group` | `vault` | `deposit`, `escrow_bid`, `refund_bid`, `commit_bid`, `settle_to` | `group.require_auth()`: só o endereço de grupo gravado no `set_authorities` (o `group` é o invocador direto, então a assinatura dele é automática) |
| `vault` | `brl` | `transfer` do membro para o cofre, do cofre para a loja, do cofre para quem retira o lance e do cofre para quem resgata a parte da sobra | a assinatura do membro, dada uma vez no `group.pay` ou no `group.bid`, cobre a transferência dois contratos abaixo (`payment_auth_tree_is_exact`); as saídas do cofre são assinadas pelo próprio cofre |
| `group` | `beacon` | `round_at` no fechamento e `verify` na assembleia | nenhuma: é só leitura, e o `verify` recusa assinatura falsa |
| `group` | `credit` | `issue`, `freeze`, `unfreeze` | `group.require_auth()` com o grupo gravado no `set_group` |
| `credit` | `vault` | `reserve` | assinatura da `credit` **e** do `group`. Como quem chama o cofre é a carta, o grupo autoriza essa subchamada antes, com `authorize_as_current_contract` (`assembly_contemplates_one_by_draw_and_one_by_bid_without_any_mocked_signature`, `issue_reserves_only_with_the_group_signature_on_the_reserve`) |
| `credit` | `vault` | `pay_seller`, `release` | `credit.require_auth()`, e só até o valor reservado (`pay_seller_only_by_credit_and_up_to_reserved`, `release_only_by_credit_and_up_to_reserved`) |
| `credit` | `registry` | `is_accredited` | leitura |

A confiança corre num sentido só. Os contratos que guardam ou movem dinheiro (`vault`, `credit`) e os que definem o que o dinheiro vale e onde pode ser gasto (`brl`, `registry`) não têm função de atualização: o código deles não muda depois do deploy. Quem pode mudar é o `group`, e só com a aprovação dos membros.

## 2. Atualização de dependências

| Contrato | Política | Por quê | Onde está |
|---|---|---|---|
| `vault`, `credit`, `brl`, `registry` | **imutáveis** | Guardam ou movem dinheiro, ou definem onde ele pode ser gasto. Um bug aqui não se corrige: o grupo seguinte usa contratos novos. | sem função `upgrade` |
| `group` | **atualização no lugar** (`ctg upgrade group`), mesmo endereço e mesmo estado, só para um hash de WASM aprovado pela maioria dos membros ativos para essa finalidade | O grupo tem estado (membros, parcelas, votos) que não pode se perder, e as regras podem precisar de correção durante o grupo. | `upgrade`, `approve_code`, `revoke_code`; testes `upgrade_needs_the_majority_and_keeps_the_state`, `upgrade_to_unapproved_code_is_refused_by_the_contract`, `beacon_votes_do_not_upgrade_the_group`, `upgrade_consumes_the_votes_in_this_code`, `only_the_admin_requests_upgrades_and_beacon_swaps_even_when_approved` |
| `beacon` | **troca por contrato novo** (`ctg deploy beacon --upgrade`, depois `ctg wire`), só para um contrato cujo código a maioria aprovou para essa finalidade | Não tem estado: trocar o endereço é mais simples e mais fácil de auditar do que atualizar no lugar. O grupo lê o hash do código do sorteador novo (`Address::executable`) e confere com os votos. | `set_beacon`; testes `set_beacon_needs_an_approved_code_and_the_votes_are_consumed`, `beacon_swap_applies_to_the_next_assemblies` |

Riscos e o que o código faz:

- **Voto com finalidade.** Cada voto diz para que serve: atualizar o grupo (`1`) ou trocar o sorteador (`2`). Um código aprovado como sorteador não serve para atualizar o grupo, e vice-versa. Isso fecha o ataque que a revisão encontrou: o admin pegar os votos dados ao WASM do sorteador e trocar o código do grupo por ele, o que seria irreversível e prenderia o cofre (`beacon_votes_do_not_upgrade_the_group`; na testnet, [`versoes/2-votos-na-finalidade-errada.log`](evidencias/versoes/2-votos-na-finalidade-errada.log)).
- **Voto de uma vez só.** Os votos usados numa atualização ou numa troca de sorteador são apagados. Voltar para uma versão anterior é outra mudança, com votos novos. Rollback não é atalho para fugir da votação (`upgrade_consumes_the_votes_in_this_code`, `set_beacon_needs_an_approved_code_and_the_votes_are_consumed`).
- **Nada muda durante o sorteio.** Enquanto uma assembleia espera a rodada do drand, `upgrade` e `set_beacon` são recusados: ninguém escolhe o código que vai sortear depois de ver o número. Se a rodada não for entregue em 1 hora (o drand parou, o sorteador quebrou), qualquer um fixa uma rodada nova (`retry_draw`) e o sorteador pode ser trocado, com votos, para o grupo não travar. O preço dessa saída: depois de 1 hora, o número da rodada antiga já é público, e um código já aprovado poderia entrar antes do sorteio. Por isso quem participa deve realizar a assembleia logo que a rodada sai; qualquer um pode chamar o `assemble` (`no_code_changes_while_a_draw_is_pending`, `a_new_round_can_be_fixed_only_after_the_draw_timeout`).
- **Dependência trocada por baixo.** Um sorteador viciado (sempre o mesmo número) só entraria no grupo pelo `set_beacon`, que exige o hash aprovado. Um contrato com outro código tem outro hash.
- **Troca no meio de uma assembleia.** O fechamento grava qual sorteador vale para aquela assembleia; trocar depois só vale para as próximas.
- **Antes do início.** Antes do primeiro membro, o admin liga o sorteador sozinho (é o primeiro `ctg wire`). Do primeiro membro até o grupo começar (com todas as cotas preenchidas), nenhuma aprovação conta, então nem o grupo nem o sorteador mudam: ninguém aprova sozinho num grupo vazio (`approvals_do_not_count_before_the_group_starts`).
- **Dependência reimplantada e o resto apontando para a antiga.** Se alguém rodar `ctg deploy vault --upgrade` (ou `registry`, ou `brl`) e depois `ctg wire`, o cofre novo aceitaria a ligação, mas o `group` e a `credit` continuariam chamando o antigo. O `ctg smoke` lê todas as ligações, inclusive as do construtor: `vault.is_wired(group, credit)`, `credit.is_wired(group)`, `credit.is_linked(vault, registry)`, `group.is_wired(token, vault, credit)` (que também confere se o cofre tem a mesma moeda e o mesmo valor de carta do grupo), `group.is_beacon(beacon)` e `registry.is_accredited(loja)`. Com uma dependência dessincronizada, o smoke fica vermelho ([`grafo/leituras-com-endereco-errado.log`](evidencias/grafo/leituras-com-endereco-errado.log)). O grupo também não nasce ligado a um cofre com outro valor de carta ou outra moeda (`constructor_edges_are_checked_and_a_mismatched_vault_is_refused`).
- **Ligações de uma vez.** As ligações feitas pelo `ctg wire` (`set_authorities`, `set_group`) aceitam o mesmo endereço de novo sem mudar nada e recusam outro (`AlreadySet`), e só o admin as faz (`set_authorities_is_idempotent_and_set_once`, `set_group_is_idempotent_set_once_and_only_by_the_admin`). O sorteador muda só pela regra acima.

## 3. Reentrância

O host da Soroban não deixa um contrato ser chamado de novo enquanto ele está na pilha de chamadas ("Contract re-entry is not allowed"), direta ou indiretamente. O teste `reentrancy_is_blocked_by_the_host` usa uma moeda maliciosa que, dentro do `transfer`, tenta pagar de novo a parcela (`group.pay`, `vault.deposit`, `token.transfer`, `group.pay`): a chamada inteira é desfeita, nem a parcela nem os baldes mudam, e o teste confere que o erro é o de reentrada do host.

Mesmo assim, o código segue checagens antes de efeitos: o cofre atualiza os baldes antes de transferir, a carta grava o gasto antes de pedir o pagamento ao cofre, o grupo marca a parte resgatada antes de pagar, e qualquer falha desfaz a transação inteira (a Soroban é atômica por transação).

## 4. Onde o dinheiro pode ficar preso, e a saída de cada caso

| Situação | Saída | Teste |
|---|---|---|
| Lance que não venceu | Fica em custódia no cofre, em nome de quem o deu, até ele retirar (`withdraw_bid`); se ele der outro lance antes, o antigo volta primeiro. Só o dono retira. | `losing_bid_is_withdrawn_only_by_its_owner_or_returned_on_the_next_bid` |
| Carta de quem ficou inadimplente | É congelada mesmo se já foi usada em parte, e o saldo dela volta ao fundo comum livre (serve para as próximas contemplações e para o acerto). | `default_freezes_even_a_partly_used_letter_and_releases_the_rest` |
| Quem perdeu um prazo | Pode pagar a parcela em aberto mais antiga a qualquer momento em que o grupo recebe parcelas. Em dia de novo, sai da inadimplência, volta a concorrer e votar, e a carta dele é descongelada e reservada de novo, se o fundo livre cobrir o saldo. | `late_payment_regularizes_and_unfreezes_the_letter` |
| Sobra do fundo comum e fundo de reserva no fim do grupo | `settle` fixa partes iguais para quem pagou tudo, e cada um resgata a sua (art. 32). Sobra de arredondamento: menos de um stroop por membro. | `settle_splits_the_leftover_among_members_who_paid_everything` |
| Carta nunca usada | Continua reservada e valendo depois do acerto. A conversão em dinheiro do art. 31 não está nesta versão. | (mesmo teste) |
| Taxa de administração | Só o admin do cofre saca, e só esse balde. | `fees_only_by_admin_and_only_the_fee_bucket` |

Limitações conhecidas desta versão, apontadas pela segunda revisão do código e ainda não corrigidas no contrato implantado:

| Situação | O que acontece | Correção prevista |
|---|---|---|
| Quem se regulariza quando o fundo comum livre não cobre o saldo da carta | Sai da inadimplência, mas a carta continua congelada, e nada a descongela depois (o `pay` só tenta na volta). O saldo dela fica no fundo livre e entra no acerto, dividido entre todos. | Uma função para descongelar quando o fundo cobrir, chamável por qualquer um. |
| Atraso na última parcela | Depois da última assembleia, o grupo não recebe mais parcelas: quem perdeu esse prazo fica fora do acerto. | Uma carência depois da última assembleia, antes do acerto. |
| Inadimplência marcada depois do acerto | O saldo da carta congelada volta ao fundo livre, mas as partes já foram fixadas: esse valor fica no cofre. | Marcar antes do acerto (o próprio `settle` avisa no comentário) ou dividir por acumulador. |
| Ninguém pagou todas as parcelas | O acerto é recusado (`NothingToSettle`) e a sobra fica no cofre. | Devolução proporcional às parcelas pagas. |

O que continua sendo risco de verdade: o contemplado pode gastar a carta inteira logo depois da assembleia e parar de pagar. A inadimplência só pode ser marcada depois do fechamento da assembleia seguinte, e aí a carta já foi gasta. Sem garantia sobre o bem (no consórcio de verdade, o bem fica alienado ao grupo), quem pagou tudo recebe uma sobra menor no acerto. Está escrito no [`LEI.md`](LEI.md) como fora desta versão.

## 5. Até onde o grupo escala

Uma transação na Soroban tem limites (testnet e mainnet, conferidos com `stellar network settings`): 400 milhões de instruções, 40 MiB de memória, 400 entradas lidas ou gravadas, 200 gravadas e 16 KiB de eventos. O que o Contempla faz para caber:

- **Nenhuma operação paga uma lista de pessoas.** Antes, o sorteio devolvia cada lance perdedor e o acerto pagava cada membro dentro de uma transação só. Medido com o group em WASM, um grupo de 20 cotas com todos dando lance já passava do limite de memória no primeiro sorteio (106 MB). Agora cada um retira o próprio lance e resgata a própria parte, e o sorteio lê o valor dos lances no próprio grupo, sem uma chamada ao cofre por lance.
- **Tetos medidos, conferidos no construtor.** Até `MAX_MEMBERS` = 100 cotas e até `MAX_SLOTS` = 4 contemplações por assembleia (cada contemplação emite uma carta e reserva o valor no cofre, na mesma transação). O teste `largest_allowed_group_fits_the_network_limits` roda um grupo de 100 cotas e 25 assembleias do começo ao fim, com o group em WASM, todos pagando e todos os elegíveis dando lance em cada assembleia, e confere cada operação contra os limites, com o custo da conferência BLS real somado ao sorteio. Logo depois do início, a maioria aprova e faz um upgrade, para medir a contagem de votos com o grupo cheio. Os picos estão em [`escala/escala.log`](evidencias/escala/escala.log):

| Operação (pior vez, 100 cotas) | Instruções | Memória | Entradas (gravadas) | Eventos |
|---|---|---|---|---|
| `assemble`, com a conferência BLS real somada | 69,9 milhões (17%) | 31,7 MB (76%) | 123 (11) | 2,1 KiB |
| `upgrade` (conta os votos dos 100 membros) | 7,8 milhões | 1,9 MB | 109 (3) | 0,3 KiB |
| `settle` | 7,8 milhões | 3,8 MB | 105 (1) | 0,1 KiB |
| `bid` (com a devolução do lance antigo) | 11,9 milhões | 13,2 MB | 18 (6) | 0,8 KiB |
| `pay`, `withdraw_bid`, `claim_share`, `approve_code`, `close_assembly` | até 6,7 milhões | até 8,3 MB | até 16 (5) | até 0,6 KiB |

A memória do sorteio é o que limita, e é por isso que o teto de contemplações por assembleia é 4.

## 6. O pior caso, dito com todas as letras

- **Código de grupo malicioso aprovado.** Se a maioria dos membros ativos aprovar, para atualizar o grupo, um código malicioso, esse código pode levar tudo o que está no cofre, menos a taxa de administração: o fundo comum livre e o fundo de reserva (pelo `settle_to`, para qualquer endereço), os lances em custódia (pelo `commit_bid`, que os joga no fundo comum) e o saldo das cartas não usadas (congelando-as, o reservado volta ao fundo livre). A defesa é a votação: o hash votado é de um WASM público, que qualquer um compila do código-fonte e confere byte a byte (`scripts/check-wasm.sh`), cada voto vale só para uma finalidade e uma mudança, e nada muda durante um sorteio.
- **Quem convida decide quem vota.** A adesão é por convite do admin. Se o admin convidar contas dele que sejam a maioria das cotas, ele aprova código sozinho. Num uso real, a adesão passa pela identificação dos consorciados pela administradora.
- **Admin do cadastro.** O admin do `registry` decide onde a carta vale. Ele pode descredenciar uma loja (a carta deixa de valer lá) ou credenciar uma de fachada. Num uso real, o cadastro seria de uma entidade independente da administradora.
- **Admin do cofre.** Saca só o balde da taxa de administração (`fees_only_by_admin_and_only_the_fee_bucket`).
- **Moeda de teste.** O admin do `brl` emite à vontade: é a moeda da demonstração. Num uso real, o cofre usaria uma stablecoin existente (o `vault` recebe o endereço do token no construtor).
- **Sorteio.** O drand é mantido por uma rede de instituições (League of Entropy) e cada rodada é uma assinatura BLS conferida no contrato. Se a maioria dos nós da rede drand conspirasse, poderia escolher o número; é a confiança que se deposita no drand. A rodada é fixada no fechamento, cerca de 30 segundos no futuro, então nem quem fecha a assembleia conhece o número.
- **TTL.** Entradas e instâncias da Soroban expiram se ninguém estender o prazo. As escritas estendem por 120 dias, e as instâncias e o código foram estendidos antes da entrega (ver README).
