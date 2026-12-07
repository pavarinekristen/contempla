import "./caatinga-polyfills.js";
export { Client } from "./client.js";
export * from "./types.js";

export const networks = {
  testnet: {
    networkPassphrase: "Test SDF Network ; September 2015",
    contractId: "CBTAXJP47GARQG2RQ24FZEAJY6AVDWZPDFIVZUTEGRRLCKPERB7DRCWV",
  },
} as const;