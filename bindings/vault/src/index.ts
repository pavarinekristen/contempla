import "./caatinga-polyfills.js";
export { Client } from "./client.js";
export * from "./types.js";

export const networks = {
  testnet: {
    networkPassphrase: "Test SDF Network ; September 2015",
    contractId: "CAERLBGC7PCW672DVBZSDVGWZOBN3AO66K4IKMW6VE6W5TIWRFAWCKXL",
  },
} as const;