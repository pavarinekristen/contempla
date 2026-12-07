import "./caatinga-polyfills.js";
export { Client } from "./client.js";
export * from "./types.js";

export const networks = {
  testnet: {
    networkPassphrase: "Test SDF Network ; September 2015",
    contractId: "CBW5TCZJ7TQZLXYB4Z4LFAJNVK6SWFTYGE4563MDBTRKQBJZIBIMWRVA",
  },
} as const;