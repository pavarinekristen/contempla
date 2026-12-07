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
   * Congela uma carta ainda não usada (titular inadimplente). Só o grupo.
   */
  freeze(args: { holder: string | Address }, options?: MethodOptions): Promise<AssembledTransaction<Result<null, CreditError>>>;
  letter(args: { holder: string | Address }, options?: MethodOptions): Promise<AssembledTransaction<Letter | null>>;
  /**
   * O titular compra numa loja credenciada; o cofre paga a loja. Pode usar a carta em
   * partes, até o valor dela.
   */
  redeem(args: { holder: string | Address; store: string | Address; amount: bigint }, options?: MethodOptions): Promise<AssembledTransaction<Result<null, CreditError>>>;
  version(options?: MethodOptions): Promise<AssembledTransaction<number>>;
  is_wired(args: { group: string | Address }, options?: MethodOptions): Promise<AssembledTransaction<boolean>>;
  unfreeze(args: { holder: string | Address }, options?: MethodOptions): Promise<AssembledTransaction<Result<null, CreditError>>>;
  /**
   * Liga a carta ao grupo que pode emiti-la. Mesmo grupo de novo: nada muda.
   */
  set_group(args: { group: string | Address }, options?: MethodOptions): Promise<AssembledTransaction<Result<null, CreditError>>>;
}

// eslint-disable-next-line @typescript-eslint/no-unsafe-declaration-merging -- intentional: Client is both the typed interface and the ContractClient subclass that dispatches its methods via Proxy.
export class Client extends ContractClient {
  constructor(public readonly options: ContractClientOptions) {
    super(
      new Spec(["AAAAAQAAAAAAAAAAAAAABkxldHRlcgAAAAAAAwAAAAAAAAAGZnJvemVuAAAAAAABAAAAAAAAAAVzcGVudAAAAAAAAAsAAAAAAAAABXZhbHVlAAAAAAAACw==", "AAAABQAAAAAAAAAAAAAABklzc3VlZAAAAAAAAQAAAAZpc3N1ZWQAAAAAAAIAAAAAAAAABmhvbGRlcgAAAAAAEwAAAAEAAAAAAAAABXZhbHVlAAAAAAAACwAAAAAAAAAC", "AAAABQAAAAAAAAAAAAAACFJlZGVlbWVkAAAAAQAAAAhyZWRlZW1lZAAAAAMAAAAAAAAABmhvbGRlcgAAAAAAEwAAAAEAAAAAAAAABXN0b3JlAAAAAAAAEwAAAAEAAAAAAAAABmFtb3VudAAAAAAACwAAAAAAAAAC", "AAAABAAAAAAAAAAAAAAAC0NyZWRpdEVycm9yAAAAAAkAAAAnQSBjYXJ0YSBqw6EgZXN0w6EgbGlnYWRhIGEgb3V0cm8gZ3J1cG8uAAAAAApBbHJlYWR5U2V0AAAAAAABAAAALEZhbHRhIGxpZ2FyIGEgY2FydGEgYW8gZ3J1cG8gKG8gYGN0ZyB3aXJlYCkuAAAACE5vdFdpcmVkAAAAAgAAACFDYWRhIG1lbWJybyByZWNlYmUgdW1hIGNhcnRhIHPDsy4AAAAAAAAQQWxyZWFkeUhhc0xldHRlcgAAAAMAAAAAAAAACE5vTGV0dGVyAAAABAAAAAAAAAAGRnJvemVuAAAAAAAFAAAANEEgbG9qYSBuw6NvIGVzdMOhIG5vIGNhZGFzdHJvIGRlIGxvamFzIGNyZWRlbmNpYWRhcy4AAAANTm90QWNjcmVkaXRlZAAAAAAAAAYAAAAbTWFpcyBkbyBxdWUgcmVzdGEgbmEgY2FydGEuAAAAAAlPdmVyTGltaXQAAAAAAAAHAAAAQ0NhcnRhIGrDoSB1c2FkYSAoZW0gcGFydGUgb3Ugbm8gdG9kbykgbsOjbyBwb2RlIG1haXMgc2VyIGNvbmdlbGFkYS4AAAAAC0xldHRlckluVXNlAAAAAAgAAAAAAAAADUludmFsaWRBbW91bnQAAAAAAAAJ", "AAAABQAAAAAAAAAAAAAADUZyb3plbkNoYW5nZWQAAAAAAAABAAAADmZyb3plbl9jaGFuZ2VkAAAAAAACAAAAAAAAAAZob2xkZXIAAAAAABMAAAABAAAAAAAAAAZmcm96ZW4AAAAAAAEAAAAAAAAAAg==", "AAAAAAAAANdFbWl0ZSBhIGNhcnRhIGRvIGNvbnRlbXBsYWRvIGUgcmVzZXJ2YSBvIHZhbG9yIG5vIGNvZnJlLiBTw7MgbyBncnVwbyBjaGFtYSwgZSBvCmNvZnJlIHRhbWLDqW0gZXhpZ2UgYSBhc3NpbmF0dXJhIGRvIGdydXBvIHBhcmEgcmVzZXJ2YXI6IG8gZ3J1cG8gYSBkw6EgYW50ZXMgZGUgY2hhbWFyCmVzdGEgZnVuw6fDo28gKGBhdXRob3JpemVfYXNfY3VycmVudF9jb250cmFjdGApLgAAAAAFaXNzdWUAAAAAAAACAAAAAAAAAAZob2xkZXIAAAAAABMAAAAAAAAABXZhbHVlAAAAAAAACwAAAAEAAAPpAAAAAgAAB9AAAAALQ3JlZGl0RXJyb3IA", "AAAAAAAAAEdDb25nZWxhIHVtYSBjYXJ0YSBhaW5kYSBuw6NvIHVzYWRhICh0aXR1bGFyIGluYWRpbXBsZW50ZSkuIFPDsyBvIGdydXBvLgAAAAAGZnJlZXplAAAAAAABAAAAAAAAAAZob2xkZXIAAAAAABMAAAABAAAD6QAAAAIAAAfQAAAAC0NyZWRpdEVycm9yAA==", "AAAAAAAAAAAAAAAGbGV0dGVyAAAAAAABAAAAAAAAAAZob2xkZXIAAAAAABMAAAABAAAD6AAAB9AAAAAGTGV0dGVyAAA=", "AAAAAAAAAGxPIHRpdHVsYXIgY29tcHJhIG51bWEgbG9qYSBjcmVkZW5jaWFkYTsgbyBjb2ZyZSBwYWdhIGEgbG9qYS4gUG9kZSB1c2FyIGEgY2FydGEgZW0KcGFydGVzLCBhdMOpIG8gdmFsb3IgZGVsYS4AAAAGcmVkZWVtAAAAAAADAAAAAAAAAAZob2xkZXIAAAAAABMAAAAAAAAABXN0b3JlAAAAAAAAEwAAAAAAAAAGYW1vdW50AAAAAAALAAAAAQAAA+kAAAACAAAH0AAAAAtDcmVkaXRFcnJvcgA=", "AAAAAAAAAAAAAAAHdmVyc2lvbgAAAAAAAAAAAQAAAAQ=", "AAAAAAAAAAAAAAAIaXNfd2lyZWQAAAABAAAAAAAAAAVncm91cAAAAAAAABMAAAABAAAAAQ==", "AAAAAAAAAAAAAAAIdW5mcmVlemUAAAABAAAAAAAAAAZob2xkZXIAAAAAABMAAAABAAAD6QAAAAIAAAfQAAAAC0NyZWRpdEVycm9yAA==", "AAAAAAAAAEhMaWdhIGEgY2FydGEgYW8gZ3J1cG8gcXVlIHBvZGUgZW1pdGktbGEuIE1lc21vIGdydXBvIGRlIG5vdm86IG5hZGEgbXVkYS4AAAAJc2V0X2dyb3VwAAAAAAAAAQAAAAAAAAAFZ3JvdXAAAAAAAAATAAAAAQAAA+kAAAACAAAH0AAAAAtDcmVkaXRFcnJvcgA=", "AAAAAAAAAAAAAAANX19jb25zdHJ1Y3RvcgAAAAAAAAMAAAAAAAAABWFkbWluAAAAAAAAEwAAAAAAAAAFdmF1bHQAAAAAAAATAAAAAAAAAAhyZWdpc3RyeQAAABMAAAAA"]),
      options
    );
  }

   static deploy<T = Client>(args: { admin: string | Address; vault: string | Address; registry: string | Address }, options: MethodOptions & Omit<ContractClientOptions, 'contractId'> & { salt?: Uint8Array; address?: string; } & ({ wasmHash: Uint8Array | string; format?: "hex" | "base64"; externalRef?: never; } | { externalRef: ExternalExecutableRef; wasmHash?: never; format?: never; })): Promise<AssembledTransaction<T>> {
    return ContractClient.deploy(args, options);
  }
  public readonly fromJson = {
    issue : this.txFromJson<Result<null, CreditError>>,  freeze : this.txFromJson<Result<null, CreditError>>,  letter : this.txFromJson<Letter | null>,  redeem : this.txFromJson<Result<null, CreditError>>,  version : this.txFromJson<number>,  is_wired : this.txFromJson<boolean>,  unfreeze : this.txFromJson<Result<null, CreditError>>,  set_group : this.txFromJson<Result<null, CreditError>>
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
   * Build a topics filter row for the "FrozenChanged" event, for use in `Api.EventFilter.topics` when calling `server.getEvents`. Omitted fields match any value.
   */
  frozenChangedEventFilter(topicValues?: { holder?: string | Address }): string[] {
    return this.spec.eventTopicFilter("FrozenChanged", topicValues);
  }
}