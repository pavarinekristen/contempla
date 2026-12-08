import "./caatinga-polyfills.js";
export { Client } from "./client.js";
export * from "./types.js";

export const networks = {
  testnet: {
    networkPassphrase: "Test SDF Network ; September 2015",
    contractId: "CDUZSMZXFV6NHYUNAMDSSD6PZ5I7IKRRFRC5BKNNXDQ2FLELOLLX22SL",
  },
} as const;