import "./caatinga-polyfills.js";
export { Client } from "./client.js";
export * from "./types.js";

export const networks = {
  testnet: {
    networkPassphrase: "Test SDF Network ; September 2015",
    contractId: "CCSYLEUOQH63ZMTSZ4A3O7EEZFKPMIP7R625J3RD45YRBIBVTTYFUSEE",
  },
} as const;