import {ContractEvent} from './types.js';
import {Spec, AssembledTransaction, Client as ContractClient, ClientOptions as ContractClientOptions, MethodOptions, ExternalExecutableRef} from '@stellar/stellar-sdk/contract';
import {Address, xdr} from '@stellar/stellar-sdk';

// eslint-disable-next-line @typescript-eslint/no-unsafe-declaration-merging -- intentional: Client is both the typed interface and the ContractClient subclass that dispatches its methods via Proxy.
export interface Client {
  admin(options?: MethodOptions): Promise<AssembledTransaction<string>>;
  revoke(args: { store: string | Address }, options?: MethodOptions): Promise<AssembledTransaction<void>>;
  /**
   * Credencia a loja numa categoria (ou troca a categoria). Repetir não muda nada.
   */
  accredit(args: { store: string | Address; category: string }, options?: MethodOptions): Promise<AssembledTransaction<void>>;
  category_of(args: { store: string | Address }, options?: MethodOptions): Promise<AssembledTransaction<string | null>>;
  /**
   * A loja está credenciada? Cada consulta (a carta consulta a cada compra) estende o prazo
   * de vida do cadastro e da loja, para não serem arquivados enquanto estão em uso.
   */
  is_accredited(args: { store: string | Address }, options?: MethodOptions): Promise<AssembledTransaction<boolean>>;
}

// eslint-disable-next-line @typescript-eslint/no-unsafe-declaration-merging -- intentional: Client is both the typed interface and the ContractClient subclass that dispatches its methods via Proxy.
export class Client extends ContractClient {
  constructor(public readonly options: ContractClientOptions) {
    super(
      new Spec(["AAAABQAAAAAAAAAAAAAAB1Jldm9rZWQAAAAAAQAAAAdyZXZva2VkAAAAAAEAAAAAAAAABXN0b3JlAAAAAAAAEwAAAAEAAAAC", "AAAABQAAAAAAAAAAAAAACkFjY3JlZGl0ZWQAAAAAAAEAAAAKYWNjcmVkaXRlZAAAAAAAAgAAAAAAAAAFc3RvcmUAAAAAAAATAAAAAQAAAAAAAAAIY2F0ZWdvcnkAAAARAAAAAAAAAAA=", "AAAAAAAAAAAAAAAFYWRtaW4AAAAAAAAAAAAAAQAAABM=", "AAAAAAAAAAAAAAAGcmV2b2tlAAAAAAABAAAAAAAAAAVzdG9yZQAAAAAAABMAAAAA", "AAAAAAAAAE9DcmVkZW5jaWEgYSBsb2phIG51bWEgY2F0ZWdvcmlhIChvdSB0cm9jYSBhIGNhdGVnb3JpYSkuIFJlcGV0aXIgbsOjbyBtdWRhIG5hZGEuAAAAAAhhY2NyZWRpdAAAAAIAAAAAAAAABXN0b3JlAAAAAAAAEwAAAAAAAAAIY2F0ZWdvcnkAAAARAAAAAA==", "AAAAAAAAAAAAAAALY2F0ZWdvcnlfb2YAAAAAAQAAAAAAAAAFc3RvcmUAAAAAAAATAAAAAQAAA+gAAAAR", "AAAAAAAAAAAAAAANX19jb25zdHJ1Y3RvcgAAAAAAAAEAAAAAAAAABWFkbWluAAAAAAAAEwAAAAA=", "AAAAAAAAAKpBIGxvamEgZXN0w6EgY3JlZGVuY2lhZGE/IENhZGEgY29uc3VsdGEgKGEgY2FydGEgY29uc3VsdGEgYSBjYWRhIGNvbXByYSkgZXN0ZW5kZSBvIHByYXpvCmRlIHZpZGEgZG8gY2FkYXN0cm8gZSBkYSBsb2phLCBwYXJhIG7Do28gc2VyZW0gYXJxdWl2YWRvcyBlbnF1YW50byBlc3TDo28gZW0gdXNvLgAAAAAADWlzX2FjY3JlZGl0ZWQAAAAAAAABAAAAAAAAAAVzdG9yZQAAAAAAABMAAAABAAAAAQ=="]),
      options
    );
  }

   static deploy<T = Client>(args: { admin: string | Address }, options: MethodOptions & Omit<ContractClientOptions, 'contractId'> & { salt?: Uint8Array; address?: string; } & ({ wasmHash: Uint8Array | string; format?: "hex" | "base64"; externalRef?: never; } | { externalRef: ExternalExecutableRef; wasmHash?: never; format?: never; })): Promise<AssembledTransaction<T>> {
    return ContractClient.deploy(args, options);
  }
  public readonly fromJson = {
    admin : this.txFromJson<string>,  revoke : this.txFromJson<void>,  accredit : this.txFromJson<void>,  category_of : this.txFromJson<string | null>,  is_accredited : this.txFromJson<boolean>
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
   * Build a topics filter row for the "Revoked" event, for use in `Api.EventFilter.topics` when calling `server.getEvents`. Omitted fields match any value.
   */
  revokedEventFilter(topicValues?: { store?: string | Address }): string[] {
    return this.spec.eventTopicFilter("Revoked", topicValues);
  }
  /**
   * Build a topics filter row for the "Accredited" event, for use in `Api.EventFilter.topics` when calling `server.getEvents`. Omitted fields match any value.
   */
  accreditedEventFilter(topicValues?: { store?: string | Address }): string[] {
    return this.spec.eventTopicFilter("Accredited", topicValues);
  }
}