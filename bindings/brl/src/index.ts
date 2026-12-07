import "./caatinga-polyfills.js";
export { Client } from "./client.js";
export * from "./types.js";

export const networks = {
  testnet: {
    networkPassphrase: "Test SDF Network ; September 2015",
    contractId: "CDLN45WJRBZJDPBWPA7J2ZSYJHLWMMVXZGGWK6OYT45D4JSVJ2R37WD6",
  },
} as const;