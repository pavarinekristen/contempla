# Transações da demonstração na testnet

Geradas pelo `bash scripts/demo.sh` em 7/12/2026 (saída completa em [`evidencias/demo/demo.log`](evidencias/demo/demo.log)), só com `ctg invoke` e `ctg read`, no grafo abaixo. Cada linha leva à transação no stellar.expert.

## O grafo

| Contrato | Endereço | Hash do WASM |
|---|---|---|
| `brl` | [`CAEGKRF3BKFKZBCZGTSFHMOEKRQTLXEXZMX2K63GVI2OZ6MCOTITOCMB`](https://stellar.expert/explorer/testnet/contract/CAEGKRF3BKFKZBCZGTSFHMOEKRQTLXEXZMX2K63GVI2OZ6MCOTITOCMB) | `5b3a8b4fb0ac5670…` |
| `registry` | [`CCVOKW2G2CHNN2ISIX7QJUXDEQPE3TSZHFQUR7L2CZFKSCOSYHWBELYB`](https://stellar.expert/explorer/testnet/contract/CCVOKW2G2CHNN2ISIX7QJUXDEQPE3TSZHFQUR7L2CZFKSCOSYHWBELYB) | `9c30dfc43c7c2667…` |
| `beacon` | [`CDMFATIOBBPRBNDLSBBSIPNNIHXE3PFBQ7W6CCQ47T3PNCZJTTFPCIP5`](https://stellar.expert/explorer/testnet/contract/CDMFATIOBBPRBNDLSBBSIPNNIHXE3PFBQ7W6CCQ47T3PNCZJTTFPCIP5) | `66bb8464eb58dc3f…` |
| `vault` | [`CATOKAGW3XB4PK4H7NJQH4AVF56PYXOK34LKNPUMMXHOTN2JUWRWV5YP`](https://stellar.expert/explorer/testnet/contract/CATOKAGW3XB4PK4H7NJQH4AVF56PYXOK34LKNPUMMXHOTN2JUWRWV5YP) | `73732b3b8c0c885c…` |
| `credit` | [`CDJAGVCGESDSLQSWMQ5NVNJ4K66VQCJGKIBY6H7VEOS6WD5FQTDK2UVI`](https://stellar.expert/explorer/testnet/contract/CDJAGVCGESDSLQSWMQ5NVNJ4K66VQCJGKIBY6H7VEOS6WD5FQTDK2UVI) | `af2284fab7953f91…` |
| `group` | [`CDYTW4TR3YO435LU3R2FIVKKY6UCTSHJ2BJP6QLEGDP5TY7PCXJKBNRA`](https://stellar.expert/explorer/testnet/contract/CDYTW4TR3YO435LU3R2FIVKKY6UCTSHJ2BJP6QLEGDP5TY7PCXJKBNRA) | `16b428df2b0d6a18…` |

## Membros recebem tBRL de teste (só o admin emite) e entram no grupo

| Quem | Chamada | Transação |
|---|---|---|
| admin | `brl.mint` | [`f11145020a…`](https://stellar.expert/explorer/testnet/tx/f11145020a99a352eebaa6d8f944bc2dae783b2aee3b3f1251f2309651ea99e1) |
| admin | `brl.mint` | [`8d31dad0cd…`](https://stellar.expert/explorer/testnet/tx/8d31dad0cd166710f9b3e74ca93eac44a598f0a65ee2a5d59c9f96be1534607b) |
| admin | `brl.mint` | [`f29efb71ba…`](https://stellar.expert/explorer/testnet/tx/f29efb71ba134fe86a28a2e43529505074354539659023a705020606aea7a7a6) |
| admin | `brl.mint` | [`cf358536c0…`](https://stellar.expert/explorer/testnet/tx/cf358536c03f026536b69ab64b73abb8ff5c68f699bff3842e27222c508c5533) |
| ana | `group.join` | [`027db4f000…`](https://stellar.expert/explorer/testnet/tx/027db4f000ac6c5fbacd6f10cce7a47bb31f4ac5253e6b6e3600897e72a89f74) |
| bruno | `group.join` | [`8f18e78164…`](https://stellar.expert/explorer/testnet/tx/8f18e78164e7f71248ac9cd497725a5f54967832678f79d67cc49c0d92a61fd1) |
| carla | `group.join` | [`0d3ec5273f…`](https://stellar.expert/explorer/testnet/tx/0d3ec5273fa8c8101b0ac19fb68c109a4114971aa9ef459b715b04c8a4d72101) |
| davi | `group.join` | [`ecb771eb60…`](https://stellar.expert/explorer/testnet/tx/ecb771eb60f01db3f268a0edc3815306d9200009fb452828db4f8796343edb98) |
| golpe | `group.join` | recusado na simulação: `Error(Contract, #4)` |
| admin | `group.start` | [`05d73739cd…`](https://stellar.expert/explorer/testnet/tx/05d73739cd0a6b3fcdde79661d952c03aefe0405334b46df146e1376bc2ec10b) |

## Parcelas da assembleia 1 (uma assinatura do membro cobre group, vault e brl)

| Quem | Chamada | Transação |
|---|---|---|
| ana | `group.pay` | [`e36dd18701…`](https://stellar.expert/explorer/testnet/tx/e36dd18701a08af968d1b4dae7adfa2f58e871667bbedd6baa849b9010363da2) |
| bruno | `group.pay` | [`ef5bb07375…`](https://stellar.expert/explorer/testnet/tx/ef5bb073751d30a4adb76a33520af61f51d0502d7a76b0698bcd7187e27c6335) |
| carla | `group.pay` | [`ea32d5a09d…`](https://stellar.expert/explorer/testnet/tx/ea32d5a09d9706219089df82aa571fd4678743b197b42afb686c1a6e189107ab) |
| davi | `group.pay` | [`ee08897eee…`](https://stellar.expert/explorer/testnet/tx/ee08897eee7121c76425f9b52596dfab39d87e63397458ded2c0e9a10a713240) |

## Lances (antecipação de parcelas): Bruno 300 tBRL, Carla 200 tBRL

| Quem | Chamada | Transação |
|---|---|---|
| bruno | `group.bid` | [`cac0752552…`](https://stellar.expert/explorer/testnet/tx/cac07525524ad610ad0a6d7c0dce03e5166f5cceea9d4cde46cdd3513b9aeae2) |
| carla | `group.bid` | [`44ae7e7c84…`](https://stellar.expert/explorer/testnet/tx/44ae7e7c840e5282d011b2911cd775caee15a0d9de8add5cc636fa99252915e2) |

## Assembleia 1

| Quem | Chamada | Transação |
|---|---|---|
| loja | `group.close_assembly` | [`c8160ab516…`](https://stellar.expert/explorer/testnet/tx/c8160ab51667c90852ae9ef5d9bc763df4e5c6b02d19a8fe592f821e096089fb) |
| | rodada do drand fixada no fechamento | [34624108](https://api.drand.sh/52db9ba70e0cc0f6eaf7803dd07447a1f5477735fd3f661792ba94600c84e971/public/34624108) |
| | randomness publicado pelo drand | `cca629f233cee8ecccc9497262136d8c30d2ba8ed5dcd8700aac238c58c42f03` |
| loja | `group.assemble` | [`44418a48f6…`](https://stellar.expert/explorer/testnet/tx/44418a48f6e51afdd8a32600f6ddc659c3551b84313f4d64248e16047da73f8c) |
| bruno | contemplado na assembleia 1 (lance, antecipou 300 tBRL) | |
| davi | contemplado na assembleia 1 (sorteio) | |

## Compra com a carta: na loja credenciada paga; fora do cadastro, recusada

| Quem | Chamada | Transação |
|---|---|---|
| bruno | `credit.redeem` | recusado na simulação: `Error(Contract, #6)` |
| bruno | `credit.redeem` | [`bef5d66cb2…`](https://stellar.expert/explorer/testnet/tx/bef5d66cb251baaa9c834bf0cdaffae9f37f579bf31d008936eda917475d09f8) |

## Parcelas da assembleia 2 (quem venceu por lance já antecipou a parte do fundo comum)

| Quem | Chamada | Transação |
|---|---|---|
| ana | `group.pay` | [`d8cf510a75…`](https://stellar.expert/explorer/testnet/tx/d8cf510a7582e5fe2884b761498c995b283ec38d0513ab34354d439210227d55) |
| bruno | `group.pay` | [`5dc6266edb…`](https://stellar.expert/explorer/testnet/tx/5dc6266edbc957a78a98f83a242615283dd9a5006765e9522ec1150c5d5b7298) |
| carla | `group.pay` | [`49c3fe9089…`](https://stellar.expert/explorer/testnet/tx/49c3fe9089938e3c9b91c49c94eef0f46d04d3717a272cf77c1f66b93fb1982e) |
| davi | `group.pay` | [`814b29c15c…`](https://stellar.expert/explorer/testnet/tx/814b29c15c41486cefeb8b2d67abbfc470cfea063403d9f9c8422ac53ac9f150) |

## Assembleia 2

| Quem | Chamada | Transação |
|---|---|---|
| loja | `group.close_assembly` | [`134c46d603…`](https://stellar.expert/explorer/testnet/tx/134c46d60303da0ae75c3763a84b9165f22049669212561b5a0d8a1c7e5f7a60) |
| | rodada do drand fixada no fechamento | [34624185](https://api.drand.sh/52db9ba70e0cc0f6eaf7803dd07447a1f5477735fd3f661792ba94600c84e971/public/34624185) |
| | randomness publicado pelo drand | `566a3974c5ab78997afc4188e8395d31408e87429f40fd2cf9798a1fd624f8d7` |
| loja | `group.assemble` | [`f1e0a42d91…`](https://stellar.expert/explorer/testnet/tx/f1e0a42d91291a4b60440fc22bcadb43ca7de199e4eb56b7a6401fc149af1d8b) |
| ana | contemplado na assembleia 2 (sorteio) | |
| bruno | contemplado na assembleia 1 (lance, antecipou 300 tBRL) | |
| carla | contemplado na assembleia 2 (sorteio) | |
| davi | contemplado na assembleia 1 (sorteio) | |

## Fim do grupo: {"assembly":2,"deadline":1796675879,"phase":"Finished"}

| Quem | Chamada | Transação |
|---|---|---|
| ana | `credit.redeem` | [`045eab8675…`](https://stellar.expert/explorer/testnet/tx/045eab86756066e649f0c814e3fccb425867ae65d39d3d472d12397c1e3336b4) |
| carla | `credit.redeem` | [`ca9d5a270f…`](https://stellar.expert/explorer/testnet/tx/ca9d5a270f9999644027f03b3dbe64565d10a2d05fe22dccf86c832ad9bd29c2) |
| davi | `credit.redeem` | [`fe56702591…`](https://stellar.expert/explorer/testnet/tx/fe567025914081c20a0ba7b169e5f65591b29c24468d1e27f0cc20ce9db07462) |

Códigos de erro: `#4` é `GroupFull` (o grupo já tem as 4 cotas); `#6` é `NotAccredited` (loja fora do cadastro).
