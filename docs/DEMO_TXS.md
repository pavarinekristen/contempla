# Transações da demonstração na testnet

Geradas pelo `bash scripts/demo.sh` em 2026-12-08T06:41:37Z (UTC), rodado no bash 3.2.57(2)-release (a versão do macOS), só com `ctg invoke` e `ctg read`, no grafo abaixo (o da tag `v4.0.0`). Saída completa em [`evidencias/demo/demo.log`](evidencias/demo/demo.log). Cada linha leva à transação no stellar.expert.

## O grafo

| Contrato | Endereço | Hash do WASM |
|---|---|---|
| `brl` | [`CBQ4ZITGVNEFX4IIWEJA3Y3XHMBUJM7LTW3BLTHX7IILGFQZ6KR65V5K`](https://stellar.expert/explorer/testnet/contract/CBQ4ZITGVNEFX4IIWEJA3Y3XHMBUJM7LTW3BLTHX7IILGFQZ6KR65V5K) | `5b3a8b4fb0ac5670…` |
| `registry` | [`CBKGMOIJK6GWHIKWOYNLZR3LZP5IWITTGAPRY6EGKIZVZMAI72VKNAEM`](https://stellar.expert/explorer/testnet/contract/CBKGMOIJK6GWHIKWOYNLZR3LZP5IWITTGAPRY6EGKIZVZMAI72VKNAEM) | `9df0e5a0cbd13e1b…` |
| `beacon` | [`CCNDNRRV2TCU5BTGOI4CVSBGBPT4V7OV5WPBZEHSNL5LI6RIA3VP35SD`](https://stellar.expert/explorer/testnet/contract/CCNDNRRV2TCU5BTGOI4CVSBGBPT4V7OV5WPBZEHSNL5LI6RIA3VP35SD) | `c40e44f3ad656d3f…` |
| `vault` | [`CAKQQ3LA3HSSCV473DBSKC6DPSJVNYR7VEIDTE3G7VP2J6JUNEB7EMXO`](https://stellar.expert/explorer/testnet/contract/CAKQQ3LA3HSSCV473DBSKC6DPSJVNYR7VEIDTE3G7VP2J6JUNEB7EMXO) | `cefe7b776a951e0a…` |
| `credit` | [`CBCBOILJ6HVOGGCDIIJ5MSKUC7C7WA3EW6AVYFJGHNGMHULSAWDZUQDR`](https://stellar.expert/explorer/testnet/contract/CBCBOILJ6HVOGGCDIIJ5MSKUC7C7WA3EW6AVYFJGHNGMHULSAWDZUQDR) | `52628b648278b961…` |
| `group` | [`CDUZSMZXFV6NHYUNAMDSSD6PZ5I7IKRRFRC5BKNNXDQ2FLELOLLX22SL`](https://stellar.expert/explorer/testnet/contract/CDUZSMZXFV6NHYUNAMDSSD6PZ5I7IKRRFRC5BKNNXDQ2FLELOLLX22SL) | `e3f5aa0ced3cc329…` |

## O admin convida os quatro; eles recebem tBRL de teste (só o admin emite) e entram

| Quem | Chamada | Transação |
|---|---|---|
| admin | `group.invite` | [`b8c1593418…`](https://stellar.expert/explorer/testnet/tx/b8c1593418f5eb65536ce5b51817662b68b0b12130bf6ee4ee77669a1e448ac3) |
| admin | `group.invite` | [`89d57a9635…`](https://stellar.expert/explorer/testnet/tx/89d57a96356f63d7e3c14312d87dabf5737505158d80db187db14e707ddfb6c9) |
| admin | `group.invite` | [`ae0679b7b6…`](https://stellar.expert/explorer/testnet/tx/ae0679b7b650254b5dd1e973baba3fd6fcdeebc1e4b07318cb293abf98f984cc) |
| admin | `group.invite` | [`0507d40dea…`](https://stellar.expert/explorer/testnet/tx/0507d40dea6f1e9bc767a63cde199a734ea385f930d99d380ffeae11d0b26583) |
| admin | `brl.mint` | [`27508623ba…`](https://stellar.expert/explorer/testnet/tx/27508623bae376f68f5433f20bda93c94a7deb612587ec56acc2471139490b6d) |
| admin | `brl.mint` | [`c38c8856b9…`](https://stellar.expert/explorer/testnet/tx/c38c8856b9d753847281216f1eed48581d8c6fa021e72639ce1714b17b680a2d) |
| admin | `brl.mint` | [`db17042a01…`](https://stellar.expert/explorer/testnet/tx/db17042a01343239a61e178365cac5f1cadd43147be309f1ae902692059949e5) |
| admin | `brl.mint` | [`ef6ee40eac…`](https://stellar.expert/explorer/testnet/tx/ef6ee40eacec58755f3c94166defe14ae6de0ba6d1a2cf59bab1c00251c3fa9c) |
| ana | `group.join` | [`554c712a6f…`](https://stellar.expert/explorer/testnet/tx/554c712a6f7f64bae1539172c03c950a9ac24b05cc29a6daa1280d789270444d) |
| bruno | `group.join` | [`c202132e77…`](https://stellar.expert/explorer/testnet/tx/c202132e77b8e485b930b6e41c84a6fe4b4c190fbcdd74dbb9984ba01a3887c0) |
| carla | `group.join` | [`f82bb92bf4…`](https://stellar.expert/explorer/testnet/tx/f82bb92bf41ee94282bf26d83ea22feada5dc8ae7f8b685aafc82de4df360ae5) |
| davi | `group.join` | [`9f456fb8bd…`](https://stellar.expert/explorer/testnet/tx/9f456fb8bd7a1e3d45b16fb6e86caad91308b3506cd8a04e512b78d64890abc7) |
| golpe | `group.join` | recusado na simulação: `Error(Contract, #21)` |
| admin | `group.start` | [`8ed486d005…`](https://stellar.expert/explorer/testnet/tx/8ed486d005ba598634b1535408c19f5f35a4778a43a52c4fcbcc843cc01905c1) |

## Parcelas da assembleia 1 (uma assinatura do membro cobre group, vault e brl)

| Quem | Chamada | Transação |
|---|---|---|
| ana | `group.pay` | [`5cf4cd90e8…`](https://stellar.expert/explorer/testnet/tx/5cf4cd90e871272630025ec0dbd04f2811ab5162620d485335e9623eb93075cc) |
| bruno | `group.pay` | [`22ff69db4f…`](https://stellar.expert/explorer/testnet/tx/22ff69db4f786defcef92edc524e48170a76bc15e5a46543f9dd061194c0b879) |
| carla | `group.pay` | [`585594c908…`](https://stellar.expert/explorer/testnet/tx/585594c908dcf7496800988a136f9dee80e331ac154c4248af75352f18048365) |
| davi | `group.pay` | [`b297747b8f…`](https://stellar.expert/explorer/testnet/tx/b297747b8faddd5ba36c518685e04b85b80e4e7cfd4de74b718a9cabe7223e8f) |

## Lances (antecipação de parcelas): Bruno 300 tBRL, Carla 200 tBRL

| Quem | Chamada | Transação |
|---|---|---|
| bruno | `group.bid` | [`46f27cea87…`](https://stellar.expert/explorer/testnet/tx/46f27cea87e56b455948c2a8eaa2c8f8015c51381158bc0d3e64f5eb8ce3c764) |
| carla | `group.bid` | [`4491855a02…`](https://stellar.expert/explorer/testnet/tx/4491855a02ea7ced5ad6d9b9fda77fe3a5c3822ed5e7199dfb306e084fb72c63) |

## Assembleia 1

| Quem | Chamada | Transação |
|---|---|---|
| loja | `group.close_assembly` | [`5bcadd6482…`](https://stellar.expert/explorer/testnet/tx/5bcadd6482750b6a0b385ede6be259dc4b2816bf027d1d7e96f42a080d446d7b) |
| | rodada do drand fixada no fechamento | [34636350](https://api.drand.sh/52db9ba70e0cc0f6eaf7803dd07447a1f5477735fd3f661792ba94600c84e971/public/34636350) |
| | randomness publicado pelo drand | `dd1a2a548cd8f0464520879c15c851f9c3f0d4aad304b646da581140e2d4d694` |
| loja | `group.assemble` | [`3cae797d78…`](https://stellar.expert/explorer/testnet/tx/3cae797d78aa70eeb612b6567d36b2a1af62965e29be20879321d5037746d41b) |
| bruno | contemplado na assembleia 1 (lance, antecipou 300 tBRL) | |
| davi | contemplado na assembleia 1 (sorteio) | |

## Lance que não venceu fica no cofre até quem o deu retirar

| Quem | Chamada | Transação |
|---|---|---|
| carla | `group.withdraw_bid` | [`bbd8419bee…`](https://stellar.expert/explorer/testnet/tx/bbd8419beeefbdbb10e7a7908bfb8efe8a66e5f10c6a2ae7ff3dd34e3c303a79) |
| carla | retirou o lance que não venceu: 200 tBRL | |

## Compra com a carta: na loja credenciada paga; fora do cadastro, recusada

| Quem | Chamada | Transação |
|---|---|---|
| bruno | `credit.redeem` | recusado na simulação: `Error(Contract, #6)` |
| bruno | `credit.redeem` | [`d52266fbf7…`](https://stellar.expert/explorer/testnet/tx/d52266fbf75fceec99dca69075076d0147574d233a2dd4d8ce398ac47e44747b) |

## Parcelas da assembleia 2 (quem venceu por lance já antecipou a parte do fundo comum)

| Quem | Chamada | Transação |
|---|---|---|
| ana | `group.pay` | [`ea56c9ccff…`](https://stellar.expert/explorer/testnet/tx/ea56c9ccffc2ca235b608fe4318dddd9cd4541db2b3d5798df36961cd30ec6d7) |
| bruno | `group.pay` | [`55780a0ead…`](https://stellar.expert/explorer/testnet/tx/55780a0eadd39c9a1db019e66e8b65f16d560850bc642d7726f2dd328268e246) |
| carla | `group.pay` | [`ec15dacb29…`](https://stellar.expert/explorer/testnet/tx/ec15dacb297308c331e32f08d3522a601f1eef9b3eeb56692e16400f1eaef564) |
| davi | `group.pay` | [`bab4e898b8…`](https://stellar.expert/explorer/testnet/tx/bab4e898b8f889d86695354952fdca96d3e2427539486419a22645b474461405) |

## Assembleia 2

| Quem | Chamada | Transação |
|---|---|---|
| loja | `group.close_assembly` | [`f11358d7b9…`](https://stellar.expert/explorer/testnet/tx/f11358d7b9ad3e4a5ce81b6d002a82eaa7e39a04a2fed9878faeff72898f7dca) |
| | rodada do drand fixada no fechamento | [34636426](https://api.drand.sh/52db9ba70e0cc0f6eaf7803dd07447a1f5477735fd3f661792ba94600c84e971/public/34636426) |
| | randomness publicado pelo drand | `cf9864bf2f33c5988029f549caa1f0902a22c2d990610827b071819f8734271b` |
| loja | `group.assemble` | [`0036b1c3aa…`](https://stellar.expert/explorer/testnet/tx/0036b1c3aa648c88026a2f87537e4031e28f642ca30f0fb9ad54b1cfe3bfae0d) |
| ana | contemplado na assembleia 2 (sorteio) | |
| bruno | contemplado na assembleia 1 (lance, antecipou 300 tBRL) | |
| carla | contemplado na assembleia 2 (sorteio) | |
| davi | contemplado na assembleia 1 (sorteio) | |

## Fim do grupo: {"assembly":2,"closed_at":1796712614,"deadline":1796712834,"phase":"Finished"}

| Quem | Chamada | Transação |
|---|---|---|
| ana | `credit.redeem` | [`c4f7aa7e00…`](https://stellar.expert/explorer/testnet/tx/c4f7aa7e006403fc38112b65506a0d45654c5aa991f78dc7e3d04ba8877fda0a) |
| carla | `credit.redeem` | [`5efdd913b9…`](https://stellar.expert/explorer/testnet/tx/5efdd913b9c837116b0a133a26166b227082f0c932a7c116765c6928f8d32cd2) |

## Carência: depois da última assembleia, um período para parcelas atrasadas

| Quem | Chamada | Transação |
|---|---|---|
| loja | `group.settle` | recusado na simulação: `Error(Contract, #14)` |
| davi | `group.cash_out_letter` | recusado na simulação: `Error(Contract, #14)` |

## Carta não usada vira dinheiro (art. 31): davi pagou tudo e pede o saldo da carta

| Quem | Chamada | Transação |
|---|---|---|
| davi | `group.cash_out_letter` | [`bf5aadd14a…`](https://stellar.expert/explorer/testnet/tx/bf5aadd14a34357f315a335fd455853b02e9448651fb2dec889eb8ed17613796) |
| davi | saldo da carta em dinheiro: 1000 tBRL | |

## Acerto final (art. 32): fundo de reserva e sobra do fundo comum, em partes iguais entre quem pagou tudo. Qualquer um fecha o acerto e pede o resgate; o dinheiro vai ao membro.

| Quem | Chamada | Transação |
|---|---|---|
| | a dividir no acerto: 80 tBRL | |
| loja | `group.settle` | [`55a6932728…`](https://stellar.expert/explorer/testnet/tx/55a69327280bb2b6c71fd901acf089298935868a57a44ca76bf6167e31cac325) |
| | parte de cada um: 20 tBRL | |
| loja | `group.claim_share` | [`6c5d811a17…`](https://stellar.expert/explorer/testnet/tx/6c5d811a1725c088aa01ec62c16d659561a842da38124167847209e1b9e5a1ba) |
| loja | `group.claim_share` | [`ef38167c3c…`](https://stellar.expert/explorer/testnet/tx/ef38167c3cbf367fbff1f1e0edd3113996c0e9bee63e54eb6301b11ef2462837) |
| loja | `group.claim_share` | [`3958d8fdb9…`](https://stellar.expert/explorer/testnet/tx/3958d8fdb98ecbee4f4dad61bafc1e6bec9abad59c1cdc9b1e55cfff614c562c) |
| loja | `group.claim_share` | [`e21b3a03c4…`](https://stellar.expert/explorer/testnet/tx/e21b3a03c41b95268bbd85553d1148cd2a891b1afb7f1e072f8fdc563e5847e4) |
| loja | `group.claim_share` | recusado na simulação: `Error(Contract, #26)` |

Códigos de erro: `#21` é `NotInvited` (só entra quem o admin convidou); `#6` é `NotAccredited` (loja fora do cadastro); `#14` é `TooEarly` (o acerto e o saldo da carta em dinheiro só depois da carência); `#26` é `AlreadyClaimed` (cada parte da sobra é paga uma vez).
