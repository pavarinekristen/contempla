import "./caatinga-polyfills.js";
export { Client } from "./client.js";
export * from "./types.js";

export const networks = {
  testnet: {
    networkPassphrase: "Test SDF Network ; September 2015",
    contractId: "CAKQQ3LA3HSSCV473DBSKC6DPSJVNYR7VEIDTE3G7VP2J6JUNEB7EMXO",
  },
} as const;