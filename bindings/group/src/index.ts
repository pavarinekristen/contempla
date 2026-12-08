import "./caatinga-polyfills.js";
export { Client } from "./client.js";
export * from "./types.js";

export const networks = {
  testnet: {
    networkPassphrase: "Test SDF Network ; September 2015",
    contractId: "CC35V2E42XERMWQIGAIPJGIU3CQQ2OT3QY53M7DS47BACD4QVKWNX4XT",
  },
} as const;