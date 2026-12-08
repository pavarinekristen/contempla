

    /**
 * Struct: Letter
 */
export interface Letter {
  frozen: boolean;
  spent: bigint;
  value: bigint;
}

/**
 * Event: Issued
 */
export interface IssuedEvent {
  name: "Issued";
  data: {
    holder: string;
    value?: bigint;
  };
}

/**
 * Event: Redeemed
 */
export interface RedeemedEvent {
  name: "Redeemed";
  data: {
    holder: string;
    store: string;
    amount?: bigint;
  };
}

/**
 * Event: Cancelled
 */
export interface CancelledEvent {
  name: "Cancelled";
  data: {
    holder: string;
    released?: bigint;
  };
}

/**
 * Event: CashedOut
 */
export interface CashedOutEvent {
  name: "CashedOut";
  data: {
    holder: string;
    amount?: bigint;
  };
}

/**
 * Error Enum: CreditError
 */
export const CreditError = {
  /**
   * A carta já está ligada a outro grupo.
   */
  1 : { message: "AlreadySet" },
  /**
   * Falta ligar a carta ao grupo (o `ctg wire`).
   */
  2 : { message: "NotWired" },
  /**
   * Cada membro recebe uma carta só.
   */
  3 : { message: "AlreadyHasLetter" },
  4 : { message: "NoLetter" },
  5 : { message: "Frozen" },
  /**
   * A loja não está no cadastro de lojas credenciadas.
   */
  6 : { message: "NotAccredited" },
  /**
   * Mais do que resta na carta.
   */
  7 : { message: "OverLimit" },
  9 : { message: "InvalidAmount" },
  /**
   * Só uma carta congelada pode ser cancelada.
   */
  10 : { message: "NotFrozen" }
}

export interface CreditError {
  message: string;
}

/**
 * Event: FrozenChanged
 */
export interface FrozenChangedEvent {
  name: "FrozenChanged";
  data: {
    holder: string;
    frozen?: boolean;
  };
}
    export type ContractEvent = IssuedEvent | RedeemedEvent | CancelledEvent | CashedOutEvent | FrozenChangedEvent;
    