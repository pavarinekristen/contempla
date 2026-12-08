import "./caatinga-polyfills.js";
export { Client } from "./client.js";
export * from "./types.js";

export const networks = {
  testnet: {
    networkPassphrase: "Test SDF Network ; September 2015",
    contractId: "CC2FZXQ3MWSCMO7F4OYG7RSJ5RTP5DDCGFT2KP5JILIDGQ4KTEO645WS",
  },
} as const;