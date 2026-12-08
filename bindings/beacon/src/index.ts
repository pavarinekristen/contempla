import "./caatinga-polyfills.js";
export { Client } from "./client.js";
export * from "./types.js";

export const networks = {
  testnet: {
    networkPassphrase: "Test SDF Network ; September 2015",
    contractId: "CCTWHDXEPGOKR5S2FSASH52WOEO74QSYYTB62ODRMYKKPATKEMGFMSES",
  },
} as const;