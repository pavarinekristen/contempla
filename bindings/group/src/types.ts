

    /**
 * Event: Paid
 */
export interface PaidEvent {
  name: "Paid";
  data: {
    installment: number;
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
  /**
   * Todas as assembleias realizadas; falta o acerto final.
   */
  { tag: "Finished"; values: void } |
  /**
   * Sobra dividida entre quem pagou tudo.
   */
  { tag: "Settled"; values: void };

/**
 * Struct: State
 */
export interface State {
  /**
   * Assembleia em andamento, a partir de 1 (0 antes do início).
   */
  assembly: number;
  /**
   * Quando a assembleia em sorteio foi fechada (ou a rodada refixada).
   */
  closed_at: bigint;
  /**
   * A partir de quando a assembleia pode ser fechada.
   */
  deadline: bigint;
  phase: Phase;
}

/**
 * A carta de crédito, como o contrato `credit` a guarda.
 */
export interface Letter {
  frozen: boolean;
  spent: bigint;
  value: bigint;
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
 * Event: Invited
 */
export interface InvitedEvent {
  name: "Invited";
  data: {
    member: string;
  };
}

/**
 * Event: Removed
 */
export interface RemovedEvent {
  name: "Removed";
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
    purpose: number;
    hash: Uint8Array;
    member?: string;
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
   * Código (hash do WASM) sem a aprovação da maioria dos membros ativos para essa finalidade.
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
   * A operação não vale nesta fase do grupo.
   */
  8 : { message: "WrongPhase" },
  /**
   * Todas as parcelas até a assembleia em andamento já estão pagas.
   */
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
  /**
   * Já há lance deste membro nesta assembleia (e ele só pode ser retirado depois dela).
   */
  13 : { message: "BidExists" },
  /**
   * Ainda não chegou a hora (prazo da assembleia ou da nova tentativa de sorteio).
   */
  14 : { message: "TooEarly" },
  15 : { message: "Defaulted" },
  16 : { message: "NotInDefault" },
  17 : { message: "AlreadyVoted" },
  18 : { message: "NotVoted" },
  19 : { message: "NoBeacon" },
  20 : { message: "InvalidAmount" },
  /**
   * Só entra no grupo quem o admin convidou.
   */
  21 : { message: "NotInvited" },
  /**
   * Finalidade de voto desconhecida (use 1 para atualizar o grupo, 2 para o sorteador).
   */
  22 : { message: "UnknownPurpose" },
  /**
   * Ninguém com todas as parcelas pagas para receber a sobra.
   */
  23 : { message: "NothingToSettle" },
  /**
   * O cofre não tem o mesmo valor de carta ou a mesma moeda do grupo.
   */
  24 : { message: "Misconfigured" },
  /**
   * Nenhum lance de assembleia passada para retirar.
   */
  25 : { message: "NoBidToWithdraw" },
  /**
   * A parte da sobra deste membro já foi paga.
   */
  26 : { message: "AlreadyClaimed" },
  /**
   * Parâmetros do grupo fora dos limites (valores positivos, taxas até 100%, até
   * MAX_MEMBERS cotas e até MAX_SLOTS contemplações por assembleia).
   */
  27 : { message: "InvalidParams" }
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
 * Event: DrawRetried
 */
export interface DrawRetriedEvent {
  name: "DrawRetried";
  data: {
    assembly: number;
    round?: bigint;
    beacon?: string;
  };
}

/**
 * O membro pagou o que devia e saiu da inadimplência.
 */
export interface RegularizedEvent {
  name: "Regularized";
  data: {
    member: string;
    letter_unfrozen?: boolean;
  };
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
 * Um lance que não venceu voltou a quem o deu.
 */
export interface BidWithdrawnEvent {
  name: "BidWithdrawn";
  data: {
    member: string;
    amount?: bigint;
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
 * Event: GroupSettled
 */
export interface GroupSettledEvent {
  name: "GroupSettled";
  data: {
    share?: bigint;
    members?: number;
  };
}

/**
 * Event: ShareClaimed
 */
export interface ShareClaimedEvent {
  name: "ShareClaimed";
  data: {
    member: string;
    share?: bigint;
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
    export type ContractEvent = PaidEvent | JoinedEvent | InvitedEvent | RemovedEvent | CodeVoteEvent | UpgradedEvent | BeaconSetEvent | BidPlacedEvent | DefaultedEvent | DrawRetriedEvent | RegularizedEvent | AssemblyHeldEvent | BidWithdrawnEvent | ContemplatedEvent | GroupSettledEvent | ShareClaimedEvent | AssemblyClosedEvent | NotEnoughFundsEvent | AssemblySummaryEvent;
    