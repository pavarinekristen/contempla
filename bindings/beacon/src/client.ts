import {BeaconError, ContractEvent} from './types.js';
import {Result, Spec, AssembledTransaction, Client as ContractClient, ClientOptions as ContractClientOptions, MethodOptions, ExternalExecutableRef} from '@stellar/stellar-sdk/contract';
import {xdr} from '@stellar/stellar-sdk';

// eslint-disable-next-line @typescript-eslint/no-unsafe-declaration-merging -- intentional: Client is both the typed interface and the ContractClient subclass that dispatches its methods via Proxy.
export interface Client {
  /**
   * Confere a assinatura da quicknet para `round` e devolve o número aleatório da rodada.
   * `point` é a assinatura descomprimida (x || y, 96 bytes); o drand a publica comprimida,
   * em 48 bytes, e `scripts/drand-round.mjs` faz a conversão.
   */
  verify(args: { round: bigint; point: Uint8Array }, options?: MethodOptions): Promise<AssembledTransaction<Result<Uint8Array, BeaconError>>>;
  version(options?: MethodOptions): Promise<AssembledTransaction<number>>;
  /**
   * A última rodada publicada até o instante `timestamp` (0 antes da gênese).
   */
  round_at(args: { timestamp: bigint }, options?: MethodOptions): Promise<AssembledTransaction<bigint>>;
  /**
   * Horário Unix em que a quicknet publica `round`.
   */
  publication_time(args: { round: bigint }, options?: MethodOptions): Promise<AssembledTransaction<bigint>>;
}

// eslint-disable-next-line @typescript-eslint/no-unsafe-declaration-merging -- intentional: Client is both the typed interface and the ContractClient subclass that dispatches its methods via Proxy.
export class Client extends ContractClient {
  constructor(public readonly options: ContractClientOptions) {
    super(
      new Spec(["AAAABQAAADxWZXJzw6NvIDI6IGNhZGEgcm9kYWRhIGNvbmZlcmlkYSBmaWNhIHJlZ2lzdHJhZGEgbnVtIGV2ZW50by4AAAAAAAAACFZlcmlmaWVkAAAAAQAAAAh2ZXJpZmllZAAAAAIAAAAAAAAABXJvdW5kAAAAAAAABgAAAAEAAAAAAAAACnJhbmRvbW5lc3MAAAAAA+4AAAAgAAAAAAAAAAA=", "AAAABAAAAAAAAAAAAAAAC0JlYWNvbkVycm9yAAAAAAIAAABKTyBwb250byDDqSB2w6FsaWRvLCBtYXMgbsOjbyDDqSBhIGFzc2luYXR1cmEgZGEgcXVpY2tuZXQgcGFyYSBlc3NhIHJvZGFkYS4AAAAAABBJbnZhbGlkU2lnbmF0dXJlAAAAAQAAAElPIHBvbnRvIG7Do28gw6kgdW0gcG9udG8gZGUgRzEgYmVtIGZvcm1hZG8sIG5hIGN1cnZhIGUgbm8gc3ViZ3J1cG8gY2VydG8uAAAAAAAADk1hbGZvcm1lZFBvaW50AAAAAAAC", "AAAAAAAAAOpDb25mZXJlIGEgYXNzaW5hdHVyYSBkYSBxdWlja25ldCBwYXJhIGByb3VuZGAgZSBkZXZvbHZlIG8gbsO6bWVybyBhbGVhdMOzcmlvIGRhIHJvZGFkYS4KYHBvaW50YCDDqSBhIGFzc2luYXR1cmEgZGVzY29tcHJpbWlkYSAoeCB8fCB5LCA5NiBieXRlcyk7IG8gZHJhbmQgYSBwdWJsaWNhIGNvbXByaW1pZGEsCmVtIDQ4IGJ5dGVzLCBlIGBzY3JpcHRzL2RyYW5kLXJvdW5kLm1qc2AgZmF6IGEgY29udmVyc8Ojby4AAAAAAAZ2ZXJpZnkAAAAAAAIAAAAAAAAABXJvdW5kAAAAAAAABgAAAAAAAAAFcG9pbnQAAAAAAAPuAAAAYAAAAAEAAAPpAAAD7gAAACAAAAfQAAAAC0JlYWNvbkVycm9yAA==", "AAAAAAAAAAAAAAAHdmVyc2lvbgAAAAAAAAAAAQAAAAQ=", "AAAAAAAAAExBIMO6bHRpbWEgcm9kYWRhIHB1YmxpY2FkYSBhdMOpIG8gaW5zdGFudGUgYHRpbWVzdGFtcGAgKDAgYW50ZXMgZGEgZ8OqbmVzZSkuAAAACHJvdW5kX2F0AAAAAQAAAAAAAAAJdGltZXN0YW1wAAAAAAAABgAAAAEAAAAG", "AAAAAAAAADBIb3LDoXJpbyBVbml4IGVtIHF1ZSBhIHF1aWNrbmV0IHB1YmxpY2EgYHJvdW5kYC4AAAAQcHVibGljYXRpb25fdGltZQAAAAEAAAAAAAAABXJvdW5kAAAAAAAABgAAAAEAAAAG"]),
      options
    );
  }

   static deploy<T = Client>(options: MethodOptions & Omit<ContractClientOptions, 'contractId'> & { salt?: Uint8Array; address?: string; } & ({ wasmHash: Uint8Array | string; format?: "hex" | "base64"; externalRef?: never; } | { externalRef: ExternalExecutableRef; wasmHash?: never; format?: never; })): Promise<AssembledTransaction<T>> {
    return ContractClient.deploy(null, options);
  }
  public readonly fromJson = {
    verify : this.txFromJson<Result<Uint8Array, BeaconError>>,  version : this.txFromJson<number>,  round_at : this.txFromJson<bigint>,  publication_time : this.txFromJson<bigint>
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
   * Build a topics filter row for the "Verified" event, for use in `Api.EventFilter.topics` when calling `server.getEvents`. Omitted fields match any value.
   */
  verifiedEventFilter(topicValues?: { round?: bigint }): string[] {
    return this.spec.eventTopicFilter("Verified", topicValues);
  }
}