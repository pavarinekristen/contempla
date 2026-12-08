import "./caatinga-polyfills.js";
export { Client } from "./client.js";
export * from "./types.js";

export const networks = {
  testnet: {
    networkPassphrase: "Test SDF Network ; September 2015",
    contractId: "CBTP2TAPOV4X6BYRUCAQSPTZCLRYINFF3DFZSST2UT2ZIXZYHC45AGEC",
  },
} as const;