import {GroupError, State, MemberInfo, Params, ContractEvent} from './types.js';
import {Result, Spec, AssembledTransaction, Client as ContractClient, ClientOptions as ContractClientOptions, MethodOptions, ExternalExecutableRef} from '@stellar/stellar-sdk/contract';
import {Address, xdr} from '@stellar/stellar-sdk';

// eslint-disable-next-line @typescript-eslint/no-unsafe-declaration-merging -- intentional: Client is both the typed interface and the ContractClient subclass that dispatches its methods via Proxy.
export interface Client {
  /**
   * Lance livre: antecipa parcelas futuras para tentar a contemplação nesta assembleia.
   * Só quem está em dia e ainda não foi contemplado, até o saldo devedor, um por assembleia.
   */
  bid(args: { member: string | Address; amount: bigint }, options?: MethodOptions): Promise<AssembledTransaction<Result<null, GroupError>>>;
  /**
   * Paga a parcela da assembleia em andamento. A assinatura do membro cobre a chamada ao
   * cofre e a transferência do tBRL da conta dele.
   */
  pay(args: { member: string | Address }, options?: MethodOptions): Promise<AssembledTransaction<Result<null, GroupError>>>;
  join(args: { member: string | Address }, options?: MethodOptions): Promise<AssembledTransaction<Result<null, GroupError>>>;
  /**
   * Começa a primeira assembleia, com todas as cotas preenchidas e o sorteador escolhido.
   */
  start(options?: MethodOptions): Promise<AssembledTransaction<Result<null, GroupError>>>;
  state(options?: MethodOptions): Promise<AssembledTransaction<State>>;
  votes(args: { hash: Uint8Array }, options?: MethodOptions): Promise<AssembledTransaction<number>>;
  beacon(options?: MethodOptions): Promise<AssembledTransaction<string | null>>;
  member(args: { member: string | Address }, options?: MethodOptions): Promise<AssembledTransaction<MemberInfo | null>>;
  params(options?: MethodOptions): Promise<AssembledTransaction<Params>>;
  bidders(options?: MethodOptions): Promise<AssembledTransaction<Array<string>>>;
  members(options?: MethodOptions): Promise<AssembledTransaction<Array<string>>>;
  /**
   * Troca o código do grupo, no mesmo endereço e com o mesmo estado. Só o admin pede, e
   * só para um código aprovado pelos membros (antes da primeira adesão, sem membros, o
   * admin troca sozinho). Voltar a versão é outra troca, para o código antigo, que também
   * precisa estar aprovado. É o que o `ctg upgrade group` chama.
   */
  upgrade(args: { new_wasm_hash: Uint8Array }, options?: MethodOptions): Promise<AssembledTransaction<Result<null, GroupError>>>;
  version(options?: MethodOptions): Promise<AssembledTransaction<number>>;
  /**
   * Realiza a assembleia com a assinatura da rodada fixada no fechamento. Qualquer um
   * chama: o sorteador gravado confere a assinatura, e uma falsa derruba a chamada. A
   * primeira vaga vai por sorteio, a segunda pelo maior lance e as que sobrarem por novos
   * sorteios, cada uma só se o fundo comum livre cobrir a carta. Lances perdedores voltam
   * a quem os deu. Devolve os contemplados.
   */
  assemble(args: { point: Uint8Array }, options?: MethodOptions): Promise<AssembledTransaction<Result<Array<string>, GroupError>>>;
  /**
   * O grupo está usando exatamente este sorteador?
   */
  is_beacon(args: { beacon: string | Address }, options?: MethodOptions): Promise<AssembledTransaction<boolean>>;
  /**
   * Escolhe o sorteador. Antes da primeira adesão, o admin escolhe livremente (não há quem
   * vote); depois, só um contrato cujo código a maioria dos membros ativos aprovou. Mesmo
   * endereço de novo: nada muda (o `ctg wire` repete os passos a cada execução). A troca
   * não mexe numa assembleia já fechada, que guarda o sorteador do fechamento.
   */
  set_beacon(args: { beacon: string | Address }, options?: MethodOptions): Promise<AssembledTransaction<Result<null, GroupError>>>;
  /**
   * A maioria dos membros ativos aprovou este código?
   */
  is_approved(args: { hash: Uint8Array }, options?: MethodOptions): Promise<AssembledTransaction<boolean>>;
  /**
   * Retira o voto do membro.
   */
  revoke_code(args: { member: string | Address; hash: Uint8Array }, options?: MethodOptions): Promise<AssembledTransaction<Result<null, GroupError>>>;
  /**
   * Voto de um membro ativo a favor de um código (hash do WASM).
   */
  approve_code(args: { member: string | Address; hash: Uint8Array }, options?: MethodOptions): Promise<AssembledTransaction<Result<null, GroupError>>>;
  /**
   * Marca como inadimplente quem não pagou uma assembleia já encerrada para pagamento.
   * Qualquer um chama. A carta do inadimplente, se ainda não foi usada, é congelada.
   */
  mark_default(args: { member: string | Address }, options?: MethodOptions): Promise<AssembledTransaction<Result<null, GroupError>>>;
  /**
   * Fecha a assembleia depois do prazo. Qualquer um chama. Fixa a rodada do drand que vai
   * sortear (uma que ainda não saiu) e grava o sorteador vigente. Devolve a rodada.
   */
  close_assembly(options?: MethodOptions): Promise<AssembledTransaction<Result<bigint, GroupError>>>;
}

// eslint-disable-next-line @typescript-eslint/no-unsafe-declaration-merging -- intentional: Client is both the typed interface and the ContractClient subclass that dispatches its methods via Proxy.
export class Client extends ContractClient {
  constructor(public readonly options: ContractClientOptions) {
    super(
      new Spec(["AAAABQAAAAAAAAAAAAAABFBhaWQAAAABAAAABHBhaWQAAAADAAAAAAAAAAhhc3NlbWJseQAAAAQAAAABAAAAAAAAAAZtZW1iZXIAAAAAABMAAAABAAAAAAAAAAZjb21tb24AAAAAAAsAAAAAAAAAAg==", "AAAAAgAAAAAAAAAAAAAABVBoYXNlAAAAAAAABAAAAAAAAAAAAAAACk5vdFN0YXJ0ZWQAAAAAAAAAAAA3UmVjZWJlbmRvIHBhcmNlbGFzIGUgbGFuY2VzIGF0w6kgbyBwcmF6byBkYSBhc3NlbWJsZWlhLgAAAAAKQ29sbGVjdGluZwAAAAAAAQAAAFdGZWNoYWRhOiBlc3BlcmEgYSByb2RhZGEgZG8gZHJhbmQgKG7Dum1lcm8gZGEgcm9kYWRhLCBzb3J0ZWFkb3IgZ3JhdmFkbyBubyBmZWNoYW1lbnRvKS4AAAAAB0RyYXdpbmcAAAAAAgAAAAYAAAATAAAAAAAAAAAAAAAIRmluaXNoZWQ=", "AAAAAQAAAAAAAAAAAAAABVN0YXRlAAAAAAAAAwAAADxBc3NlbWJsZWlhIGVtIGFuZGFtZW50bywgYSBwYXJ0aXIgZGUgMSAoMCBhbnRlcyBkbyBpbsOtY2lvKS4AAAAIYXNzZW1ibHkAAAAEAAAAMUEgcGFydGlyIGRlIHF1YW5kbyBhIGFzc2VtYmxlaWEgcG9kZSBzZXIgZmVjaGFkYS4AAAAAAAAIZGVhZGxpbmUAAAAGAAAAAAAAAAVwaGFzZQAAAAAAB9AAAAAFUGhhc2UAAAA=", "AAAAAQAAAAAAAAAAAAAABlBhcmFtcwAAAAAABwAAAAAAAAAKYXNzZW1ibGllcwAAAAAABAAAAAAAAAAMY3JlZGl0X3ZhbHVlAAAACwAAAAAAAAAHZmVlX2JwcwAAAAAEAAAAAAAAAAtpbnN0YWxsbWVudAAAAAALAAAAAAAAAAttYXhfbWVtYmVycwAAAAAEAAAAAAAAAAtwZXJpb2Rfc2VjcwAAAAAGAAAAAAAAAAtyZXNlcnZlX2JwcwAAAAAE", "AAAABQAAAAAAAAAAAAAABkpvaW5lZAAAAAAAAQAAAAZqb2luZWQAAAAAAAEAAAAAAAAABm1lbWJlcgAAAAAAEwAAAAEAAAAC", "AAAABQAAAAAAAAAAAAAACENvZGVWb3RlAAAAAQAAAAljb2RlX3ZvdGUAAAAAAAADAAAAAAAAAARoYXNoAAAD7gAAACAAAAABAAAAAAAAAAZtZW1iZXIAAAAAABMAAAABAAAAAAAAAAdhcHByb3ZlAAAAAAEAAAAAAAAAAg==", "AAAABQAAAAAAAAAAAAAACFVwZ3JhZGVkAAAAAQAAAAh1cGdyYWRlZAAAAAEAAAAAAAAABGhhc2gAAAPuAAAAIAAAAAAAAAAA", "AAAABQAAAAAAAAAAAAAACUJlYWNvblNldAAAAAAAAAEAAAAKYmVhY29uX3NldAAAAAAAAQAAAAAAAAAGYmVhY29uAAAAAAATAAAAAAAAAAI=", "AAAABQAAAAAAAAAAAAAACUJpZFBsYWNlZAAAAAAAAAEAAAAKYmlkX3BsYWNlZAAAAAAAAwAAAAAAAAAIYXNzZW1ibHkAAAAEAAAAAQAAAAAAAAAGbWVtYmVyAAAAAAATAAAAAQAAAAAAAAAGYW1vdW50AAAAAAALAAAAAAAAAAI=", "AAAABQAAAAAAAAAAAAAACURlZmF1bHRlZAAAAAAAAAEAAAAJZGVmYXVsdGVkAAAAAAAAAgAAAAAAAAAGbWVtYmVyAAAAAAATAAAAAQAAAAAAAAANbGV0dGVyX2Zyb3plbgAAAAAAAAEAAAAAAAAAAg==", "AAAABAAAAAAAAAAAAAAACkdyb3VwRXJyb3IAAAAAABQAAABHQ8OzZGlnbyAoaGFzaCBkbyBXQVNNKSBzZW0gYSBhcHJvdmHDp8OjbyBkYSBtYWlvcmlhIGRvcyBtZW1icm9zIGF0aXZvcy4AAAAAC05vdEFwcHJvdmVkAAAAAAEAAAAAAAAACk5vdFN0YXJ0ZWQAAAAAAAIAAAAAAAAADkFscmVhZHlTdGFydGVkAAAAAAADAAAAAAAAAAlHcm91cEZ1bGwAAAAAAAAEAAAAAAAAAA1BbHJlYWR5TWVtYmVyAAAAAAAABQAAAAAAAAAJTm90TWVtYmVyAAAAAAAABgAAADNPIGdydXBvIHPDsyBjb21lw6dhIGNvbSB0b2RhcyBhcyBjb3RhcyBwcmVlbmNoaWRhcy4AAAAAB05vdEZ1bGwAAAAABwAAADBBIG9wZXJhw6fDo28gbsOjbyB2YWxlIG5lc3RhIGZhc2UgZGEgYXNzZW1ibGVpYS4AAAAKV3JvbmdQaGFzZQAAAAAACAAAAAAAAAALQWxyZWFkeVBhaWQAAAAACQAAADxGYWx0YSBwYWdhciBhIHBhcmNlbGEgZGVzdGEgYXNzZW1ibGVpYSAob3UgZGUgdW1hIGFudGVyaW9yKS4AAAAHTm90UGFpZAAAAAAKAAAAAAAAABNBbHJlYWR5Q29udGVtcGxhdGVkAAAAAAsAAAAfTyBsYW5jZSBwYXNzYSBkbyBzYWxkbyBkZXZlZG9yLgAAAAAKQmlkVG9vSGlnaAAAAAAADAAAAAAAAAAJQmlkRXhpc3RzAAAAAAAADQAAAChBIGFzc2VtYmxlaWEgYWluZGEgbsOjbyBjaGVnb3UgYW8gcHJhem8uAAAACFRvb0Vhcmx5AAAADgAAAAAAAAAJRGVmYXVsdGVkAAAAAAAADwAAAAAAAAAMTm90SW5EZWZhdWx0AAAAEAAAAAAAAAAMQWxyZWFkeVZvdGVkAAAAEQAAAAAAAAAITm90Vm90ZWQAAAASAAAAAAAAAAhOb0JlYWNvbgAAABMAAAAAAAAADUludmFsaWRBbW91bnQAAAAAAAAU", "AAAAAQAAAAAAAAAAAAAACk1lbWJlckluZm8AAAAAAAQAAAAAAAAADGNvbnRlbXBsYXRlZAAAAAEAAAAAAAAACWRlZmF1bHRlZAAAAAAAAAEAAAApUXVhbnRhcyBwYXJjZWxhcyAoYXNzZW1ibGVpYXMpIGrDoSBwYWdvdS4AAAAAAAAEcGFpZAAAAAQAAABRUGFydGUgZG8gZnVuZG8gY29tdW0gasOhIGFudGVjaXBhZGEgcG9yIGxhbmNlLCBkZXNjb250YWRhIGRhcyBwcsOzeGltYXMgcGFyY2VsYXMuAAAAAAAAB3ByZXBhaWQAAAAACw==", "AAAABQAAAAAAAAAAAAAADEFzc2VtYmx5SGVsZAAAAAEAAAANYXNzZW1ibHlfaGVsZAAAAAAAAAIAAAAAAAAACGFzc2VtYmx5AAAABAAAAAEAAAAAAAAACnJhbmRvbW5lc3MAAAAAA+4AAAAgAAAAAAAAAAI=", "AAAABQAAAAAAAAAAAAAADENvbnRlbXBsYXRlZAAAAAEAAAAMY29udGVtcGxhdGVkAAAAAwAAAAAAAAAIYXNzZW1ibHkAAAAEAAAAAQAAAAAAAAAGbWVtYmVyAAAAAAATAAAAAQAAABVgc29ydGVpb2Agb3UgYGxhbmNlYC4AAAAAAAACYnkAAAAAABEAAAAAAAAAAg==", "AAAABQAAAAAAAAAAAAAADkFzc2VtYmx5Q2xvc2VkAAAAAAABAAAAD2Fzc2VtYmx5X2Nsb3NlZAAAAAADAAAAAAAAAAhhc3NlbWJseQAAAAQAAAABAAAAAAAAAAVyb3VuZAAAAAAAAAYAAAAAAAAAAAAAAAZiZWFjb24AAAAAABMAAAAAAAAAAg==", "AAAABQAAAFlBIGNvbnRlbXBsYcOnw6NvIG7Do28gYWNvbnRlY2V1IHBvcnF1ZSBvIGZ1bmRvIGNvbXVtIGxpdnJlIG7Do28gY29icmlhIGEgY2FydGEgKGFydC4gMjMpLgAAAAAAAAAAAAAOTm90RW5vdWdoRnVuZHMAAAAAAAEAAAAQbm90X2Vub3VnaF9mdW5kcwAAAAIAAAAAAAAACGFzc2VtYmx5AAAABAAAAAEAAAAAAAAAAmJ5AAAAAAARAAAAAAAAAAI=", "AAAABQAAAEdWZXJzw6NvIDI6IHJlc3VtbyBkZSBjYWRhIGFzc2VtYmxlaWEgKHF1YW50b3MgZm9yYW0gY29udGVtcGxhZG9zIG5lbGEpLgAAAAAAAAAAD0Fzc2VtYmx5U3VtbWFyeQAAAAABAAAAEGFzc2VtYmx5X3N1bW1hcnkAAAACAAAAAAAAAAhhc3NlbWJseQAAAAQAAAABAAAAAAAAAAxjb250ZW1wbGF0ZWQAAAAEAAAAAAAAAAI=", "AAAAAAAAALJMYW5jZSBsaXZyZTogYW50ZWNpcGEgcGFyY2VsYXMgZnV0dXJhcyBwYXJhIHRlbnRhciBhIGNvbnRlbXBsYcOnw6NvIG5lc3RhIGFzc2VtYmxlaWEuClPDsyBxdWVtIGVzdMOhIGVtIGRpYSBlIGFpbmRhIG7Do28gZm9pIGNvbnRlbXBsYWRvLCBhdMOpIG8gc2FsZG8gZGV2ZWRvciwgdW0gcG9yIGFzc2VtYmxlaWEuAAAAAAADYmlkAAAAAAIAAAAAAAAABm1lbWJlcgAAAAAAEwAAAAAAAAAGYW1vdW50AAAAAAALAAAAAQAAA+kAAAACAAAH0AAAAApHcm91cEVycm9yAAA=", "AAAAAAAAAIRQYWdhIGEgcGFyY2VsYSBkYSBhc3NlbWJsZWlhIGVtIGFuZGFtZW50by4gQSBhc3NpbmF0dXJhIGRvIG1lbWJybyBjb2JyZSBhIGNoYW1hZGEgYW8KY29mcmUgZSBhIHRyYW5zZmVyw6puY2lhIGRvIHRCUkwgZGEgY29udGEgZGVsZS4AAAADcGF5AAAAAAEAAAAAAAAABm1lbWJlcgAAAAAAEwAAAAEAAAPpAAAAAgAAB9AAAAAKR3JvdXBFcnJvcgAA", "AAAAAAAAAAAAAAAEam9pbgAAAAEAAAAAAAAABm1lbWJlcgAAAAAAEwAAAAEAAAPpAAAAAgAAB9AAAAAKR3JvdXBFcnJvcgAA", "AAAAAAAAAFZDb21lw6dhIGEgcHJpbWVpcmEgYXNzZW1ibGVpYSwgY29tIHRvZGFzIGFzIGNvdGFzIHByZWVuY2hpZGFzIGUgbyBzb3J0ZWFkb3IgZXNjb2xoaWRvLgAAAAAABXN0YXJ0AAAAAAAAAAAAAAEAAAPpAAAAAgAAB9AAAAAKR3JvdXBFcnJvcgAA", "AAAAAAAAAAAAAAAFc3RhdGUAAAAAAAAAAAAAAQAAB9AAAAAFU3RhdGUAAAA=", "AAAAAAAAAAAAAAAFdm90ZXMAAAAAAAABAAAAAAAAAARoYXNoAAAD7gAAACAAAAABAAAABA==", "AAAAAAAAAAAAAAAGYmVhY29uAAAAAAAAAAAAAQAAA+gAAAAT", "AAAAAAAAAAAAAAAGbWVtYmVyAAAAAAABAAAAAAAAAAZtZW1iZXIAAAAAABMAAAABAAAD6AAAB9AAAAAKTWVtYmVySW5mbwAA", "AAAAAAAAAAAAAAAGcGFyYW1zAAAAAAAAAAAAAQAAB9AAAAAGUGFyYW1zAAA=", "AAAAAAAAAAAAAAAHYmlkZGVycwAAAAAAAAAAAQAAA+oAAAAT", "AAAAAAAAAAAAAAAHbWVtYmVycwAAAAAAAAAAAQAAA+oAAAAT", "AAAAAAAAAURUcm9jYSBvIGPDs2RpZ28gZG8gZ3J1cG8sIG5vIG1lc21vIGVuZGVyZcOnbyBlIGNvbSBvIG1lc21vIGVzdGFkby4gU8OzIG8gYWRtaW4gcGVkZSwgZQpzw7MgcGFyYSB1bSBjw7NkaWdvIGFwcm92YWRvIHBlbG9zIG1lbWJyb3MgKGFudGVzIGRhIHByaW1laXJhIGFkZXPDo28sIHNlbSBtZW1icm9zLCBvCmFkbWluIHRyb2NhIHNvemluaG8pLiBWb2x0YXIgYSB2ZXJzw6NvIMOpIG91dHJhIHRyb2NhLCBwYXJhIG8gY8OzZGlnbyBhbnRpZ28sIHF1ZSB0YW1iw6ltCnByZWNpc2EgZXN0YXIgYXByb3ZhZG8uIMOJIG8gcXVlIG8gYGN0ZyB1cGdyYWRlIGdyb3VwYCBjaGFtYS4AAAAHdXBncmFkZQAAAAABAAAAAAAAAA1uZXdfd2FzbV9oYXNoAAAAAAAD7gAAACAAAAABAAAD6QAAAAIAAAfQAAAACkdyb3VwRXJyb3IAAA==", "AAAAAAAAAAAAAAAHdmVyc2lvbgAAAAAAAAAAAQAAAAQ=", "AAAAAAAAAXhSZWFsaXphIGEgYXNzZW1ibGVpYSBjb20gYSBhc3NpbmF0dXJhIGRhIHJvZGFkYSBmaXhhZGEgbm8gZmVjaGFtZW50by4gUXVhbHF1ZXIgdW0KY2hhbWE6IG8gc29ydGVhZG9yIGdyYXZhZG8gY29uZmVyZSBhIGFzc2luYXR1cmEsIGUgdW1hIGZhbHNhIGRlcnJ1YmEgYSBjaGFtYWRhLiBBCnByaW1laXJhIHZhZ2EgdmFpIHBvciBzb3J0ZWlvLCBhIHNlZ3VuZGEgcGVsbyBtYWlvciBsYW5jZSBlIGFzIHF1ZSBzb2JyYXJlbSBwb3Igbm92b3MKc29ydGVpb3MsIGNhZGEgdW1hIHPDsyBzZSBvIGZ1bmRvIGNvbXVtIGxpdnJlIGNvYnJpciBhIGNhcnRhLiBMYW5jZXMgcGVyZGVkb3JlcyB2b2x0YW0KYSBxdWVtIG9zIGRldS4gRGV2b2x2ZSBvcyBjb250ZW1wbGFkb3MuAAAACGFzc2VtYmxlAAAAAQAAAAAAAAAFcG9pbnQAAAAAAAPuAAAAYAAAAAEAAAPpAAAD6gAAABMAAAfQAAAACkdyb3VwRXJyb3IAAA==", "AAAAAAAAAC9PIGdydXBvIGVzdMOhIHVzYW5kbyBleGF0YW1lbnRlIGVzdGUgc29ydGVhZG9yPwAAAAAJaXNfYmVhY29uAAAAAAAAAQAAAAAAAAAGYmVhY29uAAAAAAATAAAAAQAAAAE=", "AAAAAAAAAVZFc2NvbGhlIG8gc29ydGVhZG9yLiBBbnRlcyBkYSBwcmltZWlyYSBhZGVzw6NvLCBvIGFkbWluIGVzY29saGUgbGl2cmVtZW50ZSAobsOjbyBow6EgcXVlbQp2b3RlKTsgZGVwb2lzLCBzw7MgdW0gY29udHJhdG8gY3VqbyBjw7NkaWdvIGEgbWFpb3JpYSBkb3MgbWVtYnJvcyBhdGl2b3MgYXByb3ZvdS4gTWVzbW8KZW5kZXJlw6dvIGRlIG5vdm86IG5hZGEgbXVkYSAobyBgY3RnIHdpcmVgIHJlcGV0ZSBvcyBwYXNzb3MgYSBjYWRhIGV4ZWN1w6fDo28pLiBBIHRyb2NhCm7Do28gbWV4ZSBudW1hIGFzc2VtYmxlaWEgasOhIGZlY2hhZGEsIHF1ZSBndWFyZGEgbyBzb3J0ZWFkb3IgZG8gZmVjaGFtZW50by4AAAAAAApzZXRfYmVhY29uAAAAAAABAAAAAAAAAAZiZWFjb24AAAAAABMAAAABAAAD6QAAAAIAAAfQAAAACkdyb3VwRXJyb3IAAA==", "AAAAAAAAADJBIG1haW9yaWEgZG9zIG1lbWJyb3MgYXRpdm9zIGFwcm92b3UgZXN0ZSBjw7NkaWdvPwAAAAAAC2lzX2FwcHJvdmVkAAAAAAEAAAAAAAAABGhhc2gAAAPuAAAAIAAAAAEAAAAB", "AAAAAAAAABhSZXRpcmEgbyB2b3RvIGRvIG1lbWJyby4AAAALcmV2b2tlX2NvZGUAAAAAAgAAAAAAAAAGbWVtYmVyAAAAAAATAAAAAAAAAARoYXNoAAAD7gAAACAAAAABAAAD6QAAAAIAAAfQAAAACkdyb3VwRXJyb3IAAA==", "AAAAAAAAAD1Wb3RvIGRlIHVtIG1lbWJybyBhdGl2byBhIGZhdm9yIGRlIHVtIGPDs2RpZ28gKGhhc2ggZG8gV0FTTSkuAAAAAAAADGFwcHJvdmVfY29kZQAAAAIAAAAAAAAABm1lbWJlcgAAAAAAEwAAAAAAAAAEaGFzaAAAA+4AAAAgAAAAAQAAA+kAAAACAAAH0AAAAApHcm91cEVycm9yAAA=", "AAAAAAAAAKdNYXJjYSBjb21vIGluYWRpbXBsZW50ZSBxdWVtIG7Do28gcGFnb3UgdW1hIGFzc2VtYmxlaWEgasOhIGVuY2VycmFkYSBwYXJhIHBhZ2FtZW50by4KUXVhbHF1ZXIgdW0gY2hhbWEuIEEgY2FydGEgZG8gaW5hZGltcGxlbnRlLCBzZSBhaW5kYSBuw6NvIGZvaSB1c2FkYSwgw6kgY29uZ2VsYWRhLgAAAAAMbWFya19kZWZhdWx0AAAAAQAAAAAAAAAGbWVtYmVyAAAAAAATAAAAAQAAA+kAAAACAAAH0AAAAApHcm91cEVycm9yAAA=", "AAAAAAAAAAAAAAANX19jb25zdHJ1Y3RvcgAAAAAAAAsAAAAAAAAABWFkbWluAAAAAAAAEwAAAAAAAAAFdG9rZW4AAAAAAAATAAAAAAAAAAV2YXVsdAAAAAAAABMAAAAAAAAABmNyZWRpdAAAAAAAEwAAAAAAAAAMY3JlZGl0X3ZhbHVlAAAACwAAAAAAAAALaW5zdGFsbG1lbnQAAAAACwAAAAAAAAAHZmVlX2JwcwAAAAAEAAAAAAAAAAtyZXNlcnZlX2JwcwAAAAAEAAAAAAAAAAttYXhfbWVtYmVycwAAAAAEAAAAAAAAAAphc3NlbWJsaWVzAAAAAAAEAAAAAAAAAAtwZXJpb2Rfc2VjcwAAAAAGAAAAAA==", "AAAAAAAAAKZGZWNoYSBhIGFzc2VtYmxlaWEgZGVwb2lzIGRvIHByYXpvLiBRdWFscXVlciB1bSBjaGFtYS4gRml4YSBhIHJvZGFkYSBkbyBkcmFuZCBxdWUgdmFpCnNvcnRlYXIgKHVtYSBxdWUgYWluZGEgbsOjbyBzYWl1KSBlIGdyYXZhIG8gc29ydGVhZG9yIHZpZ2VudGUuIERldm9sdmUgYSByb2RhZGEuAAAAAAAOY2xvc2VfYXNzZW1ibHkAAAAAAAAAAAABAAAD6QAAAAYAAAfQAAAACkdyb3VwRXJyb3IAAA=="]),
      options
    );
  }

   static deploy<T = Client>(args: { admin: string | Address; token: string | Address; vault: string | Address; credit: string | Address; credit_value: bigint; installment: bigint; fee_bps: number; reserve_bps: number; max_members: number; assemblies: number; period_secs: bigint }, options: MethodOptions & Omit<ContractClientOptions, 'contractId'> & { salt?: Uint8Array; address?: string; } & ({ wasmHash: Uint8Array | string; format?: "hex" | "base64"; externalRef?: never; } | { externalRef: ExternalExecutableRef; wasmHash?: never; format?: never; })): Promise<AssembledTransaction<T>> {
    return ContractClient.deploy(args, options);
  }
  public readonly fromJson = {
    bid : this.txFromJson<Result<null, GroupError>>,  pay : this.txFromJson<Result<null, GroupError>>,  join : this.txFromJson<Result<null, GroupError>>,  start : this.txFromJson<Result<null, GroupError>>,  state : this.txFromJson<State>,  votes : this.txFromJson<number>,  beacon : this.txFromJson<string | null>,  member : this.txFromJson<MemberInfo | null>,  params : this.txFromJson<Params>,  bidders : this.txFromJson<Array<string>>,  members : this.txFromJson<Array<string>>,  upgrade : this.txFromJson<Result<null, GroupError>>,  version : this.txFromJson<number>,  assemble : this.txFromJson<Result<Array<string>, GroupError>>,  is_beacon : this.txFromJson<boolean>,  set_beacon : this.txFromJson<Result<null, GroupError>>,  is_approved : this.txFromJson<boolean>,  revoke_code : this.txFromJson<Result<null, GroupError>>,  approve_code : this.txFromJson<Result<null, GroupError>>,  mark_default : this.txFromJson<Result<null, GroupError>>,  close_assembly : this.txFromJson<Result<bigint, GroupError>>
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
   * Build a topics filter row for the "Paid" event, for use in `Api.EventFilter.topics` when calling `server.getEvents`. Omitted fields match any value.
   */
  paidEventFilter(topicValues?: { assembly?: number; member?: string | Address }): string[] {
    return this.spec.eventTopicFilter("Paid", topicValues);
  }
  /**
   * Build a topics filter row for the "Joined" event, for use in `Api.EventFilter.topics` when calling `server.getEvents`. Omitted fields match any value.
   */
  joinedEventFilter(topicValues?: { member?: string | Address }): string[] {
    return this.spec.eventTopicFilter("Joined", topicValues);
  }
  /**
   * Build a topics filter row for the "CodeVote" event, for use in `Api.EventFilter.topics` when calling `server.getEvents`. Omitted fields match any value.
   */
  codeVoteEventFilter(topicValues?: { hash?: Uint8Array; member?: string | Address }): string[] {
    return this.spec.eventTopicFilter("CodeVote", topicValues);
  }
  /**
   * Build a topics filter row for the "Upgraded" event, for use in `Api.EventFilter.topics` when calling `server.getEvents`. Omitted fields match any value.
   */
  upgradedEventFilter(): string[] {
    return this.spec.eventTopicFilter("Upgraded");
  }
  /**
   * Build a topics filter row for the "BeaconSet" event, for use in `Api.EventFilter.topics` when calling `server.getEvents`. Omitted fields match any value.
   */
  beaconSetEventFilter(): string[] {
    return this.spec.eventTopicFilter("BeaconSet");
  }
  /**
   * Build a topics filter row for the "BidPlaced" event, for use in `Api.EventFilter.topics` when calling `server.getEvents`. Omitted fields match any value.
   */
  bidPlacedEventFilter(topicValues?: { assembly?: number; member?: string | Address }): string[] {
    return this.spec.eventTopicFilter("BidPlaced", topicValues);
  }
  /**
   * Build a topics filter row for the "Defaulted" event, for use in `Api.EventFilter.topics` when calling `server.getEvents`. Omitted fields match any value.
   */
  defaultedEventFilter(topicValues?: { member?: string | Address }): string[] {
    return this.spec.eventTopicFilter("Defaulted", topicValues);
  }
  /**
   * Build a topics filter row for the "AssemblyHeld" event, for use in `Api.EventFilter.topics` when calling `server.getEvents`. Omitted fields match any value.
   */
  assemblyHeldEventFilter(topicValues?: { assembly?: number }): string[] {
    return this.spec.eventTopicFilter("AssemblyHeld", topicValues);
  }
  /**
   * Build a topics filter row for the "Contemplated" event, for use in `Api.EventFilter.topics` when calling `server.getEvents`. Omitted fields match any value.
   */
  contemplatedEventFilter(topicValues?: { assembly?: number; member?: string | Address }): string[] {
    return this.spec.eventTopicFilter("Contemplated", topicValues);
  }
  /**
   * Build a topics filter row for the "AssemblyClosed" event, for use in `Api.EventFilter.topics` when calling `server.getEvents`. Omitted fields match any value.
   */
  assemblyClosedEventFilter(topicValues?: { assembly?: number }): string[] {
    return this.spec.eventTopicFilter("AssemblyClosed", topicValues);
  }
  /**
   * Build a topics filter row for the "NotEnoughFunds" event, for use in `Api.EventFilter.topics` when calling `server.getEvents`. Omitted fields match any value.
   */
  notEnoughFundsEventFilter(topicValues?: { assembly?: number }): string[] {
    return this.spec.eventTopicFilter("NotEnoughFunds", topicValues);
  }
  /**
   * Build a topics filter row for the "AssemblySummary" event, for use in `Api.EventFilter.topics` when calling `server.getEvents`. Omitted fields match any value.
   */
  assemblySummaryEventFilter(topicValues?: { assembly?: number }): string[] {
    return this.spec.eventTopicFilter("AssemblySummary", topicValues);
  }
}