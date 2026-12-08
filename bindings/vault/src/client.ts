import {Buckets, VaultError, ContractEvent} from './types.js';
import {Result, Spec, AssembledTransaction, Client as ContractClient, ClientOptions as ContractClientOptions, MethodOptions, ExternalExecutableRef} from '@stellar/stellar-sdk/contract';
import {Address, xdr} from '@stellar/stellar-sdk';

// eslint-disable-next-line @typescript-eslint/no-unsafe-declaration-merging -- intentional: Client is both the typed interface and the ContractClient subclass that dispatches its methods via Proxy.
export interface Client {
  token(options?: MethodOptions): Promise<AssembledTransaction<string>>;
  bid_of(args: { member: string | Address }, options?: MethodOptions): Promise<AssembledTransaction<bigint>>;
  buckets(options?: MethodOptions): Promise<AssembledTransaction<Buckets>>;
  /**
   * Parcela de um membro: só o grupo chama, e o tBRL sai da conta do membro, que assinou
   * a parcela no grupo.
   */
  deposit(args: { member: string | Address; common: bigint; reserve_fund: bigint; fee: bigint }, options?: MethodOptions): Promise<AssembledTransaction<Result<null, VaultError>>>;
  /**
   * Devolve ao fundo comum livre o que estava reservado para uma carta cancelada. Só a
   * carta chama (no cancelamento, que só o grupo pede), e só até o reservado.
   */
  release(args: { holder: string | Address; amount: bigint }, options?: MethodOptions): Promise<AssembledTransaction<Result<null, VaultError>>>;
  /**
   * Reserva no fundo comum o valor de uma carta, na emissão. Exige duas assinaturas: a da
   * carta, que chama, e a do grupo, que autorizou antes (`authorize_as_current_contract`).
   * Só exatamente o valor da carta, e só se o fundo comum livre cobrir.
   */
  reserve(args: { holder: string | Address; amount: bigint }, options?: MethodOptions): Promise<AssembledTransaction<Result<null, VaultError>>>;
  version(options?: MethodOptions): Promise<AssembledTransaction<number>>;
  /**
   * O cofre está ligado exatamente a este grupo e a esta carta?
   */
  is_wired(args: { group: string | Address; credit: string | Address }, options?: MethodOptions): Promise<AssembledTransaction<boolean>>;
  /**
   * Fundo comum ainda livre para novas cartas.
   */
  available(options?: MethodOptions): Promise<AssembledTransaction<bigint>>;
  /**
   * Acerto final do grupo encerrado (Lei 11.795/2008, art. 32): paga a um membro a parte
   * dele da sobra, primeiro do fundo de reserva e depois do fundo comum livre. Só o grupo
   * chama; o que já está reservado para cartas, e a taxa, ficam fora.
   */
  settle_to(args: { member: string | Address; amount: bigint }, options?: MethodOptions): Promise<AssembledTransaction<Result<null, VaultError>>>;
  /**
   * O lance vencedor entra no fundo comum (antecipa parcelas de quem o deu). Só o grupo.
   */
  commit_bid(args: { member: string | Address }, options?: MethodOptions): Promise<AssembledTransaction<Result<bigint, VaultError>>>;
  /**
   * Guarda o lance de um membro até a assembleia. Só o grupo chama.
   */
  escrow_bid(args: { member: string | Address; amount: bigint }, options?: MethodOptions): Promise<AssembledTransaction<Result<null, VaultError>>>;
  /**
   * Paga em nome de uma carta: a loja, na compra, ou o titular, quando o saldo não usado
   * vira dinheiro no fim do grupo. Só a carta chama, e só até o valor reservado.
   */
  pay_seller(args: { store: string | Address; amount: bigint }, options?: MethodOptions): Promise<AssembledTransaction<Result<null, VaultError>>>;
  /**
   * Devolve o lance a quem o fez (só a ele). Só o grupo chama.
   */
  refund_bid(args: { member: string | Address }, options?: MethodOptions): Promise<AssembledTransaction<Result<bigint, VaultError>>>;
  /**
   * O que o acerto final pode dividir: o fundo de reserva mais o fundo comum livre.
   */
  settleable(options?: MethodOptions): Promise<AssembledTransaction<bigint>>;
  credit_value(options?: MethodOptions): Promise<AssembledTransaction<bigint>>;
  /**
   * Repassa a taxa de administração. Só o admin, e só o balde da taxa.
   */
  withdraw_fees(args: { to: string | Address }, options?: MethodOptions): Promise<AssembledTransaction<Result<bigint, VaultError>>>;
  /**
   * Liga o cofre ao grupo e à carta. Uma vez só: repetir com os mesmos endereços não
   * muda nada (o `ctg wire` chama de novo a cada execução); outros endereços, AlreadySet.
   */
  set_authorities(args: { group: string | Address; credit: string | Address }, options?: MethodOptions): Promise<AssembledTransaction<Result<null, VaultError>>>;
}

// eslint-disable-next-line @typescript-eslint/no-unsafe-declaration-merging -- intentional: Client is both the typed interface and the ContractClient subclass that dispatches its methods via Proxy.
export class Client extends ContractClient {
  constructor(public readonly options: ContractClientOptions) {
    super(
      new Spec(["AAAAAQAAADJPcyBiYWxkZXMgZG8gY29mcmUsIGVtIHVuaWRhZGVzIGRlIHRCUkwgKDcgY2FzYXMpLgAAAAAAAAAAAAdCdWNrZXRzAAAAAAUAAAAAAAAABGJpZHMAAAALAAAAAAAAAAZjb21tb24AAAAAAAsAAAAAAAAAA2ZlZQAAAAALAAAAAAAAAAxyZXNlcnZlX2Z1bmQAAAALAAAAAAAAAAhyZXNlcnZlZAAAAAs=", "AAAABQAAAAAAAAAAAAAAB1NldHRsZWQAAAAAAQAAAAdzZXR0bGVkAAAAAAIAAAAAAAAABm1lbWJlcgAAAAAAEwAAAAEAAAAAAAAABmFtb3VudAAAAAAACwAAAAAAAAAC", "AAAABQAAAAAAAAAAAAAACFJlbGVhc2VkAAAAAQAAAAhyZWxlYXNlZAAAAAIAAAAAAAAABmhvbGRlcgAAAAAAEwAAAAEAAAAAAAAABmFtb3VudAAAAAAACwAAAAAAAAAC", "AAAABQAAAAAAAAAAAAAACFJlc2VydmVkAAAAAQAAAAhyZXNlcnZlZAAAAAIAAAAAAAAABmhvbGRlcgAAAAAAEwAAAAEAAAAAAAAABmFtb3VudAAAAAAACwAAAAAAAAAC", "AAAABQAAAAAAAAAAAAAACURlcG9zaXRlZAAAAAAAAAEAAAAJZGVwb3NpdGVkAAAAAAAABAAAAAAAAAAGbWVtYmVyAAAAAAATAAAAAQAAAAAAAAAGY29tbW9uAAAAAAALAAAAAAAAAAAAAAAMcmVzZXJ2ZV9mdW5kAAAACwAAAAAAAAAAAAAAA2ZlZQAAAAALAAAAAAAAAAI=", "AAAABAAAAAAAAAAAAAAAClZhdWx0RXJyb3IAAAAAAAcAAAA2TyBjb2ZyZSBqw6EgZXN0w6EgbGlnYWRvIGEgb3V0cm8gZ3J1cG8gb3Ugb3V0cmEgY2FydGEuAAAAAAAKQWxyZWFkeVNldAAAAAAAAQAAADNPIGNvZnJlIGFpbmRhIG7Do28gZm9pIGxpZ2FkbyAoZmFsdGEgbyBgY3RnIHdpcmVgKS4AAAAACE5vdFdpcmVkAAAAAgAAADFBIHJlc2VydmEgdGVtIGRlIHNlciBleGF0YW1lbnRlIG8gdmFsb3IgZGEgY2FydGEuAAAAAAAACldyb25nVmFsdWUAAAAAAAMAAABCTyBmdW5kbyBjb211bSBsaXZyZSBuw6NvIGNvYnJlIGEgY2FydGEgKExlaSAxMS43OTUvMjAwOCwgYXJ0LiAyMykuAAAAAAASSW5zdWZmaWNpZW50Q29tbW9uAAAAAAAEAAAANFBhZ2FtZW50byBtYWlvciBkbyBxdWUgbyB2YWxvciByZXNlcnZhZG8gw6BzIGNhcnRhcy4AAAAMT3ZlclJlc2VydmVkAAAABQAAABxOw6NvIGjDoSBsYW5jZSBkZXNzZSBtZW1icm8uAAAABU5vQmlkAAAAAAAABgAAADJWYWxvciBuZWdhdGl2bywgb3UgemVybyBvbmRlIGVsZSBuw6NvIGZheiBzZW50aWRvLgAAAAAADUludmFsaWRBbW91bnQAAAAAAAAH", "AAAABQAAAAAAAAAAAAAAClBhaWRTZWxsZXIAAAAAAAEAAAALcGFpZF9zZWxsZXIAAAAAAgAAAAAAAAAFc3RvcmUAAAAAAAATAAAAAQAAAAAAAAAGYW1vdW50AAAAAAALAAAAAAAAAAI=", "AAAAAAAAAAAAAAAFdG9rZW4AAAAAAAAAAAAAAQAAABM=", "AAAAAAAAAAAAAAAGYmlkX29mAAAAAAABAAAAAAAAAAZtZW1iZXIAAAAAABMAAAABAAAACw==", "AAAAAAAAAAAAAAAHYnVja2V0cwAAAAAAAAAAAQAAB9AAAAAHQnVja2V0cwA=", "AAAAAAAAAGlQYXJjZWxhIGRlIHVtIG1lbWJybzogc8OzIG8gZ3J1cG8gY2hhbWEsIGUgbyB0QlJMIHNhaSBkYSBjb250YSBkbyBtZW1icm8sIHF1ZSBhc3Npbm91CmEgcGFyY2VsYSBubyBncnVwby4AAAAAAAAHZGVwb3NpdAAAAAAEAAAAAAAAAAZtZW1iZXIAAAAAABMAAAAAAAAABmNvbW1vbgAAAAAACwAAAAAAAAAMcmVzZXJ2ZV9mdW5kAAAACwAAAAAAAAADZmVlAAAAAAsAAAABAAAD6QAAAAIAAAfQAAAAClZhdWx0RXJyb3IAAA==", "AAAAAAAAAKBEZXZvbHZlIGFvIGZ1bmRvIGNvbXVtIGxpdnJlIG8gcXVlIGVzdGF2YSByZXNlcnZhZG8gcGFyYSB1bWEgY2FydGEgY2FuY2VsYWRhLiBTw7MgYQpjYXJ0YSBjaGFtYSAobm8gY2FuY2VsYW1lbnRvLCBxdWUgc8OzIG8gZ3J1cG8gcGVkZSksIGUgc8OzIGF0w6kgbyByZXNlcnZhZG8uAAAAB3JlbGVhc2UAAAAAAgAAAAAAAAAGaG9sZGVyAAAAAAATAAAAAAAAAAZhbW91bnQAAAAAAAsAAAABAAAD6QAAAAIAAAfQAAAAClZhdWx0RXJyb3IAAA==", "AAAAAAAAAPNSZXNlcnZhIG5vIGZ1bmRvIGNvbXVtIG8gdmFsb3IgZGUgdW1hIGNhcnRhLCBuYSBlbWlzc8Ojby4gRXhpZ2UgZHVhcyBhc3NpbmF0dXJhczogYSBkYQpjYXJ0YSwgcXVlIGNoYW1hLCBlIGEgZG8gZ3J1cG8sIHF1ZSBhdXRvcml6b3UgYW50ZXMgKGBhdXRob3JpemVfYXNfY3VycmVudF9jb250cmFjdGApLgpTw7MgZXhhdGFtZW50ZSBvIHZhbG9yIGRhIGNhcnRhLCBlIHPDsyBzZSBvIGZ1bmRvIGNvbXVtIGxpdnJlIGNvYnJpci4AAAAAB3Jlc2VydmUAAAAAAgAAAAAAAAAGaG9sZGVyAAAAAAATAAAAAAAAAAZhbW91bnQAAAAAAAsAAAABAAAD6QAAAAIAAAfQAAAAClZhdWx0RXJyb3IAAA==", "AAAAAAAAAAAAAAAHdmVyc2lvbgAAAAAAAAAAAQAAAAQ=", "AAAAAAAAADxPIGNvZnJlIGVzdMOhIGxpZ2FkbyBleGF0YW1lbnRlIGEgZXN0ZSBncnVwbyBlIGEgZXN0YSBjYXJ0YT8AAAAIaXNfd2lyZWQAAAACAAAAAAAAAAVncm91cAAAAAAAABMAAAAAAAAABmNyZWRpdAAAAAAAEwAAAAEAAAAB", "AAAAAAAAACpGdW5kbyBjb211bSBhaW5kYSBsaXZyZSBwYXJhIG5vdmFzIGNhcnRhcy4AAAAAAAlhdmFpbGFibGUAAAAAAAAAAAAAAQAAAAs=", "AAAAAAAAAO9BY2VydG8gZmluYWwgZG8gZ3J1cG8gZW5jZXJyYWRvIChMZWkgMTEuNzk1LzIwMDgsIGFydC4gMzIpOiBwYWdhIGEgdW0gbWVtYnJvIGEgcGFydGUKZGVsZSBkYSBzb2JyYSwgcHJpbWVpcm8gZG8gZnVuZG8gZGUgcmVzZXJ2YSBlIGRlcG9pcyBkbyBmdW5kbyBjb211bSBsaXZyZS4gU8OzIG8gZ3J1cG8KY2hhbWE7IG8gcXVlIGrDoSBlc3TDoSByZXNlcnZhZG8gcGFyYSBjYXJ0YXMsIGUgYSB0YXhhLCBmaWNhbSBmb3JhLgAAAAAJc2V0dGxlX3RvAAAAAAAAAgAAAAAAAAAGbWVtYmVyAAAAAAATAAAAAAAAAAZhbW91bnQAAAAAAAsAAAABAAAD6QAAAAIAAAfQAAAAClZhdWx0RXJyb3IAAA==", "AAAAAAAAAFVPIGxhbmNlIHZlbmNlZG9yIGVudHJhIG5vIGZ1bmRvIGNvbXVtIChhbnRlY2lwYSBwYXJjZWxhcyBkZSBxdWVtIG8gZGV1KS4gU8OzIG8gZ3J1cG8uAAAAAAAACmNvbW1pdF9iaWQAAAAAAAEAAAAAAAAABm1lbWJlcgAAAAAAEwAAAAEAAAPpAAAACwAAB9AAAAAKVmF1bHRFcnJvcgAA", "AAAAAAAAAEFHdWFyZGEgbyBsYW5jZSBkZSB1bSBtZW1icm8gYXTDqSBhIGFzc2VtYmxlaWEuIFPDsyBvIGdydXBvIGNoYW1hLgAAAAAAAAplc2Nyb3dfYmlkAAAAAAACAAAAAAAAAAZtZW1iZXIAAAAAABMAAAAAAAAABmFtb3VudAAAAAAACwAAAAEAAAPpAAAAAgAAB9AAAAAKVmF1bHRFcnJvcgAA", "AAAAAAAAAKVQYWdhIGVtIG5vbWUgZGUgdW1hIGNhcnRhOiBhIGxvamEsIG5hIGNvbXByYSwgb3UgbyB0aXR1bGFyLCBxdWFuZG8gbyBzYWxkbyBuw6NvIHVzYWRvCnZpcmEgZGluaGVpcm8gbm8gZmltIGRvIGdydXBvLiBTw7MgYSBjYXJ0YSBjaGFtYSwgZSBzw7MgYXTDqSBvIHZhbG9yIHJlc2VydmFkby4AAAAAAAAKcGF5X3NlbGxlcgAAAAAAAgAAAAAAAAAFc3RvcmUAAAAAAAATAAAAAAAAAAZhbW91bnQAAAAAAAsAAAABAAAD6QAAAAIAAAfQAAAAClZhdWx0RXJyb3IAAA==", "AAAAAAAAADxEZXZvbHZlIG8gbGFuY2UgYSBxdWVtIG8gZmV6IChzw7MgYSBlbGUpLiBTw7MgbyBncnVwbyBjaGFtYS4AAAAKcmVmdW5kX2JpZAAAAAAAAQAAAAAAAAAGbWVtYmVyAAAAAAATAAAAAQAAA+kAAAALAAAH0AAAAApWYXVsdEVycm9yAAA=", "AAAAAAAAAE9PIHF1ZSBvIGFjZXJ0byBmaW5hbCBwb2RlIGRpdmlkaXI6IG8gZnVuZG8gZGUgcmVzZXJ2YSBtYWlzIG8gZnVuZG8gY29tdW0gbGl2cmUuAAAAAApzZXR0bGVhYmxlAAAAAAAAAAAAAQAAAAs=", "AAAAAAAAAAAAAAAMY3JlZGl0X3ZhbHVlAAAAAAAAAAEAAAAL", "AAAAAAAAAAAAAAANX19jb25zdHJ1Y3RvcgAAAAAAAAMAAAAAAAAABWFkbWluAAAAAAAAEwAAAAAAAAAFdG9rZW4AAAAAAAATAAAAAAAAAAxjcmVkaXRfdmFsdWUAAAALAAAAAA==", "AAAAAAAAAEZSZXBhc3NhIGEgdGF4YSBkZSBhZG1pbmlzdHJhw6fDo28uIFPDsyBvIGFkbWluLCBlIHPDsyBvIGJhbGRlIGRhIHRheGEuAAAAAAANd2l0aGRyYXdfZmVlcwAAAAAAAAEAAAAAAAAAAnRvAAAAAAATAAAAAQAAA+kAAAALAAAH0AAAAApWYXVsdEVycm9yAAA=", "AAAAAAAAAK1MaWdhIG8gY29mcmUgYW8gZ3J1cG8gZSDDoCBjYXJ0YS4gVW1hIHZleiBzw7M6IHJlcGV0aXIgY29tIG9zIG1lc21vcyBlbmRlcmXDp29zIG7Do28KbXVkYSBuYWRhIChvIGBjdGcgd2lyZWAgY2hhbWEgZGUgbm92byBhIGNhZGEgZXhlY3XDp8Ojbyk7IG91dHJvcyBlbmRlcmXDp29zLCBBbHJlYWR5U2V0LgAAAAAAAA9zZXRfYXV0aG9yaXRpZXMAAAAAAgAAAAAAAAAFZ3JvdXAAAAAAAAATAAAAAAAAAAZjcmVkaXQAAAAAABMAAAABAAAD6QAAAAIAAAfQAAAAClZhdWx0RXJyb3IAAA=="]),
      options
    );
  }

   static deploy<T = Client>(args: { admin: string | Address; token: string | Address; credit_value: bigint }, options: MethodOptions & Omit<ContractClientOptions, 'contractId'> & { salt?: Uint8Array; address?: string; } & ({ wasmHash: Uint8Array | string; format?: "hex" | "base64"; externalRef?: never; } | { externalRef: ExternalExecutableRef; wasmHash?: never; format?: never; })): Promise<AssembledTransaction<T>> {
    return ContractClient.deploy(args, options);
  }
  public readonly fromJson = {
    token : this.txFromJson<string>,  bid_of : this.txFromJson<bigint>,  buckets : this.txFromJson<Buckets>,  deposit : this.txFromJson<Result<null, VaultError>>,  release : this.txFromJson<Result<null, VaultError>>,  reserve : this.txFromJson<Result<null, VaultError>>,  version : this.txFromJson<number>,  is_wired : this.txFromJson<boolean>,  available : this.txFromJson<bigint>,  settle_to : this.txFromJson<Result<null, VaultError>>,  commit_bid : this.txFromJson<Result<bigint, VaultError>>,  escrow_bid : this.txFromJson<Result<null, VaultError>>,  pay_seller : this.txFromJson<Result<null, VaultError>>,  refund_bid : this.txFromJson<Result<bigint, VaultError>>,  settleable : this.txFromJson<bigint>,  credit_value : this.txFromJson<bigint>,  withdraw_fees : this.txFromJson<Result<bigint, VaultError>>,  set_authorities : this.txFromJson<Result<null, VaultError>>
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
   * Build a topics filter row for the "Settled" event, for use in `Api.EventFilter.topics` when calling `server.getEvents`. Omitted fields match any value.
   */
  settledEventFilter(topicValues?: { member?: string | Address }): string[] {
    return this.spec.eventTopicFilter("Settled", topicValues);
  }
  /**
   * Build a topics filter row for the "Released" event, for use in `Api.EventFilter.topics` when calling `server.getEvents`. Omitted fields match any value.
   */
  releasedEventFilter(topicValues?: { holder?: string | Address }): string[] {
    return this.spec.eventTopicFilter("Released", topicValues);
  }
  /**
   * Build a topics filter row for the "Reserved" event, for use in `Api.EventFilter.topics` when calling `server.getEvents`. Omitted fields match any value.
   */
  reservedEventFilter(topicValues?: { holder?: string | Address }): string[] {
    return this.spec.eventTopicFilter("Reserved", topicValues);
  }
  /**
   * Build a topics filter row for the "Deposited" event, for use in `Api.EventFilter.topics` when calling `server.getEvents`. Omitted fields match any value.
   */
  depositedEventFilter(topicValues?: { member?: string | Address }): string[] {
    return this.spec.eventTopicFilter("Deposited", topicValues);
  }
  /**
   * Build a topics filter row for the "PaidSeller" event, for use in `Api.EventFilter.topics` when calling `server.getEvents`. Omitted fields match any value.
   */
  paidSellerEventFilter(topicValues?: { store?: string | Address }): string[] {
    return this.spec.eventTopicFilter("PaidSeller", topicValues);
  }
}