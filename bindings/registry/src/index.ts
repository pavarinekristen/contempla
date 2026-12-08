import "./caatinga-polyfills.js";
export { Client } from "./client.js";
export * from "./types.js";

export const networks = {
  testnet: {
    networkPassphrase: "Test SDF Network ; September 2015",
    contractId: "CBKGMOIJK6GWHIKWOYNLZR3LZP5IWITTGAPRY6EGKIZVZMAI72VKNAEM",
  },
} as const;