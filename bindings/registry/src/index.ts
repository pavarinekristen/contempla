import "./caatinga-polyfills.js";
export { Client } from "./client.js";
export * from "./types.js";

export const networks = {
  testnet: {
    networkPassphrase: "Test SDF Network ; September 2015",
    contractId: "CAMXQIEG2SXS4HSENILIQRP5E3NXLVFS3VOSBSLHYXQ6K6MWP7ECHIOP",
  },
} as const;