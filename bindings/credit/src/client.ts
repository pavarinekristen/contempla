import {CreditError, Letter, ContractEvent} from './types.js';
import {Result, Spec, AssembledTransaction, Client as ContractClient, ClientOptions as ContractClientOptions, MethodOptions, ExternalExecutableRef} from '@stellar/stellar-sdk/contract';
import {Address, xdr} from '@stellar/stellar-sdk';

// eslint-disable-next-line @typescript-eslint/no-unsafe-declaration-merging -- intentional: Client is both the typed interface and the ContractClient subclass that dispatches its methods via Proxy.
export interface Client {
  /**
   * Emite a carta do contemplado e reserva o valor no cofre. Só o grupo chama, e o
   * cofre também exige a assinatura do grupo para reservar: o grupo a dá antes de chamar
   * esta função (`authorize_as_current_contract`).
   */
  issue(args: { holder: string | Address; value: bigint }, options?: MethodOptions): Promise<AssembledTransaction<Result<null, CreditError>>>;
  /**
   * Cancela uma carta congelada (o titular terminou o grupo inadimplente). Do saldo, até
   * `refund` é pago ao titular (o grupo calcula: o que ele pôs no fundo comum menos o que
   * gastou); o resto sai da reserva e volta ao fundo comum livre. A carta fica sem saldo,
   * congelada. Só o grupo. Devolve o valor que voltou ao fundo (0 se já não havia saldo).
   */
  cancel(args: { holder: string | Address; refund: bigint }, options?: MethodOptions): Promise<AssembledTransaction<Result<bigint, CreditError>>>;
  /**
   * Congela a carta (titular inadimplente), mesmo usada em parte. O saldo continua
   * reservado no cofre, para o titular, até ele regularizar ou a carta ser cancelada. Só o
   * grupo. Congelar de novo não muda nada.
   */
  freeze(args: { holder: string | Address }, options?: MethodOptions): Promise<AssembledTransaction<Result<null, CreditError>>>;
  letter(args: { holder: string | Address }, options?: MethodOptions): Promise<AssembledTransaction<Letter | null>>;
  /**
   * O titular compra numa loja credenciada; o cofre paga a loja. Pode usar a carta em
   * partes, até o valor dela.
   */
  redeem(args: { holder: string | Address; store: string | Address; amount: bigint }, options?: MethodOptions): Promise<AssembledTransaction<Result<null, CreditError>>>;
  version(options?: MethodOptions): Promise<AssembledTransaction<number>>;
  /**
   * Paga ao titular, em dinheiro, o saldo que ele não usou (fim do grupo, art. 31): o cofre
   * transfere da reserva desta carta, que fica sem saldo. Só o grupo (que confere o fim do
   * grupo, o pedido do titular e que ele pagou tudo). Devolve o valor pago.
   */
  cash_out(args: { holder: string | Address }, options?: MethodOptions): Promise<AssembledTransaction<Result<bigint, CreditError>>>;
  is_wired(args: { group: string | Address }, options?: MethodOptions): Promise<AssembledTransaction<boolean>>;
  /**
   * Descongela a carta (titular regularizado). O saldo nunca saiu da reserva, então não
   * depende do fundo. Só o grupo. Descongelar uma carta que não está congelada não muda nada.
   */
  unfreeze(args: { holder: string | Address }, options?: MethodOptions): Promise<AssembledTransaction<Result<null, CreditError>>>;
  /**
   * A carta usa exatamente este cofre e este cadastro (as ligações feitas no construtor)?
   */
  is_linked(args: { vault: string | Address; registry: string | Address }, options?: MethodOptions): Promise<AssembledTransaction<boolean>>;
  /**
   * Liga a carta ao grupo que pode emiti-la. Mesmo grupo de novo: nada muda.
   */
  set_group(args: { group: string | Address }, options?: MethodOptions): Promise<AssembledTransaction<Result<null, CreditError>>>;
}

// eslint-disable-next-line @typescript-eslint/no-unsafe-declaration-merging -- intentional: Client is both the typed interface and the ContractClient subclass that dispatches its methods via Proxy.
export class Client extends ContractClient {
  constructor(public readonly options: ContractClientOptions) {
    super(
      new Spec(["AAAAAQAAAAAAAAAAAAAABkxldHRlcgAAAAAAAwAAAAAAAAAGZnJvemVuAAAAAAABAAAAAAAAAAVzcGVudAAAAAAAAAsAAAAAAAAABXZhbHVlAAAAAAAACw==", "AAAABQAAAAAAAAAAAAAABklzc3VlZAAAAAAAAQAAAAZpc3N1ZWQAAAAAAAIAAAAAAAAABmhvbGRlcgAAAAAAEwAAAAEAAAAAAAAABXZhbHVlAAAAAAAACwAAAAAAAAAC", "AAAABQAAAAAAAAAAAAAACFJlZGVlbWVkAAAAAQAAAAhyZWRlZW1lZAAAAAMAAAAAAAAABmhvbGRlcgAAAAAAEwAAAAEAAAAAAAAABXN0b3JlAAAAAAAAEwAAAAEAAAAAAAAABmFtb3VudAAAAAAACwAAAAAAAAAC", "AAAABQAAAAAAAAAAAAAACUNhbmNlbGxlZAAAAAAAAAEAAAAJY2FuY2VsbGVkAAAAAAAAAgAAAAAAAAAGaG9sZGVyAAAAAAATAAAAAQAAAAAAAAAIcmVsZWFzZWQAAAALAAAAAAAAAAI=", "AAAABQAAAAAAAAAAAAAACUNhc2hlZE91dAAAAAAAAAEAAAAKY2FzaGVkX291dAAAAAAAAgAAAAAAAAAGaG9sZGVyAAAAAAATAAAAAQAAAAAAAAAGYW1vdW50AAAAAAALAAAAAAAAAAI=", "AAAABAAAAAAAAAAAAAAAC0NyZWRpdEVycm9yAAAAAAkAAAAnQSBjYXJ0YSBqw6EgZXN0w6EgbGlnYWRhIGEgb3V0cm8gZ3J1cG8uAAAAAApBbHJlYWR5U2V0AAAAAAABAAAALEZhbHRhIGxpZ2FyIGEgY2FydGEgYW8gZ3J1cG8gKG8gYGN0ZyB3aXJlYCkuAAAACE5vdFdpcmVkAAAAAgAAACFDYWRhIG1lbWJybyByZWNlYmUgdW1hIGNhcnRhIHPDsy4AAAAAAAAQQWxyZWFkeUhhc0xldHRlcgAAAAMAAAAAAAAACE5vTGV0dGVyAAAABAAAAAAAAAAGRnJvemVuAAAAAAAFAAAANEEgbG9qYSBuw6NvIGVzdMOhIG5vIGNhZGFzdHJvIGRlIGxvamFzIGNyZWRlbmNpYWRhcy4AAAANTm90QWNjcmVkaXRlZAAAAAAAAAYAAAAbTWFpcyBkbyBxdWUgcmVzdGEgbmEgY2FydGEuAAAAAAlPdmVyTGltaXQAAAAAAAAHAAAAAAAAAA1JbnZhbGlkQW1vdW50AAAAAAAACQAAACtTw7MgdW1hIGNhcnRhIGNvbmdlbGFkYSBwb2RlIHNlciBjYW5jZWxhZGEuAAAAAAlOb3RGcm96ZW4AAAAAAAAK", "AAAABQAAAAAAAAAAAAAADUZyb3plbkNoYW5nZWQAAAAAAAABAAAADmZyb3plbl9jaGFuZ2VkAAAAAAACAAAAAAAAAAZob2xkZXIAAAAAABMAAAABAAAAAAAAAAZmcm96ZW4AAAAAAAEAAAAAAAAAAg==", "AAAAAAAAANdFbWl0ZSBhIGNhcnRhIGRvIGNvbnRlbXBsYWRvIGUgcmVzZXJ2YSBvIHZhbG9yIG5vIGNvZnJlLiBTw7MgbyBncnVwbyBjaGFtYSwgZSBvCmNvZnJlIHRhbWLDqW0gZXhpZ2UgYSBhc3NpbmF0dXJhIGRvIGdydXBvIHBhcmEgcmVzZXJ2YXI6IG8gZ3J1cG8gYSBkw6EgYW50ZXMgZGUgY2hhbWFyCmVzdGEgZnVuw6fDo28gKGBhdXRob3JpemVfYXNfY3VycmVudF9jb250cmFjdGApLgAAAAAFaXNzdWUAAAAAAAACAAAAAAAAAAZob2xkZXIAAAAAABMAAAAAAAAABXZhbHVlAAAAAAAACwAAAAEAAAPpAAAAAgAAB9AAAAALQ3JlZGl0RXJyb3IA", "AAAAAAAAAVxDYW5jZWxhIHVtYSBjYXJ0YSBjb25nZWxhZGEgKG8gdGl0dWxhciB0ZXJtaW5vdSBvIGdydXBvIGluYWRpbXBsZW50ZSkuIERvIHNhbGRvLCBhdMOpCmByZWZ1bmRgIMOpIHBhZ28gYW8gdGl0dWxhciAobyBncnVwbyBjYWxjdWxhOiBvIHF1ZSBlbGUgcMO0cyBubyBmdW5kbyBjb211bSBtZW5vcyBvIHF1ZQpnYXN0b3UpOyBvIHJlc3RvIHNhaSBkYSByZXNlcnZhIGUgdm9sdGEgYW8gZnVuZG8gY29tdW0gbGl2cmUuIEEgY2FydGEgZmljYSBzZW0gc2FsZG8sCmNvbmdlbGFkYS4gU8OzIG8gZ3J1cG8uIERldm9sdmUgbyB2YWxvciBxdWUgdm9sdG91IGFvIGZ1bmRvICgwIHNlIGrDoSBuw6NvIGhhdmlhIHNhbGRvKS4AAAAGY2FuY2VsAAAAAAACAAAAAAAAAAZob2xkZXIAAAAAABMAAAAAAAAABnJlZnVuZAAAAAAACwAAAAEAAAPpAAAACwAAB9AAAAALQ3JlZGl0RXJyb3IA", "AAAAAAAAAM9Db25nZWxhIGEgY2FydGEgKHRpdHVsYXIgaW5hZGltcGxlbnRlKSwgbWVzbW8gdXNhZGEgZW0gcGFydGUuIE8gc2FsZG8gY29udGludWEKcmVzZXJ2YWRvIG5vIGNvZnJlLCBwYXJhIG8gdGl0dWxhciwgYXTDqSBlbGUgcmVndWxhcml6YXIgb3UgYSBjYXJ0YSBzZXIgY2FuY2VsYWRhLiBTw7MgbwpncnVwby4gQ29uZ2VsYXIgZGUgbm92byBuw6NvIG11ZGEgbmFkYS4AAAAABmZyZWV6ZQAAAAAAAQAAAAAAAAAGaG9sZGVyAAAAAAATAAAAAQAAA+kAAAACAAAH0AAAAAtDcmVkaXRFcnJvcgA=", "AAAAAAAAAAAAAAAGbGV0dGVyAAAAAAABAAAAAAAAAAZob2xkZXIAAAAAABMAAAABAAAD6AAAB9AAAAAGTGV0dGVyAAA=", "AAAAAAAAAGxPIHRpdHVsYXIgY29tcHJhIG51bWEgbG9qYSBjcmVkZW5jaWFkYTsgbyBjb2ZyZSBwYWdhIGEgbG9qYS4gUG9kZSB1c2FyIGEgY2FydGEgZW0KcGFydGVzLCBhdMOpIG8gdmFsb3IgZGVsYS4AAAAGcmVkZWVtAAAAAAADAAAAAAAAAAZob2xkZXIAAAAAABMAAAAAAAAABXN0b3JlAAAAAAAAEwAAAAAAAAAGYW1vdW50AAAAAAALAAAAAQAAA+kAAAACAAAH0AAAAAtDcmVkaXRFcnJvcgA=", "AAAAAAAAAAAAAAAHdmVyc2lvbgAAAAAAAAAAAQAAAAQ=", "AAAAAAAAAPhQYWdhIGFvIHRpdHVsYXIsIGVtIGRpbmhlaXJvLCBvIHNhbGRvIHF1ZSBlbGUgbsOjbyB1c291IChmaW0gZG8gZ3J1cG8sIGFydC4gMzEpOiBvIGNvZnJlCnRyYW5zZmVyZSBkYSByZXNlcnZhIGRlc3RhIGNhcnRhLCBxdWUgZmljYSBzZW0gc2FsZG8uIFPDsyBvIGdydXBvIChxdWUgY29uZmVyZSBvIGZpbSBkbwpncnVwbywgbyBwZWRpZG8gZG8gdGl0dWxhciBlIHF1ZSBlbGUgcGFnb3UgdHVkbykuIERldm9sdmUgbyB2YWxvciBwYWdvLgAAAAhjYXNoX291dAAAAAEAAAAAAAAABmhvbGRlcgAAAAAAEwAAAAEAAAPpAAAACwAAB9AAAAALQ3JlZGl0RXJyb3IA", "AAAAAAAAAAAAAAAIaXNfd2lyZWQAAAABAAAAAAAAAAVncm91cAAAAAAAABMAAAABAAAAAQ==", "AAAAAAAAALNEZXNjb25nZWxhIGEgY2FydGEgKHRpdHVsYXIgcmVndWxhcml6YWRvKS4gTyBzYWxkbyBudW5jYSBzYWl1IGRhIHJlc2VydmEsIGVudMOjbyBuw6NvCmRlcGVuZGUgZG8gZnVuZG8uIFPDsyBvIGdydXBvLiBEZXNjb25nZWxhciB1bWEgY2FydGEgcXVlIG7Do28gZXN0w6EgY29uZ2VsYWRhIG7Do28gbXVkYSBuYWRhLgAAAAAIdW5mcmVlemUAAAABAAAAAAAAAAZob2xkZXIAAAAAABMAAAABAAAD6QAAAAIAAAfQAAAAC0NyZWRpdEVycm9yAA==", "AAAAAAAAAFdBIGNhcnRhIHVzYSBleGF0YW1lbnRlIGVzdGUgY29mcmUgZSBlc3RlIGNhZGFzdHJvIChhcyBsaWdhw6fDtWVzIGZlaXRhcyBubyBjb25zdHJ1dG9yKT8AAAAACWlzX2xpbmtlZAAAAAAAAAIAAAAAAAAABXZhdWx0AAAAAAAAEwAAAAAAAAAIcmVnaXN0cnkAAAATAAAAAQAAAAE=", "AAAAAAAAAEhMaWdhIGEgY2FydGEgYW8gZ3J1cG8gcXVlIHBvZGUgZW1pdGktbGEuIE1lc21vIGdydXBvIGRlIG5vdm86IG5hZGEgbXVkYS4AAAAJc2V0X2dyb3VwAAAAAAAAAQAAAAAAAAAFZ3JvdXAAAAAAAAATAAAAAQAAA+kAAAACAAAH0AAAAAtDcmVkaXRFcnJvcgA=", "AAAAAAAAAAAAAAANX19jb25zdHJ1Y3RvcgAAAAAAAAMAAAAAAAAABWFkbWluAAAAAAAAEwAAAAAAAAAFdmF1bHQAAAAAAAATAAAAAAAAAAhyZWdpc3RyeQAAABMAAAAA"]),
      options
    );
  }

   static deploy<T = Client>(args: { admin: string | Address; vault: string | Address; registry: string | Address }, options: MethodOptions & Omit<ContractClientOptions, 'contractId'> & { salt?: Uint8Array; address?: string; } & ({ wasmHash: Uint8Array | string; format?: "hex" | "base64"; externalRef?: never; } | { externalRef: ExternalExecutableRef; wasmHash?: never; format?: never; })): Promise<AssembledTransaction<T>> {
    return ContractClient.deploy(args, options);
  }
  public readonly fromJson = {
    issue : this.txFromJson<Result<null, CreditError>>,  cancel : this.txFromJson<Result<bigint, CreditError>>,  freeze : this.txFromJson<Result<null, CreditError>>,  letter : this.txFromJson<Letter | null>,  redeem : this.txFromJson<Result<null, CreditError>>,  version : this.txFromJson<number>,  cash_out : this.txFromJson<Result<bigint, CreditError>>,  is_wired : this.txFromJson<boolean>,  unfreeze : this.txFromJson<Result<null, CreditError>>,  is_linked : this.txFromJson<boolean>,  set_group : this.txFromJson<Result<null, CreditError>>
  };

  /** @deprecated Use fromJson instead. */
  public readonly fromJSON = this.fromJson;

  /**
   * Parse a raw contract event (topics + data) into a typed {@link ContractEvent}.
   */
  parseEvent(topics: xdr.ScVal[] | string[], data: xdr.ScVal | string): ContractEvent | undefined {
    return this.spec.parseEvent(topics, data) as ContractEvent | undefined;
  }
  /**
   * Build a topics filter row for the "Issued" event, for use in `Api.EventFilter.topics` when calling `server.getEvents`. Omitted fields match any value.
   */
  issuedEventFilter(topicValues?: { holder?: string | Address }): string[] {
    return this.spec.eventTopicFilter("Issued", topicValues);
  }
  /**
   * Build a topics filter row for the "Redeemed" event, for use in `Api.EventFilter.topics` when calling `server.getEvents`. Omitted fields match any value.
   */
  redeemedEventFilter(topicValues?: { holder?: string | Address; store?: string | Address }): string[] {
    return this.spec.eventTopicFilter("Redeemed", topicValues);
  }
  /**
   * Build a topics filter row for the "Cancelled" event, for use in `Api.EventFilter.topics` when calling `server.getEvents`. Omitted fields match any value.
   */
  cancelledEventFilter(topicValues?: { holder?: string | Address }): string[] {
    return this.spec.eventTopicFilter("Cancelled", topicValues);
  }
  /**
   * Build a topics filter row for the "CashedOut" event, for use in `Api.EventFilter.topics` when calling `server.getEvents`. Omitted fields match any value.
   */
  cashedOutEventFilter(topicValues?: { holder?: string | Address }): string[] {
    return this.spec.eventTopicFilter("CashedOut", topicValues);
  }
  /**
   * Build a topics filter row for the "FrozenChanged" event, for use in `Api.EventFilter.topics` when calling `server.getEvents`. Omitted fields match any value.
   */
  frozenChangedEventFilter(topicValues?: { holder?: string | Address }): string[] {
    return this.spec.eventTopicFilter("FrozenChanged", topicValues);
  }
}