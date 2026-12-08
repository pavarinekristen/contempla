import "./caatinga-polyfills.js";
export { Client } from "./client.js";
export * from "./types.js";

export const networks = {
  testnet: {
    networkPassphrase: "Test SDF Network ; September 2015",
    contractId: "CDTZLEAW4FF66RDGAGVZE35PYLOYQC77T2SWYAE4Q554MXXZWJCJISD2",
  },
} as const;