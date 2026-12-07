import "./caatinga-polyfills.js";
export { Client } from "./client.js";
export * from "./types.js";

export const networks = {
  testnet: {
    networkPassphrase: "Test SDF Network ; September 2015",
    contractId: "CC6J2R5NAHXXLOR4TTCVKKMUDUS76RQCNWZ4BDVWWD6LABXG3UIFIQAF",
  },
} as const;