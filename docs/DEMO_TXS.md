# Transações da demonstração na testnet

Geradas pelo `bash scripts/demo.sh` em 2026-12-08T05:25:33Z (UTC), rodado no bash 3.2.57(2)-release (a versão do macOS), só com `ctg invoke` e `ctg read`, no grafo abaixo (o da tag `v3.0.0`). Saída completa em [`evidencias/demo/demo.log`](evidencias/demo/demo.log). Cada linha leva à transação no stellar.expert.

## O grafo

| Contrato | Endereço | Hash do WASM |
|---|---|---|
| `brl` | [`CDJVJ6QO56NVP5EV47FICVBAMLPSYJKQH6ZYFA4NCOMYI7RAV2PSKN4P`](https://stellar.expert/explorer/testnet/contract/CDJVJ6QO56NVP5EV47FICVBAMLPSYJKQH6ZYFA4NCOMYI7RAV2PSKN4P) | `5b3a8b4fb0ac5670…` |
| `registry` | [`CCXEIAD6NMBKWN324MVGMJXXDGPQLBJ5QWGLWPI5OFJXFLVLBUFSEUOG`](https://stellar.expert/explorer/testnet/contract/CCXEIAD6NMBKWN324MVGMJXXDGPQLBJ5QWGLWPI5OFJXFLVLBUFSEUOG) | `a7c9dddc8366647e…` |
| `beacon` | [`CAFNO65MOH6MS5GBVHCSNKGOZMMDUV3SBBNZWLNJN352YUPHS6FYZHHK`](https://stellar.expert/explorer/testnet/contract/CAFNO65MOH6MS5GBVHCSNKGOZMMDUV3SBBNZWLNJN352YUPHS6FYZHHK) | `c40e44f3ad656d3f…` |
| `vault` | [`CAERLBGC7PCW672DVBZSDVGWZOBN3AO66K4IKMW6VE6W5TIWRFAWCKXL`](https://stellar.expert/explorer/testnet/contract/CAERLBGC7PCW672DVBZSDVGWZOBN3AO66K4IKMW6VE6W5TIWRFAWCKXL) | `cefe7b776a951e0a…` |
| `credit` | [`CDTZLEAW4FF66RDGAGVZE35PYLOYQC77T2SWYAE4Q554MXXZWJCJISD2`](https://stellar.expert/explorer/testnet/contract/CDTZLEAW4FF66RDGAGVZE35PYLOYQC77T2SWYAE4Q554MXXZWJCJISD2) | `b638ca887c791e03…` |
| `group` | [`CAKZ3DDIQ4K3FIVJXW6PLVNUK2JA7G3BBJG4SCI3AWYNKHQ444EJXOYH`](https://stellar.expert/explorer/testnet/contract/CAKZ3DDIQ4K3FIVJXW6PLVNUK2JA7G3BBJG4SCI3AWYNKHQ444EJXOYH) | `147b71f42a6c6657…` |

## O admin convida os quatro; eles recebem tBRL de teste (só o admin emite) e entram

| Quem | Chamada | Transação |
|---|---|---|
| admin | `group.invite` | [`8effb56bb2…`](https://stellar.expert/explorer/testnet/tx/8effb56bb2caf571fa9e65bde7970d209653611b65232900b6b701754cc0ea3b) |
| admin | `group.invite` | [`0756727711…`](https://stellar.expert/explorer/testnet/tx/0756727711f094c22bfb261856424c1b46e5a575b133432582b6d49ee9ada73f) |
| admin | `group.invite` | [`41d6b4f4f3…`](https://stellar.expert/explorer/testnet/tx/41d6b4f4f36181317ae3bb9f922d8864bb2cb384ab3959c9c134f4b7bb4994b6) |
| admin | `group.invite` | [`6348452865…`](https://stellar.expert/explorer/testnet/tx/6348452865cba210d99df867178131e16f8be8cf093be3f27f54433edcba7c10) |
| admin | `brl.mint` | [`dd6f8a4d9d…`](https://stellar.expert/explorer/testnet/tx/dd6f8a4d9d249fab13b41a96436fb43df5dcb1d5700b0b7a3287bc28836ec8c2) |
| admin | `brl.mint` | [`1eacf91b56…`](https://stellar.expert/explorer/testnet/tx/1eacf91b56c7d615efebb593351eda0d9be8834b97e4b6a1bcf71448f8d76343) |
| admin | `brl.mint` | [`cd9b369293…`](https://stellar.expert/explorer/testnet/tx/cd9b369293b1c9e7eb5f17db58a511c99a5b8ec03cb14c2123afdf32627de10f) |
| admin | `brl.mint` | [`9e18e2cfb7…`](https://stellar.expert/explorer/testnet/tx/9e18e2cfb79cc95f2d8028524b971d349a0ad92e4dd7cb296ba75e0989cf6a5a) |
| ana | `group.join` | [`6d00904fab…`](https://stellar.expert/explorer/testnet/tx/6d00904fabd751c61e7fdd2b85398eb8a4de1e17f3876201309824a5fc092444) |
| bruno | `group.join` | [`3adfcfea04…`](https://stellar.expert/explorer/testnet/tx/3adfcfea04377ebfd1326375190dc33e230a2fe5181bb7a98f7cfb9ce294930c) |
| carla | `group.join` | [`7b3260a0fd…`](https://stellar.expert/explorer/testnet/tx/7b3260a0fd79c2c99776de268f575dcf2b946dca9a05028c44e931b2ec9cecd4) |
| davi | `group.join` | [`2f190400de…`](https://stellar.expert/explorer/testnet/tx/2f190400deaba8141a6f0650c3b8a15d7ead000da5e7d797397c87e48fd06542) |
| golpe | `group.join` | recusado na simulação: `Error(Contract, #21)` |
| admin | `group.start` | [`5c1b41b21d…`](https://stellar.expert/explorer/testnet/tx/5c1b41b21d1f228f0d096a0ace9ca2a89f10a3c5cb70c4e2b8eb6b9b30c03eff) |

## Parcelas da assembleia 1 (uma assinatura do membro cobre group, vault e brl)

| Quem | Chamada | Transação |
|---|---|---|
| ana | `group.pay` | [`9aec2785e1…`](https://stellar.expert/explorer/testnet/tx/9aec2785e15470977dacc56915fecd38855a78cfae31b420bc79d0a4e829b624) |
| bruno | `group.pay` | [`3113693064…`](https://stellar.expert/explorer/testnet/tx/3113693064a8dde9cc7db2d0dce48cf80f342fbc73613058eaaf76f75a75aa6a) |
| carla | `group.pay` | [`674aca792f…`](https://stellar.expert/explorer/testnet/tx/674aca792f9a32f6693f028bc221770cfeee575ca0f9098a8126410a8707c639) |
| davi | `group.pay` | [`640b24f332…`](https://stellar.expert/explorer/testnet/tx/640b24f3328a357b668b06a444c201e56642aea7c672d2632540f02a268d79f3) |

## Lances (antecipação de parcelas): Bruno 300 tBRL, Carla 200 tBRL

| Quem | Chamada | Transação |
|---|---|---|
| bruno | `group.bid` | [`9bcc70b8ea…`](https://stellar.expert/explorer/testnet/tx/9bcc70b8eaf17401f2b5e88572ed05c8c4dc9b81c7d0cb117a3aebfaacf1c60c) |
| carla | `group.bid` | [`5c7709a352…`](https://stellar.expert/explorer/testnet/tx/5c7709a3524b217fd154de47fcb5ae821ead7a3f769f9aab97b123b3cc8593d0) |

## Assembleia 1

| Quem | Chamada | Transação |
|---|---|---|
| loja | `group.close_assembly` | [`ad3669a653…`](https://stellar.expert/explorer/testnet/tx/ad3669a6533294e3f9c6cbea4137f452286c455956a875caf8eafa84d82096c5) |
| | rodada do drand fixada no fechamento | [34634820](https://api.drand.sh/52db9ba70e0cc0f6eaf7803dd07447a1f5477735fd3f661792ba94600c84e971/public/34634820) |
| | randomness publicado pelo drand | `36346b190dd79fe8ad883f4f44fb6d9e53534f52b9ce1ec4834b66ebccaf47c2` |
| loja | `group.assemble` | [`46187e6b16…`](https://stellar.expert/explorer/testnet/tx/46187e6b16fe258f401b12f7b5bf24d9882f8e1ec7c0ab3a2af57e4f09ec8f3f) |
| bruno | contemplado na assembleia 1 (sorteio) | |
| carla | contemplado na assembleia 1 (lance, antecipou 200 tBRL) | |

## Lance que não venceu fica no cofre até quem o deu retirar

| Quem | Chamada | Transação |
|---|---|---|
| bruno | `group.withdraw_bid` | [`741b51d067…`](https://stellar.expert/explorer/testnet/tx/741b51d067e74440ef2cb8c4e18b1f97f6d4c7df4bcfe89d0830ece818406136) |
| bruno | retirou o lance que não venceu: 300 tBRL | |

## Compra com a carta: na loja credenciada paga; fora do cadastro, recusada

| Quem | Chamada | Transação |
|---|---|---|
| bruno | `credit.redeem` | recusado na simulação: `Error(Contract, #6)` |
| bruno | `credit.redeem` | [`63f56d6b5d…`](https://stellar.expert/explorer/testnet/tx/63f56d6b5de508429348c3e103849eb729029d6c6ce2a5058a519100b58b077f) |

## Parcelas da assembleia 2 (quem venceu por lance já antecipou a parte do fundo comum)

| Quem | Chamada | Transação |
|---|---|---|
| ana | `group.pay` | [`f253287899…`](https://stellar.expert/explorer/testnet/tx/f25328789975f3b0c22ecab5b0103248cfdcd71a18f66f9ddf7bb347d1a61c94) |
| bruno | `group.pay` | [`1945e595c9…`](https://stellar.expert/explorer/testnet/tx/1945e595c97d34d3e164cb67cfa170ca8945d83443bcc4816cd9787a57cbafbe) |
| carla | `group.pay` | [`71a7a147ea…`](https://stellar.expert/explorer/testnet/tx/71a7a147ea658a2ad29e2265b23805a82045c06a55418561a7509fff2e6fcc06) |
| davi | `group.pay` | [`c987d6a98d…`](https://stellar.expert/explorer/testnet/tx/c987d6a98db193813ec2aeca023b20c26d8a22e991cad5b0b1ecfa9f46ba7f15) |

## Assembleia 2

| Quem | Chamada | Transação |
|---|---|---|
| loja | `group.close_assembly` | [`3fe1de5da5…`](https://stellar.expert/explorer/testnet/tx/3fe1de5da5c5baf1cc510b1bdd87bfeb64a547c40714d43824b05979864021be) |
| | rodada do drand fixada no fechamento | [34634896](https://api.drand.sh/52db9ba70e0cc0f6eaf7803dd07447a1f5477735fd3f661792ba94600c84e971/public/34634896) |
| | randomness publicado pelo drand | `fba65c13e7258ae4d49d046a5a0d9c60dafc21811b4c45c7dd93ae519de6b136` |
| loja | `group.assemble` | [`43f7861df4…`](https://stellar.expert/explorer/testnet/tx/43f7861df4541ae9cc89d789b0c75e79e7f675b93b0c7ecec41e3bd8ca16ec1d) |
| ana | contemplado na assembleia 2 (sorteio) | |
| bruno | contemplado na assembleia 1 (sorteio) | |
| carla | contemplado na assembleia 1 (lance, antecipou 200 tBRL) | |
| davi | contemplado na assembleia 2 (sorteio) | |

## Fim do grupo: {"assembly":2,"closed_at":1796708024,"deadline":1796708244,"phase":"Finished"}

| Quem | Chamada | Transação |
|---|---|---|
| ana | `credit.redeem` | [`802ff1e64c…`](https://stellar.expert/explorer/testnet/tx/802ff1e64c1d59394a2616894626e6957885e8a559f3db54b2ff4634bc75935c) |
| carla | `credit.redeem` | [`f71a0ef2ed…`](https://stellar.expert/explorer/testnet/tx/f71a0ef2ed3875bbb755e8e3d716d7d7bf50732d9a312800abd844770eccb3ca) |

## Carência: depois da última assembleia, um período para parcelas atrasadas

| Quem | Chamada | Transação |
|---|---|---|
| loja | `group.settle` | recusado na simulação: `Error(Contract, #14)` |
| davi | `group.cash_out_letter` | recusado na simulação: `Error(Contract, #14)` |

## Carta não usada vira dinheiro (art. 31): davi pagou tudo e pede o saldo da carta

| Quem | Chamada | Transação |
|---|---|---|
| davi | `group.cash_out_letter` | [`65d4003bfd…`](https://stellar.expert/explorer/testnet/tx/65d4003bfd38c9fae1bfc270cb538f2e774101b7af1a083eba6399b3ca558748) |
| davi | saldo da carta em dinheiro: 1000 tBRL | |

## Acerto final (art. 32): fundo de reserva e sobra do fundo comum, em partes iguais entre quem pagou tudo. Qualquer um fecha o acerto e pede o resgate; o dinheiro vai ao membro.

| Quem | Chamada | Transação |
|---|---|---|
| | a dividir no acerto: 80 tBRL | |
| loja | `group.settle` | [`5cdf20ff51…`](https://stellar.expert/explorer/testnet/tx/5cdf20ff51abc20dbc4891a6a8bca0a535fda88eab2a0e7deba5041ae36e6dcf) |
| | parte de cada um: 20 tBRL | |
| loja | `group.claim_share` | [`9090161327…`](https://stellar.expert/explorer/testnet/tx/9090161327aab5af434ea38d07968770b9ca6177a06f2ab0fdd83ac46dcc688f) |
| loja | `group.claim_share` | [`ee179b96c2…`](https://stellar.expert/explorer/testnet/tx/ee179b96c26cca5f0e646dd0d8944731b86282974b371f47e8258a8e7de8fcba) |
| loja | `group.claim_share` | [`4a361a22fa…`](https://stellar.expert/explorer/testnet/tx/4a361a22fa0d89b13671d5dcee623c9c67a0b037ff6767c6cf26ab2b48f30f20) |
| loja | `group.claim_share` | [`dc9f6af31c…`](https://stellar.expert/explorer/testnet/tx/dc9f6af31c8bb2b38ad8b32af1ac42e84fdcc4a05c9da50c69f956f3b3ac5ea2) |
| loja | `group.claim_share` | recusado na simulação: `Error(Contract, #26)` |

Códigos de erro: `#21` é `NotInvited` (só entra quem o admin convidou); `#6` é `NotAccredited` (loja fora do cadastro); `#14` é `TooEarly` (o acerto e o saldo da carta em dinheiro só depois da carência); `#26` é `AlreadyClaimed` (cada parte da sobra é paga uma vez).
