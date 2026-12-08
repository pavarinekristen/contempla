

    /**
 * Os baldes do cofre, em unidades de tBRL (7 casas).
 */
export interface Buckets {
  bids: bigint;
  common: bigint;
  fee: bigint;
  reserve_fund: bigint;
  reserved: bigint;
}

/**
 * Event: Settled
 */
export interface SettledEvent {
  name: "Settled";
  data: {
    member: string;
    amount?: bigint;
  };
}

/**
 * Event: Released
 */
export interface ReleasedEvent {
  name: "Released";
  data: {
    holder: string;
    amount?: bigint;
  };
}

/**
 * Event: Reserved
 */
export interface ReservedEvent {
  name: "Reserved";
  data: {
    holder: string;
    amount?: bigint;
  };
}

/**
 * Event: Deposited
 */
export interface DepositedEvent {
  name: "Deposited";
  data: {
    member: string;
    common?: bigint;
    reserve_fund?: bigint;
    fee?: bigint;
  };
}

/**
 * Error Enum: VaultError
 */
export const VaultError = {
  /**
   * O cofre já está ligado a outro grupo ou outra carta.
   */
  1 : { message: "AlreadySet" },
  /**
   * O cofre ainda não foi ligado (falta o `ctg wire`).
   */
  2 : { message: "NotWired" },
  /**
   * A reserva tem de ser maior que zero e no máximo o valor da carta.
   */
  3 : { message: "WrongValue" },
  /**
   * O fundo comum livre não cobre a carta (Lei 11.795/2008, art. 23).
   */
  4 : { message: "InsufficientCommon" },
  /**
   * Pagamento maior do que o valor reservado às cartas.
   */
  5 : { message: "OverReserved" },
  /**
   * Não há lance desse membro.
   */
  6 : { message: "NoBid" },
  /**
   * Valor negativo, ou zero onde ele não faz sentido.
   */
  7 : { message: "InvalidAmount" }
}

export interface VaultError {
  message: string;
}

/**
 * Event: PaidSeller
 */
export interface PaidSellerEvent {
  name: "PaidSeller";
  data: {
    store: string;
    amount?: bigint;
  };
}
    export type ContractEvent = SettledEvent | ReleasedEvent | ReservedEvent | DepositedEvent | PaidSellerEvent;
    