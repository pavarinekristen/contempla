import "./caatinga-polyfills.js";
export { Client } from "./client.js";
export * from "./types.js";

export const networks = {
  testnet: {
    networkPassphrase: "Test SDF Network ; September 2015",
    contractId: "CBO4CDSSVD6ASKXUFSIO5ZHUFMZWXG3JOI6N5HYCSFCQRLEMKHBVIYLF",
  },
} as const;