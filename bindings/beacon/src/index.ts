import "./caatinga-polyfills.js";
export { Client } from "./client.js";
export * from "./types.js";

export const networks = {
  testnet: {
    networkPassphrase: "Test SDF Network ; September 2015",
    contractId: "CBBISDRAMMBEGZ3JHEEQYGIOQUZCPDQZICZRR7IIDYRZ4BF3JTKUJQLX",
  },
} as const;