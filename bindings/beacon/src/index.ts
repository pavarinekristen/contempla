import "./caatinga-polyfills.js";
export { Client } from "./client.js";
export * from "./types.js";

export const networks = {
  testnet: {
    networkPassphrase: "Test SDF Network ; September 2015",
    contractId: "CCNDNRRV2TCU5BTGOI4CVSBGBPT4V7OV5WPBZEHSNL5LI6RIA3VP35SD",
  },
} as const;