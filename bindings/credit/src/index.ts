import "./caatinga-polyfills.js";
export { Client } from "./client.js";
export * from "./types.js";

export const networks = {
  testnet: {
    networkPassphrase: "Test SDF Network ; September 2015",
    contractId: "CBCBOILJ6HVOGGCDIIJ5MSKUC7C7WA3EW6AVYFJGHNGMHULSAWDZUQDR",
  },
} as const;