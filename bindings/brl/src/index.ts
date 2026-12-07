import "./caatinga-polyfills.js";
export { Client } from "./client.js";
export * from "./types.js";

export const networks = {
  testnet: {
    networkPassphrase: "Test SDF Network ; September 2015",
    contractId: "CAEGKRF3BKFKZBCZGTSFHMOEKRQTLXEXZMX2K63GVI2OZ6MCOTITOCMB",
  },
} as const;