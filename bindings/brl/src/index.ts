import "./caatinga-polyfills.js";
export { Client } from "./client.js";
export * from "./types.js";

export const networks = {
  testnet: {
    networkPassphrase: "Test SDF Network ; September 2015",
    contractId: "CDJVJ6QO56NVP5EV47FICVBAMLPSYJKQH6ZYFA4NCOMYI7RAV2PSKN4P",
  },
} as const;