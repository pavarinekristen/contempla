

    /**
 * Event: Revoked
 */
export interface RevokedEvent {
  name: "Revoked";
  data: {
    store: string;
  };
}

/**
 * Event: Accredited
 */
export interface AccreditedEvent {
  name: "Accredited";
  data: {
    store: string;
    category: string;
  };
}

/**
 * Error Enum: RegistryError
 */
export const RegistryError = {
  /**
   * A loja foi descredenciada; para credenciar de novo, use `reinstate`.
   */
  1 : { message: "Revoked" }
}

export interface RegistryError {
  message: string;
}
    export type ContractEvent = RevokedEvent | AccreditedEvent;
    