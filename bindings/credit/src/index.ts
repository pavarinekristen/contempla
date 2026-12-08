import "./caatinga-polyfills.js";
export { Client } from "./client.js";
export * from "./types.js";

export const networks = {
  testnet: {
    networkPassphrase: "Test SDF Network ; September 2015",
    contractId: "CC37ML4JRXEVKOBEVVZ267RYIHWO7NHAUWIN44KVN7AHVCPHZJJY7Y36",
  },
} as const;