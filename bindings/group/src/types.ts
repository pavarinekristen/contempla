

    /**
 * Event: Paid
 */
export interface PaidEvent {
  name: "Paid";
  data: {
    assembly: number;
    member: string;
    common?: bigint;
  };
}

/**
 * Union: Phase
 */
 export type Phase =
  { tag: "NotStarted"; values: void } |
  /**
   * Recebendo parcelas e lances até o prazo da assembleia.
   */
  { tag: "Collecting"; values: void } |
  /**
   * Fechada: espera a rodada do drand (número da rodada, sorteador gravado no fechamento).
   */
  { tag: "Drawing"; values: readonly [bigint, string] } |
  { tag: "Finished"; values: void };

/**
 * Struct: State
 */
export interface State {
  /**
   * Assembleia em andamento, a partir de 1 (0 antes do início).
   */
  assembly: number;
  /**
   * A partir de quando a assembleia pode ser fechada.
   */
  deadline: bigint;
  phase: Phase;
}

/**
 * Struct: Params
 */
export interface Params {
  assemblies: number;
  credit_value: bigint;
  fee_bps: number;
  installment: bigint;
  max_members: number;
  period_secs: bigint;
  reserve_bps: number;
}

/**
 * Event: Joined
 */
export interface JoinedEvent {
  name: "Joined";
  data: {
    member: string;
  };
}

/**
 * Event: CodeVote
 */
export interface CodeVoteEvent {
  name: "CodeVote";
  data: {
    hash: Uint8Array;
    member: string;
    approve?: boolean;
  };
}

/**
 * Event: Upgraded
 */
export interface UpgradedEvent {
  name: "Upgraded";
  data: {
    hash: Uint8Array;
  };
}

/**
 * Event: BeaconSet
 */
export interface BeaconSetEvent {
  name: "BeaconSet";
  data: {
    beacon?: string;
  };
}

/**
 * Event: BidPlaced
 */
export interface BidPlacedEvent {
  name: "BidPlaced";
  data: {
    assembly: number;
    member: string;
    amount?: bigint;
  };
}

/**
 * Event: Defaulted
 */
export interface DefaultedEvent {
  name: "Defaulted";
  data: {
    member: string;
    letter_frozen?: boolean;
  };
}

/**
 * Error Enum: GroupError
 */
export const GroupError = {
  /**
   * Código (hash do WASM) sem a aprovação da maioria dos membros ativos.
   */
  1 : { message: "NotApproved" },
  2 : { message: "NotStarted" },
  3 : { message: "AlreadyStarted" },
  4 : { message: "GroupFull" },
  5 : { message: "AlreadyMember" },
  6 : { message: "NotMember" },
  /**
   * O grupo só começa com todas as cotas preenchidas.
   */
  7 : { message: "NotFull" },
  /**
   * A operação não vale nesta fase da assembleia.
   */
  8 : { message: "WrongPhase" },
  9 : { message: "AlreadyPaid" },
  /**
   * Falta pagar a parcela desta assembleia (ou de uma anterior).
   */
  10 : { message: "NotPaid" },
  11 : { message: "AlreadyContemplated" },
  /**
   * O lance passa do saldo devedor.
   */
  12 : { message: "BidTooHigh" },
  13 : { message: "BidExists" },
  /**
   * A assembleia ainda não chegou ao prazo.
   */
  14 : { message: "TooEarly" },
  15 : { message: "Defaulted" },
  16 : { message: "NotInDefault" },
  17 : { message: "AlreadyVoted" },
  18 : { message: "NotVoted" },
  19 : { message: "NoBeacon" },
  20 : { message: "InvalidAmount" }
}

export interface GroupError {
  message: string;
}

/**
 * Struct: MemberInfo
 */
export interface MemberInfo {
  contemplated: boolean;
  defaulted: boolean;
  /**
   * Quantas parcelas (assembleias) já pagou.
   */
  paid: number;
  /**
   * Parte do fundo comum já antecipada por lance, descontada das próximas parcelas.
   */
  prepaid: bigint;
}

/**
 * Event: AssemblyHeld
 */
export interface AssemblyHeldEvent {
  name: "AssemblyHeld";
  data: {
    assembly: number;
    randomness?: Uint8Array;
  };
}

/**
 * Event: Contemplated
 */
export interface ContemplatedEvent {
  name: "Contemplated";
  data: {
    assembly: number;
    member: string;
    /**
     * `sorteio` ou `lance`.
     */
    by?: string;
  };
}

/**
 * Event: AssemblyClosed
 */
export interface AssemblyClosedEvent {
  name: "AssemblyClosed";
  data: {
    assembly: number;
    round?: bigint;
    beacon?: string;
  };
}

/**
 * A contemplação não aconteceu porque o fundo comum livre não cobria a carta (art. 23).
 */
export interface NotEnoughFundsEvent {
  name: "NotEnoughFunds";
  data: {
    assembly: number;
    by?: string;
  };
}

/**
 * Versão 2: resumo de cada assembleia (quantos foram contemplados nela).
 */
export interface AssemblySummaryEvent {
  name: "AssemblySummary";
  data: {
    assembly: number;
    contemplated?: number;
  };
}
    export type ContractEvent = PaidEvent | JoinedEvent | CodeVoteEvent | UpgradedEvent | BeaconSetEvent | BidPlacedEvent | DefaultedEvent | AssemblyHeldEvent | ContemplatedEvent | AssemblyClosedEvent | NotEnoughFundsEvent | AssemblySummaryEvent;
    