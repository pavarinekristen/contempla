

    /**
 * Versão 2: cada rodada conferida fica registrada num evento.
 */
export interface VerifiedEvent {
  name: "Verified";
  data: {
    round: bigint;
    randomness: Uint8Array;
  };
}

/**
 * Error Enum: BeaconError
 */
export const BeaconError = {
  /**
   * O ponto é válido, mas não é a assinatura da quicknet para essa rodada.
   */
  1 : { message: "InvalidSignature" },
  /**
   * O ponto não é um ponto de G1 bem formado, na curva e no subgrupo certo.
   */
  2 : { message: "MalformedPoint" }
}

export interface BeaconError {
  message: string;
}
    export type ContractEvent = VerifiedEvent;
    