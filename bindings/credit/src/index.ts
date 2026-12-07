import "./caatinga-polyfills.js";
export { Client } from "./client.js";
export * from "./types.js";

export const networks = {
  testnet: {
    networkPassphrase: "Test SDF Network ; September 2015",
    contractId: "CDMWGAR5W2MFYC46UPCVRL6GMX7TAGFMLLX4E4J4O6ILTENYK64KE5CJ",
  },
} as const;