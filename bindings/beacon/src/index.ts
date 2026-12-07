import "./caatinga-polyfills.js";
export { Client } from "./client.js";
export * from "./types.js";

export const networks = {
  testnet: {
    networkPassphrase: "Test SDF Network ; September 2015",
    contractId: "CDMFATIOBBPRBNDLSBBSIPNNIHXE3PFBQ7W6CCQ47T3PNCZJTTFPCIP5",
  },
} as const;