import "./caatinga-polyfills.js";
export { Client } from "./client.js";
export * from "./types.js";

export const networks = {
  testnet: {
    networkPassphrase: "Test SDF Network ; September 2015",
    contractId: "CAU6D37HPG6YQMHVQQOCNYUC7W23UMKFVPKTKEMQDMMYMFA57IDB77SR",
  },
} as const;