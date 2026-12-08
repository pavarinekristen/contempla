# Transações da demonstração na testnet

Geradas pelo `bash scripts/demo.sh` em 2026-12-08T01:32:08Z (UTC), rodado no bash 3.2.57(2)-release (a versão do macOS), só com `ctg invoke` e `ctg read`, no grafo abaixo (o da tag `v2.0.0`). Saída completa em [`evidencias/demo/demo.log`](evidencias/demo/demo.log). Cada linha leva à transação no stellar.expert.

## O grafo

| Contrato | Endereço | Hash do WASM |
|---|---|---|
| `brl` | [`CBTP2TAPOV4X6BYRUCAQSPTZCLRYINFF3DFZSST2UT2ZIXZYHC45AGEC`](https://stellar.expert/explorer/testnet/contract/CBTP2TAPOV4X6BYRUCAQSPTZCLRYINFF3DFZSST2UT2ZIXZYHC45AGEC) | `5b3a8b4fb0ac5670…` |
| `registry` | [`CBO4CDSSVD6ASKXUFSIO5ZHUFMZWXG3JOI6N5HYCSFCQRLEMKHBVIYLF`](https://stellar.expert/explorer/testnet/contract/CBO4CDSSVD6ASKXUFSIO5ZHUFMZWXG3JOI6N5HYCSFCQRLEMKHBVIYLF) | `9c30dfc43c7c2667…` |
| `beacon` | [`CC2FZXQ3MWSCMO7F4OYG7RSJ5RTP5DDCGFT2KP5JILIDGQ4KTEO645WS`](https://stellar.expert/explorer/testnet/contract/CC2FZXQ3MWSCMO7F4OYG7RSJ5RTP5DDCGFT2KP5JILIDGQ4KTEO645WS) | `66bb8464eb58dc3f…` |
| `vault` | [`CAU6D37HPG6YQMHVQQOCNYUC7W23UMKFVPKTKEMQDMMYMFA57IDB77SR`](https://stellar.expert/explorer/testnet/contract/CAU6D37HPG6YQMHVQQOCNYUC7W23UMKFVPKTKEMQDMMYMFA57IDB77SR) | `2352f71c67fecfa9…` |
| `credit` | [`CC37ML4JRXEVKOBEVVZ267RYIHWO7NHAUWIN44KVN7AHVCPHZJJY7Y36`](https://stellar.expert/explorer/testnet/contract/CC37ML4JRXEVKOBEVVZ267RYIHWO7NHAUWIN44KVN7AHVCPHZJJY7Y36) | `c36eb0ebec541509…` |
| `group` | [`CC35V2E42XERMWQIGAIPJGIU3CQQ2OT3QY53M7DS47BACD4QVKWNX4XT`](https://stellar.expert/explorer/testnet/contract/CC35V2E42XERMWQIGAIPJGIU3CQQ2OT3QY53M7DS47BACD4QVKWNX4XT) | `c00def9006583d97…` |

## O admin convida os quatro; eles recebem tBRL de teste (só o admin emite) e entram

| Quem | Chamada | Transação |
|---|---|---|
| admin | `group.invite` | [`b1c8869095…`](https://stellar.expert/explorer/testnet/tx/b1c886909502adf1827e5d6f0ba0e14ad3f67b654d478e439b2616bf8926f258) |
| admin | `group.invite` | [`10233fb77d…`](https://stellar.expert/explorer/testnet/tx/10233fb77dbd0ec4e5431cafb1d87e8384a25c99fe4a68f43add9ec6ae6a2a95) |
| admin | `group.invite` | [`14b59f55e1…`](https://stellar.expert/explorer/testnet/tx/14b59f55e1b7e4141cabe46ea38420a777c22fdd0cd413eb3c0e73c43ead868c) |
| admin | `group.invite` | [`565d53e702…`](https://stellar.expert/explorer/testnet/tx/565d53e70294dca73f5990d28bf4aedcb59ba83364014053067c645c9d459f9f) |
| admin | `brl.mint` | [`04de059bd9…`](https://stellar.expert/explorer/testnet/tx/04de059bd9fe0c13767045140b7f0ea7494a3824c48dfacbcde34b5c040db4ab) |
| admin | `brl.mint` | [`e6d6c3c508…`](https://stellar.expert/explorer/testnet/tx/e6d6c3c508a494abad15ca0b6fe49f3d89de85dba5d8f11c57a0d08d70056dbe) |
| admin | `brl.mint` | [`142efc1736…`](https://stellar.expert/explorer/testnet/tx/142efc1736d1f7bc27ed0e078e20eace88c3a08319bacda4eef3bf9922d28b57) |
| admin | `brl.mint` | [`5438e21e6f…`](https://stellar.expert/explorer/testnet/tx/5438e21e6ffe4d77fad2f450db94de705675d01c28b3a7d95657776976ed9f4c) |
| ana | `group.join` | [`4265b1a0bd…`](https://stellar.expert/explorer/testnet/tx/4265b1a0bdf45d1b7457ce90292452ad1dfe322566222258a1ebcb04c0b15b55) |
| bruno | `group.join` | [`10e104b61d…`](https://stellar.expert/explorer/testnet/tx/10e104b61d325062531213059b16d7242a957569ea2b56a3fef4b5469b76a50f) |
| carla | `group.join` | [`eb5576fda7…`](https://stellar.expert/explorer/testnet/tx/eb5576fda7ed1b105b32afdef91d003c3f6b4748253964b893ebbf46508c7c10) |
| davi | `group.join` | [`a76d094e9b…`](https://stellar.expert/explorer/testnet/tx/a76d094e9bb2fc895855e38426a02455ac5a5ae2398d09167e4480e7e4b663cd) |
| golpe | `group.join` | recusado na simulação: `Error(Contract, #21)` |
| admin | `group.start` | [`e0e5e6c267…`](https://stellar.expert/explorer/testnet/tx/e0e5e6c26726db13fe5bcce6a2fc0243aec45dec09da34090812702ba286e281) |

## Parcelas da assembleia 1 (uma assinatura do membro cobre group, vault e brl)

| Quem | Chamada | Transação |
|---|---|---|
| ana | `group.pay` | [`733a2c16aa…`](https://stellar.expert/explorer/testnet/tx/733a2c16aa0851fb0048a5bb88939fe7105351f01dbb02ab15092e34c0224e35) |
| bruno | `group.pay` | [`e5131fe4a8…`](https://stellar.expert/explorer/testnet/tx/e5131fe4a88416885972eaaa5e530db55774edf9b0f92135ac9b0c2d4d331f22) |
| carla | `group.pay` | [`71407bf666…`](https://stellar.expert/explorer/testnet/tx/71407bf666e178d1f2b7b4c0cbdf5570b6282dcd2829c6f7238a064d0e2e9734) |
| davi | `group.pay` | [`3183648994…`](https://stellar.expert/explorer/testnet/tx/31836489940f986b4f82ee9f5fa2e92685547e2bec44623b030fd965b9defc31) |

## Lances (antecipação de parcelas): Bruno 300 tBRL, Carla 200 tBRL

| Quem | Chamada | Transação |
|---|---|---|
| bruno | `group.bid` | [`96cdb4de08…`](https://stellar.expert/explorer/testnet/tx/96cdb4de08232638a6e6b82e72252ee0be810c82d75fd574287c85ee8bef8674) |
| carla | `group.bid` | [`a330d8ed4b…`](https://stellar.expert/explorer/testnet/tx/a330d8ed4b7e759d1f19f2ebcdf488488a3db3b6b3713fef4ded05301f55c6e6) |

## Assembleia 1

| Quem | Chamada | Transação |
|---|---|---|
| loja | `group.close_assembly` | [`5ef5b2a7a5…`](https://stellar.expert/explorer/testnet/tx/5ef5b2a7a563ee3b76879b83fa36c269b1f83f1111457ae30db5159a8c2a9dd2) |
| | rodada do drand fixada no fechamento | [34630156](https://api.drand.sh/52db9ba70e0cc0f6eaf7803dd07447a1f5477735fd3f661792ba94600c84e971/public/34630156) |
| | randomness publicado pelo drand | `4162c13b77324dd9ceea3e7ac137fae44e6d2e5f56cdab37c96e4e8ecd078098` |
| loja | `group.assemble` | [`e4080047e8…`](https://stellar.expert/explorer/testnet/tx/e4080047e8c09232ad2851491b09d475fd55ee44e63700e6934db9e7ba807392) |
| bruno | contemplado na assembleia 1 (lance, antecipou 300 tBRL) | |
| carla | contemplado na assembleia 1 (sorteio) | |

## Lance que não venceu fica no cofre até quem o deu retirar

| Quem | Chamada | Transação |
|---|---|---|
| carla | `group.withdraw_bid` | [`a4aac65c86…`](https://stellar.expert/explorer/testnet/tx/a4aac65c86fb2c0956287dbab9c32e811bee4fd5c92ea6f7a704f5e79bc3fffe) |
| carla | retirou o lance que não venceu: 200 tBRL | |

## Compra com a carta: na loja credenciada paga; fora do cadastro, recusada

| Quem | Chamada | Transação |
|---|---|---|
| bruno | `credit.redeem` | recusado na simulação: `Error(Contract, #6)` |
| bruno | `credit.redeem` | [`4dda870a18…`](https://stellar.expert/explorer/testnet/tx/4dda870a18a1f3cc9f4ba6993572087563dd899cb15b1769f12710974134ff9f) |

## Parcelas da assembleia 2 (quem venceu por lance já antecipou a parte do fundo comum)

| Quem | Chamada | Transação |
|---|---|---|
| ana | `group.pay` | [`7b19aaaf37…`](https://stellar.expert/explorer/testnet/tx/7b19aaaf370f8eb0bbea0c0c3bb1f05128915525f23036f59d9df59d19e0cd23) |
| bruno | `group.pay` | [`8b94dedc5b…`](https://stellar.expert/explorer/testnet/tx/8b94dedc5be1aaebf7f4294985068379fd139d1c2ab8afba177f46360832fff0) |
| carla | `group.pay` | [`dff54bc007…`](https://stellar.expert/explorer/testnet/tx/dff54bc00766e9b04cc500699640af280018c470d1cd66e3ee41bd9238a94e26) |
| davi | `group.pay` | [`775a6020ec…`](https://stellar.expert/explorer/testnet/tx/775a6020ecebf1020a0708723cca36906befc08de3d2f10771d7ce319e6c845b) |

## Assembleia 2

| Quem | Chamada | Transação |
|---|---|---|
| loja | `group.close_assembly` | [`157e674fc9…`](https://stellar.expert/explorer/testnet/tx/157e674fc99dfd50411af156135fd5bf3189f97da5022b6b6fb09f96f2cdd002) |
| | rodada do drand fixada no fechamento | [34630233](https://api.drand.sh/52db9ba70e0cc0f6eaf7803dd07447a1f5477735fd3f661792ba94600c84e971/public/34630233) |
| | randomness publicado pelo drand | `a9ef6cc55d6036630219ce19e83fef3ce0c95cc1ab27c76bbe5ec388a4d2319f` |
| loja | `group.assemble` | [`1bbb2a55f6…`](https://stellar.expert/explorer/testnet/tx/1bbb2a55f6ccaef090940522357af3b85705dea0489d48a98936fca60ed3501f) |
| ana | contemplado na assembleia 2 (sorteio) | |
| bruno | contemplado na assembleia 1 (lance, antecipou 300 tBRL) | |
| carla | contemplado na assembleia 1 (sorteio) | |
| davi | contemplado na assembleia 2 (sorteio) | |

## Fim do grupo: {"assembly":2,"closed_at":1796694034,"deadline":1796694024,"phase":"Finished"}

| Quem | Chamada | Transação |
|---|---|---|
| ana | `credit.redeem` | [`bc7ba346d1…`](https://stellar.expert/explorer/testnet/tx/bc7ba346d1dae7546e4753fb1fcef66965b8af5068245e999a188520feefa300) |
| carla | `credit.redeem` | [`d3da3d74f2…`](https://stellar.expert/explorer/testnet/tx/d3da3d74f2cb413222640661ea048c4cbe420db7c1b8b3a5c639fd5f1f4aa05e) |
| davi | `credit.redeem` | [`6b5fca0dde…`](https://stellar.expert/explorer/testnet/tx/6b5fca0dde305a22e453e27fc5e50805551c084386964feb9e1724181a3440c4) |

## Acerto final (art. 32): fundo de reserva e sobra do fundo comum, em partes iguais entre quem pagou tudo. Qualquer um fecha o acerto e pede o resgate; o dinheiro vai ao membro.

| Quem | Chamada | Transação |
|---|---|---|
| | a dividir no acerto: 80 tBRL | |
| loja | `group.settle` | [`02ff4572c5…`](https://stellar.expert/explorer/testnet/tx/02ff4572c52f181aa82bb08762cb14e799f30b9e8f538cc9481f893d5262bd1c) |
| | parte de cada um: 20 tBRL | |
| loja | `group.claim_share` | [`670c1dcbbe…`](https://stellar.expert/explorer/testnet/tx/670c1dcbbe533ea882d603da6eac9657f02d4aea9fc7432e12a1fb63adaab0c6) |
| loja | `group.claim_share` | [`b8cd2a685a…`](https://stellar.expert/explorer/testnet/tx/b8cd2a685ae62ed863cdd4cde6ff8758b683a73a712cb8d30cb64e8458ce6dc7) |
| loja | `group.claim_share` | [`b118d6a800…`](https://stellar.expert/explorer/testnet/tx/b118d6a800b1638b7701c98092019951eba64e89ac18235b13fec22e9ba60b7e) |
| loja | `group.claim_share` | [`3105b579a8…`](https://stellar.expert/explorer/testnet/tx/3105b579a80e032b5898fc208b912129f459df2b29c263ee4a42801b5152ecc2) |
| loja | `group.claim_share` | recusado na simulação: `Error(Contract, #26)` |

Códigos de erro: `#21` é `NotInvited` (só entra quem o admin convidou); `#6` é `NotAccredited` (loja fora do cadastro); `#26` é `AlreadyClaimed` (cada parte da sobra é paga uma vez).
