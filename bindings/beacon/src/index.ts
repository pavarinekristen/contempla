import "./caatinga-polyfills.js";
export { Client } from "./client.js";
export * from "./types.js";

export const networks = {
  testnet: {
    networkPassphrase: "Test SDF Network ; September 2015",
    contractId: "CCCEPLJ4IL2JVX4CHXS2AX6NT2BY2IUEPCS3MXBUPHIE7BIECZDTJI56",
  },
} as const;