import { defineConfig } from "@caatinga/core";

// Grafo do Contempla. A ordem de implantação sai do dependsOn: brl, registry e beacon
// primeiro; o vault recebe o brl; a carta recebe o vault e o cadastro; o grupo recebe
// brl, vault e carta. As ligações que fecham ciclos (o vault precisa conhecer o grupo e a
// carta, que nascem depois dele) ou que podem mudar (o sorteador do grupo) ficam nos
// passos do `ctg wire` (postDeploy), que rodam depois do deploy e de novo a cada
// `ctg wire`: por isso todo setter aceita o mesmo valor de novo sem erro.

// Valores em tBRL com 7 casas: 1.000 tBRL = 10_000_000_000.
const CARTA = 10_000_000_000; // valor da carta de crédito
const PARCELA = 5_000_000_000; // parte do fundo comum em cada parcela

// Endereços de contrato do grafo nos passos de wire e nas leituras. Sem escape, o Caatinga
// 3.14.1 trata um "C..." como apelido de identidade e falha (issue #356); o contorno é uma
// barra invertida na frente, que a resolução de apelidos tira. Os passos que gravam
// (postDeploy) passam por essa resolução uma vez, mas as leituras (postDeployRead e smoke)
// passam duas vezes (no passo e de novo no `ctg read`), e cada passagem tira uma barra.
// Por isso: uma barra para gravar, duas para ler. Ver FRICTION_LOG.md.
const contractId = (name: string) => "${contracts." + name + ".contractId}";
const forInvoke = (text: string) => "\\" + text;
const forRead = (text: string) => "\\\\" + text;

// A loja credenciada: a identidade `loja` desta máquina ou, no CI (sem essa identidade), o
// endereço em CONTEMPLA_LOJA.
const LOJA = process.env.CONTEMPLA_LOJA ?? "loja";

const wasm = (name: string) => `./target/wasm32v1-none/release/${name}.wasm`;

// Uma leitura para cada ligação do grafo, as do construtor e as do wire: se uma dependência
// for reimplantada (um cofre ou cadastro novo) e o resto continuar apontando para a antiga, o
// smoke fica vermelho. O group.is_wired também confere que o cofre tem a mesma moeda e o
// mesmo valor de carta do grupo.
const reads = [
  { contract: "vault", method: "is_wired", args: { group: forRead(contractId("group")), credit: forRead(contractId("credit")) }, expect: "true" },
  { contract: "credit", method: "is_wired", args: { group: forRead(contractId("group")) }, expect: "true" },
  { contract: "credit", method: "is_linked", args: { vault: forRead(contractId("vault")), registry: forRead(contractId("registry")) }, expect: "true" },
  {
    contract: "group",
    method: "is_wired",
    args: { token: forRead(contractId("brl")), vault: forRead(contractId("vault")), credit: forRead(contractId("credit")) },
    expect: "true",
  },
  { contract: "group", method: "is_beacon", args: { beacon: forRead(contractId("beacon")) }, expect: "true" },
  { contract: "registry", method: "is_accredited", args: { store: LOJA }, expect: "true" },
];

export default defineConfig({
  project: "contempla",
  defaultNetwork: "testnet",
  contracts: {
    brl: { path: "./contracts/brl", wasm: wasm("brl"), deployArgs: { admin: "${source.address}" } },
    registry: { path: "./contracts/registry", wasm: wasm("registry"), deployArgs: { admin: "${source.address}" } },
    beacon: { path: "./contracts/beacon", wasm: wasm("beacon"), buildFeatures: ["--features", "v2"] },
    vault: {
      path: "./contracts/vault",
      wasm: wasm("vault"),
      dependsOn: ["brl"],
      deployArgs: { admin: "${source.address}", token: "${contracts.brl.contractId}", credit_value: CARTA },
    },
    credit: {
      path: "./contracts/credit",
      wasm: wasm("credit"),
      dependsOn: ["registry", "vault"],
      deployArgs: {
        admin: "${source.address}",
        vault: "${contracts.vault.contractId}",
        registry: "${contracts.registry.contractId}",
      },
    },
    group: {
      path: "./contracts/group",
      wasm: wasm("group"),
      buildFeatures: ["--features", "v2"],
      dependsOn: ["brl", "vault", "credit", "beacon"],
      deployArgs: {
        admin: "${source.address}",
        token: "${contracts.brl.contractId}",
        vault: "${contracts.vault.contractId}",
        credit: "${contracts.credit.contractId}",
        credit_value: CARTA,
        installment: PARCELA,
        fee_bps: 1000,
        reserve_bps: 200,
        max_members: 4,
        assemblies: 2,
        period_secs: 180,
      },
    },
  },
  // Bindings TypeScript de cada contrato, gerados a cada deploy: o `ctg status --strict`
  // confere que estão em dia com o que está implantado.
  frontend: { bindingsOutput: "./bindings" },
  postDeploy: [
    { contract: "vault", method: "set_authorities", args: { group: forInvoke(contractId("group")), credit: forInvoke(contractId("credit")) } },
    { contract: "credit", method: "set_group", args: { group: forInvoke(contractId("group")) } },
    { contract: "group", method: "set_beacon", args: { beacon: forInvoke(contractId("beacon")) } },
    { contract: "registry", method: "accredit", args: { store: LOJA, category: forInvoke("veiculo") } },
  ],
  postDeployRead: reads,
  smoke: {
    useFreshSymbol: false,
    reads: [
      ...reads,
      { contract: "brl", method: "symbol", expect: { matcher: "contains", value: "tBRL" } },
      { contract: "beacon", method: "version", expect: "2" },
      { contract: "group", method: "version", expect: "2" },
    ],
  },
  networks: {
    testnet: {
      rpcUrl: "https://soroban-testnet.stellar.org",
      networkPassphrase: "Test SDF Network ; September 2015",
    },
    mainnet: {
      rpcUrl: "https://mainnet.sorobanrpc.com",
      networkPassphrase: "Public Global Stellar Network ; September 2015",
    },
  },
});
