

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
    export type ContractEvent = RevokedEvent | AccreditedEvent;
    