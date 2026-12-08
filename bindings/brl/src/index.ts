import "./caatinga-polyfills.js";
export { Client } from "./client.js";
export * from "./types.js";

export const networks = {
  testnet: {
    networkPassphrase: "Test SDF Network ; September 2015",
    contractId: "CBQ4ZITGVNEFX4IIWEJA3Y3XHMBUJM7LTW3BLTHX7IILGFQZ6KR65V5K",
  },
} as const;