import "./caatinga-polyfills.js";
export { Client } from "./client.js";
export * from "./types.js";

export const networks = {
  testnet: {
    networkPassphrase: "Test SDF Network ; September 2015",
    contractId: "CAKZ3DDIQ4K3FIVJXW6PLVNUK2JA7G3BBJG4SCI3AWYNKHQ444EJXOYH",
  },
} as const;