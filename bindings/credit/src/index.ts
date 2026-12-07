import "./caatinga-polyfills.js";
export { Client } from "./client.js";
export * from "./types.js";

export const networks = {
  testnet: {
    networkPassphrase: "Test SDF Network ; September 2015",
    contractId: "CDJAGVCGESDSLQSWMQ5NVNJ4K66VQCJGKIBY6H7VEOS6WD5FQTDK2UVI",
  },
} as const;