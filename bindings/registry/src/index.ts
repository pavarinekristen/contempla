import "./caatinga-polyfills.js";
export { Client } from "./client.js";
export * from "./types.js";

export const networks = {
  testnet: {
    networkPassphrase: "Test SDF Network ; September 2015",
    contractId: "CCVOKW2G2CHNN2ISIX7QJUXDEQPE3TSZHFQUR7L2CZFKSCOSYHWBELYB",
  },
} as const;