import "./caatinga-polyfills.js";
export { Client } from "./client.js";
export * from "./types.js";

export const networks = {
  testnet: {
    networkPassphrase: "Test SDF Network ; September 2015",
    contractId: "CCXEIAD6NMBKWN324MVGMJXXDGPQLBJ5QWGLWPI5OFJXFLVLBUFSEUOG",
  },
} as const;