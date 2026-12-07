

    /**
 * Union: DataKey
 */
 export type DataKey =
  { tag: "Allowance"; values: readonly [AllowanceDataKey] } |
  { tag: "Balance"; values: readonly [string] } |
  { tag: "State"; values: readonly [string] } |
  { tag: "Admin"; values: void };

/**
 * Struct: AllowanceValue
 */
export interface AllowanceValue {
  amount: bigint;
  expiration_ledger: number;
}

/**
 * Struct: AllowanceDataKey
 */
export interface AllowanceDataKey {
  from: string;
  spender: string;
}

/**
 * Event: Burn
 */
export interface BurnEvent {
  name: "Burn";
  data: {
    from: string;
    amount: bigint;
  };
}

/**
 * Event: Mint
 */
export interface MintEvent {
  name: "Mint";
  data: {
    to: string;
    to_muxed_id?: bigint | null;
    amount?: bigint;
  };
}

/**
 * Event: Approve
 */
export interface ApproveEvent {
  name: "Approve";
  data: {
    from: string;
    spender: string;
    amount: bigint;
    expiration_ledger: number;
  };
}

/**
 * Event: Clawback
 */
export interface ClawbackEvent {
  name: "Clawback";
  data: {
    from: string;
    amount: bigint;
  };
}

/**
 * Event: Transfer
 */
export interface TransferEvent {
  name: "Transfer";
  data: {
    from: string;
    to: string;
    to_muxed_id?: bigint | null;
    amount?: bigint;
  };
}

/**
 * Event: MintWithAmountOnly
 */
export interface MintWithAmountOnlyEvent {
  name: "MintWithAmountOnly";
  data: {
    to: string;
    amount: bigint;
  };
}

/**
 * Event: TransferWithAmountOnly
 */
export interface TransferWithAmountOnlyEvent {
  name: "TransferWithAmountOnly";
  data: {
    from: string;
    to: string;
    amount: bigint;
  };
}

/**
 * Struct: TokenMetadata
 */
export interface TokenMetadata {
  decimal: number;
  name: string;
  symbol: string;
}
    export type ContractEvent = BurnEvent | MintEvent | ApproveEvent | ClawbackEvent | TransferEvent | MintWithAmountOnlyEvent | TransferWithAmountOnlyEvent;
    