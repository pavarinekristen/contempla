# Código de terceiros

| O quê | De onde | Licença | Onde está aqui |
|---|---|---|---|
| Contrato de token SEP-41 (admin, allowance, balance, metadata, storage_types e a base do contract.rs) | [stellar/soroban-examples](https://github.com/stellar/soroban-examples/tree/9888e06b9a/token), pasta `token`, commit `9888e06b9a` (versão para o soroban-sdk 27) | Apache-2.0 | `contracts/brl/src/`. Mudanças: construtor só com o admin, nome, símbolo e casas decimais fixos, sem troca de admin, testes próprios. Cada arquivo traz a origem no cabeçalho. |
