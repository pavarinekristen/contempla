import "./caatinga-polyfills.js";
export { Client } from "./client.js";
export * from "./types.js";

export const networks = {
  testnet: {
    networkPassphrase: "Test SDF Network ; September 2015",
    contractId: "CDYTW4TR3YO435LU3R2FIVKKY6UCTSHJ2BJP6QLEGDP5TY7PCXJKBNRA",
  },
} as const;