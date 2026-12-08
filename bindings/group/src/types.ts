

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
   * Todas as assembleias realizadas. Até o `deadline` do estado é a carência: ainda se
   * pagam parcelas atrasadas. Depois dela, qualquer um fecha o acerto final.
   */
  { tag: "Finished"; values: void } |
  /**
   * Acerto fechado: cada membro com direito resgata a sua parte da sobra.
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
   * A partir de quando a assembleia pode ser fechada; na fase Finished, o fim da carência.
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
 * Votos para um código e uma finalidade, com a época em que foram dados: votos de uma
 * época anterior (antes de outra mudança de código) não contam.
 */
export interface VoteSet {
  epoch: number;
  voters: Array<string>;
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
   * Código (hash do WASM) sem a aprovação da maioria das cotas para essa finalidade.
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
   * Ainda não chegou a hora (prazo da assembleia, da nova tentativa de sorteio ou do fim
   * da carência).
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
   * Ninguém pagou parcela nenhuma: não há sobra de ninguém para dividir.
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
   * Nada novo a resgatar: a parte da sobra deste membro já foi paga.
   */
  26 : { message: "AlreadyClaimed" },
  /**
   * Parâmetros do grupo fora dos limites (valores positivos, taxas até 100%, até
   * MAX_MEMBERS cotas e até MAX_SLOTS contemplações por assembleia).
   */
  27 : { message: "InvalidParams" },
  /**
   * Nenhuma carta congelada com saldo, de um inadimplente, para cancelar.
   */
  28 : { message: "NothingToCancel" },
  /**
   * Rodada nova só com outro sorteador, aprovado pelos membros.
   */
  29 : { message: "SameBeacon" }
}

export interface GroupError {
  message: string;
}

/**
 * Struct: MemberInfo
 */
export interface MemberInfo {
  contemplated: boolean;
  /**
   * Quanto pôs no fundo comum: a parte de cada parcela paga e o lance que venceu.
   */
  contributed: bigint;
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
 * Como a sobra é dividida, fixado no acerto, em três faixas, nesta ordem:
 * 1. cada um dos `pending` (pagou tudo e nunca foi contemplado) recebe até `refund`: o valor
 * da carta, limitado ao que ele pôs no fundo comum (art. 31);
 * 2. quem nunca foi contemplado e não pagou tudo recebe de volta o que pôs no fundo comum
 * (art. 30), em proporção, até `restitution` no total;
 * Os contemplados que deixaram de pagar entram nesta faixa quando a carta deles é
 * cancelada (o que puseram menos o que gastaram), antes ou depois do acerto: `restitution`
 * é só a parte dos nunca contemplados, e a soma cresce com as cartas canceladas;
 * 3. o resto, em partes iguais entre os `paid_up` que pagaram tudo ou, se ninguém pagou tudo,
 * na proporção das parcelas pagas (`installments` no total) pelos nunca contemplados, ou
 * por todos (`contemplated_share`) se nenhum dos nunca contemplados pagou nada.
 */
export interface Settlement {
  contemplated_share: boolean;
  installments: number;
  paid_up: number;
  pending: number;
  refund: bigint;
  restitution: bigint;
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
    pending?: number;
    paid_up?: number;
    /**
     * A sobra no momento do acerto (o que aparecer depois também é dividido).
     */
    pool?: bigint;
  };
}

/**
 * Event: ShareClaimed
 */
export interface ShareClaimedEvent {
  name: "ShareClaimed";
  data: {
    member: string;
    amount?: bigint;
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

/**
 * A carta de um inadimplente, cancelada depois da carência; o saldo dela entrou na sobra.
 */
export interface LetterCancelledEvent {
  name: "LetterCancelled";
  data: {
    member: string;
    /**
     * O saldo da carta, que entrou na sobra.
     */
    released?: bigint;
    /**
     * O que ele passa a ter na faixa 2 do acerto: o que pôs no fundo comum menos o que gastou.
     */
    owed?: bigint;
  };
}

/**
 * Saldo de uma carta não usada pago em dinheiro ao titular, no fim do grupo (art. 31).
 */
export interface LetterCashedOutEvent {
  name: "LetterCashedOut";
  data: {
    member: string;
    amount?: bigint;
  };
}
    export type ContractEvent = PaidEvent | JoinedEvent | InvitedEvent | RemovedEvent | CodeVoteEvent | UpgradedEvent | BeaconSetEvent | BidPlacedEvent | DefaultedEvent | DrawRetriedEvent | RegularizedEvent | AssemblyHeldEvent | BidWithdrawnEvent | ContemplatedEvent | GroupSettledEvent | ShareClaimedEvent | AssemblyClosedEvent | NotEnoughFundsEvent | AssemblySummaryEvent | LetterCancelledEvent | LetterCashedOutEvent;
    