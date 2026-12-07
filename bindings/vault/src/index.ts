import "./caatinga-polyfills.js";
export { Client } from "./client.js";
export * from "./types.js";

export const networks = {
  testnet: {
    networkPassphrase: "Test SDF Network ; September 2015",
    contractId: "CATOKAGW3XB4PK4H7NJQH4AVF56PYXOK34LKNPUMMXHOTN2JUWRWV5YP",
  },
} as const;