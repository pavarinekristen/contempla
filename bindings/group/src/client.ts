import {GroupError, State, MemberInfo, Params, ContractEvent} from './types.js';
import {Result, Spec, AssembledTransaction, Client as ContractClient, ClientOptions as ContractClientOptions, MethodOptions, ExternalExecutableRef} from '@stellar/stellar-sdk/contract';
import {Address, xdr} from '@stellar/stellar-sdk';

// eslint-disable-next-line @typescript-eslint/no-unsafe-declaration-merging -- intentional: Client is both the typed interface and the ContractClient subclass that dispatches its methods via Proxy.
export interface Client {
  /**
   * Lance livre: antecipa parcelas futuras para tentar a contemplação nesta assembleia.
   * Só quem está em dia e ainda não foi contemplado, até o saldo devedor, um por assembleia.
   * Um lance de assembleia passada que não foi retirado volta a quem o deu antes do novo.
   */
  bid(args: { member: string | Address; amount: bigint }, options?: MethodOptions): Promise<AssembledTransaction<Result<null, GroupError>>>;
  /**
   * Paga a próxima parcela devida: a da assembleia em andamento ou, para quem atrasou, a
   * mais antiga em aberto. A assinatura do membro cobre a chamada ao cofre e a transferência
   * do tBRL da conta dele. Quem estava inadimplente e quita o que devia sai da
   * inadimplência, e a carta dele, se houver, é descongelada (se o fundo cobrir o saldo).
   */
  pay(args: { member: string | Address }, options?: MethodOptions): Promise<AssembledTransaction<Result<null, GroupError>>>;
  join(args: { member: string | Address }, options?: MethodOptions): Promise<AssembledTransaction<Result<null, GroupError>>>;
  /**
   * A parte da sobra de cada membro que pagou tudo (0 antes do acerto).
   */
  share(options?: MethodOptions): Promise<AssembledTransaction<bigint>>;
  /**
   * Começa a primeira assembleia, com todas as cotas preenchidas e o sorteador escolhido.
   */
  start(options?: MethodOptions): Promise<AssembledTransaction<Result<null, GroupError>>>;
  state(options?: MethodOptions): Promise<AssembledTransaction<State>>;
  votes(args: { purpose: number; hash: Uint8Array }, options?: MethodOptions): Promise<AssembledTransaction<number>>;
  beacon(options?: MethodOptions): Promise<AssembledTransaction<string | null>>;
  /**
   * O admin convida quem pode entrar (a adesão, que numa administradora passa por análise).
   */
  invite(args: { member: string | Address }, options?: MethodOptions): Promise<AssembledTransaction<Result<null, GroupError>>>;
  member(args: { member: string | Address }, options?: MethodOptions): Promise<AssembledTransaction<MemberInfo | null>>;
  params(options?: MethodOptions): Promise<AssembledTransaction<Params>>;
  /**
   * Antes do início, o admin pode tirar um convite ou um membro (por exemplo, quem ocupou a
   * cota e sumiu).
   */
  remove(args: { member: string | Address }, options?: MethodOptions): Promise<AssembledTransaction<Result<null, GroupError>>>;
  /**
   * Acerto final do grupo encerrado (Lei 11.795/2008, art. 32): fixa a parte de cada um que
   * pagou todas as parcelas e não está inadimplente, em partes iguais do fundo de reserva
   * e do fundo comum que sobrou. Qualquer um chama, uma vez; cada membro resgata a sua com
   * `claim_share`. Cartas ainda não usadas continuam reservadas e valendo. Inadimplências
   * precisam ser marcadas antes: o que uma carta congelada liberar depois fica no cofre.
   * Devolve a parte de cada um.
   */
  settle(options?: MethodOptions): Promise<AssembledTransaction<Result<bigint, GroupError>>>;
  /**
   * Quem deu lance na assembleia em andamento.
   */
  bidders(options?: MethodOptions): Promise<AssembledTransaction<Array<string>>>;
  members(options?: MethodOptions): Promise<AssembledTransaction<Array<string>>>;
  /**
   * Troca o código do grupo, no mesmo endereço e com o mesmo estado. Só o admin pede, e
   * só para um código aprovado pelos membros para essa finalidade; os votos são consumidos.
   * Antes do primeiro membro, o admin troca sozinho. Bloqueado enquanto uma assembleia
   * espera a rodada do sorteio. Voltar a versão é outra troca, com votos novos. É o que o
   * `ctg upgrade group` chama.
   */
  upgrade(args: { new_wasm_hash: Uint8Array }, options?: MethodOptions): Promise<AssembledTransaction<Result<null, GroupError>>>;
  version(options?: MethodOptions): Promise<AssembledTransaction<number>>;
  /**
   * Realiza a assembleia com a assinatura da rodada fixada no fechamento. Qualquer um
   * chama: o sorteador gravado confere a assinatura, e uma falsa derruba a chamada. A
   * primeira vaga vai por sorteio, a segunda pelo maior lance e as que sobrarem por novos
   * sorteios, cada uma só se o fundo comum livre cobrir a carta. Lances perdedores ficam
   * em custódia no cofre até quem os deu retirar (`withdraw_bid`). Devolve os contemplados.
   */
  assemble(args: { point: Uint8Array }, options?: MethodOptions): Promise<AssembledTransaction<Result<Array<string>, GroupError>>>;
  /**
   * O grupo está ligado exatamente a esta moeda, este cofre e esta carta (as ligações do
   * construtor), e o cofre tem a mesma moeda e o mesmo valor de carta do grupo?
   */
  is_wired(args: { token: string | Address; vault: string | Address; credit: string | Address }, options?: MethodOptions): Promise<AssembledTransaction<boolean>>;
  /**
   * O grupo está usando exatamente este sorteador?
   */
  is_beacon(args: { beacon: string | Address }, options?: MethodOptions): Promise<AssembledTransaction<boolean>>;
  is_invited(args: { member: string | Address }, options?: MethodOptions): Promise<AssembledTransaction<boolean>>;
  /**
   * Se a rodada fixada não foi entregue em DRAW_TIMEOUT_SECS, qualquer um fixa uma nova
   * rodada futura, com o sorteador vigente (que, depois do limite, pode ter sido trocado).
   */
  retry_draw(options?: MethodOptions): Promise<AssembledTransaction<Result<bigint, GroupError>>>;
  /**
   * Escolhe o sorteador. Antes do primeiro membro, o admin escolhe livremente (é o primeiro
   * `ctg wire`); depois, só um contrato cujo código a maioria dos membros ativos aprovou
   * para esta finalidade, e os votos são consumidos. Mesmo endereço de novo: nada muda (o
   * wire repete os passos). Bloqueado enquanto uma assembleia espera a rodada do sorteio,
   * salvo se a espera passou do limite.
   */
  set_beacon(args: { beacon: string | Address }, options?: MethodOptions): Promise<AssembledTransaction<Result<null, GroupError>>>;
  /**
   * Paga a um membro que pagou tudo a parte dele da sobra, uma vez só. Qualquer um chama
   * (o dinheiro vai sempre para o membro).
   */
  claim_share(args: { member: string | Address }, options?: MethodOptions): Promise<AssembledTransaction<Result<bigint, GroupError>>>;
  has_claimed(args: { member: string | Address }, options?: MethodOptions): Promise<AssembledTransaction<boolean>>;
  /**
   * A maioria dos membros ativos aprovou este código para esta finalidade?
   */
  is_approved(args: { purpose: number; hash: Uint8Array }, options?: MethodOptions): Promise<AssembledTransaction<boolean>>;
  /**
   * Retira o voto do membro.
   */
  revoke_code(args: { member: string | Address; purpose: number; hash: Uint8Array }, options?: MethodOptions): Promise<AssembledTransaction<Result<null, GroupError>>>;
  /**
   * Voto de um membro ativo a favor de um código (hash do WASM) para uma finalidade:
   * PURPOSE_UPGRADE (1), atualizar o grupo; PURPOSE_BEACON (2), trocar o sorteador.
   */
  approve_code(args: { member: string | Address; purpose: number; hash: Uint8Array }, options?: MethodOptions): Promise<AssembledTransaction<Result<null, GroupError>>>;
  /**
   * Marca como inadimplente quem não pagou uma assembleia já encerrada para pagamento.
   * Qualquer um chama. A carta do inadimplente é congelada, mesmo usada em parte, e o que
   * restava reservado volta ao fundo comum livre.
   */
  mark_default(args: { member: string | Address }, options?: MethodOptions): Promise<AssembledTransaction<Result<null, GroupError>>>;
  /**
   * Devolve a quem o deu um lance que não venceu (de uma assembleia já realizada). Cada um
   * retira o seu: a assembleia não devolve lance por lance, o que, com muitos lances,
   * passaria do limite de uma transação. O lance da assembleia em andamento fica até ela.
   */
  withdraw_bid(args: { member: string | Address }, options?: MethodOptions): Promise<AssembledTransaction<Result<bigint, GroupError>>>;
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
      new Spec(["AAAABQAAAAAAAAAAAAAABFBhaWQAAAABAAAABHBhaWQAAAADAAAAAAAAAAtpbnN0YWxsbWVudAAAAAAEAAAAAQAAAAAAAAAGbWVtYmVyAAAAAAATAAAAAQAAAAAAAAAGY29tbW9uAAAAAAALAAAAAAAAAAI=", "AAAAAgAAAAAAAAAAAAAABVBoYXNlAAAAAAAABQAAAAAAAAAAAAAACk5vdFN0YXJ0ZWQAAAAAAAAAAAA3UmVjZWJlbmRvIHBhcmNlbGFzIGUgbGFuY2VzIGF0w6kgbyBwcmF6byBkYSBhc3NlbWJsZWlhLgAAAAAKQ29sbGVjdGluZwAAAAAAAQAAAFdGZWNoYWRhOiBlc3BlcmEgYSByb2RhZGEgZG8gZHJhbmQgKG7Dum1lcm8gZGEgcm9kYWRhLCBzb3J0ZWFkb3IgZ3JhdmFkbyBubyBmZWNoYW1lbnRvKS4AAAAAB0RyYXdpbmcAAAAAAgAAAAYAAAATAAAAAAAAADZUb2RhcyBhcyBhc3NlbWJsZWlhcyByZWFsaXphZGFzOyBmYWx0YSBvIGFjZXJ0byBmaW5hbC4AAAAAAAhGaW5pc2hlZAAAAAAAAAAlU29icmEgZGl2aWRpZGEgZW50cmUgcXVlbSBwYWdvdSB0dWRvLgAAAAAAAAdTZXR0bGVkAA==", "AAAAAQAAAAAAAAAAAAAABVN0YXRlAAAAAAAABAAAADxBc3NlbWJsZWlhIGVtIGFuZGFtZW50bywgYSBwYXJ0aXIgZGUgMSAoMCBhbnRlcyBkbyBpbsOtY2lvKS4AAAAIYXNzZW1ibHkAAAAEAAAAQlF1YW5kbyBhIGFzc2VtYmxlaWEgZW0gc29ydGVpbyBmb2kgZmVjaGFkYSAob3UgYSByb2RhZGEgcmVmaXhhZGEpLgAAAAAACWNsb3NlZF9hdAAAAAAAAAYAAAAxQSBwYXJ0aXIgZGUgcXVhbmRvIGEgYXNzZW1ibGVpYSBwb2RlIHNlciBmZWNoYWRhLgAAAAAAAAhkZWFkbGluZQAAAAYAAAAAAAAABXBoYXNlAAAAAAAH0AAAAAVQaGFzZQAAAA==", "AAAAAQAAADdBIGNhcnRhIGRlIGNyw6lkaXRvLCBjb21vIG8gY29udHJhdG8gYGNyZWRpdGAgYSBndWFyZGEuAAAAAAAAAAAGTGV0dGVyAAAAAAADAAAAAAAAAAZmcm96ZW4AAAAAAAEAAAAAAAAABXNwZW50AAAAAAAACwAAAAAAAAAFdmFsdWUAAAAAAAAL", "AAAAAQAAAAAAAAAAAAAABlBhcmFtcwAAAAAABwAAAAAAAAAKYXNzZW1ibGllcwAAAAAABAAAAAAAAAAMY3JlZGl0X3ZhbHVlAAAACwAAAAAAAAAHZmVlX2JwcwAAAAAEAAAAAAAAAAtpbnN0YWxsbWVudAAAAAALAAAAAAAAAAttYXhfbWVtYmVycwAAAAAEAAAAAAAAAAtwZXJpb2Rfc2VjcwAAAAAGAAAAAAAAAAtyZXNlcnZlX2JwcwAAAAAE", "AAAABQAAAAAAAAAAAAAABkpvaW5lZAAAAAAAAQAAAAZqb2luZWQAAAAAAAEAAAAAAAAABm1lbWJlcgAAAAAAEwAAAAEAAAAC", "AAAABQAAAAAAAAAAAAAAB0ludml0ZWQAAAAAAQAAAAdpbnZpdGVkAAAAAAEAAAAAAAAABm1lbWJlcgAAAAAAEwAAAAEAAAAC", "AAAABQAAAAAAAAAAAAAAB1JlbW92ZWQAAAAAAQAAAAdyZW1vdmVkAAAAAAEAAAAAAAAABm1lbWJlcgAAAAAAEwAAAAEAAAAC", "AAAABQAAAAAAAAAAAAAACENvZGVWb3RlAAAAAQAAAAljb2RlX3ZvdGUAAAAAAAAEAAAAAAAAAAdwdXJwb3NlAAAAAAQAAAABAAAAAAAAAARoYXNoAAAD7gAAACAAAAABAAAAAAAAAAZtZW1iZXIAAAAAABMAAAAAAAAAAAAAAAdhcHByb3ZlAAAAAAEAAAAAAAAAAg==", "AAAABQAAAAAAAAAAAAAACFVwZ3JhZGVkAAAAAQAAAAh1cGdyYWRlZAAAAAEAAAAAAAAABGhhc2gAAAPuAAAAIAAAAAAAAAAA", "AAAABQAAAAAAAAAAAAAACUJlYWNvblNldAAAAAAAAAEAAAAKYmVhY29uX3NldAAAAAAAAQAAAAAAAAAGYmVhY29uAAAAAAATAAAAAAAAAAI=", "AAAABQAAAAAAAAAAAAAACUJpZFBsYWNlZAAAAAAAAAEAAAAKYmlkX3BsYWNlZAAAAAAAAwAAAAAAAAAIYXNzZW1ibHkAAAAEAAAAAQAAAAAAAAAGbWVtYmVyAAAAAAATAAAAAQAAAAAAAAAGYW1vdW50AAAAAAALAAAAAAAAAAI=", "AAAABQAAAAAAAAAAAAAACURlZmF1bHRlZAAAAAAAAAEAAAAJZGVmYXVsdGVkAAAAAAAAAgAAAAAAAAAGbWVtYmVyAAAAAAATAAAAAQAAAAAAAAANbGV0dGVyX2Zyb3plbgAAAAAAAAEAAAAAAAAAAg==", "AAAABAAAAAAAAAAAAAAACkdyb3VwRXJyb3IAAAAAABsAAABcQ8OzZGlnbyAoaGFzaCBkbyBXQVNNKSBzZW0gYSBhcHJvdmHDp8OjbyBkYSBtYWlvcmlhIGRvcyBtZW1icm9zIGF0aXZvcyBwYXJhIGVzc2EgZmluYWxpZGFkZS4AAAALTm90QXBwcm92ZWQAAAAAAQAAAAAAAAAKTm90U3RhcnRlZAAAAAAAAgAAAAAAAAAOQWxyZWFkeVN0YXJ0ZWQAAAAAAAMAAAAAAAAACUdyb3VwRnVsbAAAAAAAAAQAAAAAAAAADUFscmVhZHlNZW1iZXIAAAAAAAAFAAAAAAAAAAlOb3RNZW1iZXIAAAAAAAAGAAAAM08gZ3J1cG8gc8OzIGNvbWXDp2EgY29tIHRvZGFzIGFzIGNvdGFzIHByZWVuY2hpZGFzLgAAAAAHTm90RnVsbAAAAAAHAAAAK0Egb3BlcmHDp8OjbyBuw6NvIHZhbGUgbmVzdGEgZmFzZSBkbyBncnVwby4AAAAACldyb25nUGhhc2UAAAAAAAgAAABCVG9kYXMgYXMgcGFyY2VsYXMgYXTDqSBhIGFzc2VtYmxlaWEgZW0gYW5kYW1lbnRvIGrDoSBlc3TDo28gcGFnYXMuAAAAAAALQWxyZWFkeVBhaWQAAAAACQAAADxGYWx0YSBwYWdhciBhIHBhcmNlbGEgZGVzdGEgYXNzZW1ibGVpYSAob3UgZGUgdW1hIGFudGVyaW9yKS4AAAAHTm90UGFpZAAAAAAKAAAAAAAAABNBbHJlYWR5Q29udGVtcGxhdGVkAAAAAAsAAAAfTyBsYW5jZSBwYXNzYSBkbyBzYWxkbyBkZXZlZG9yLgAAAAAKQmlkVG9vSGlnaAAAAAAADAAAAFZKw6EgaMOhIGxhbmNlIGRlc3RlIG1lbWJybyBuZXN0YSBhc3NlbWJsZWlhIChlIGVsZSBzw7MgcG9kZSBzZXIgcmV0aXJhZG8gZGVwb2lzIGRlbGEpLgAAAAAACUJpZEV4aXN0cwAAAAAAAA0AAABPQWluZGEgbsOjbyBjaGVnb3UgYSBob3JhIChwcmF6byBkYSBhc3NlbWJsZWlhIG91IGRhIG5vdmEgdGVudGF0aXZhIGRlIHNvcnRlaW8pLgAAAAAIVG9vRWFybHkAAAAOAAAAAAAAAAlEZWZhdWx0ZWQAAAAAAAAPAAAAAAAAAAxOb3RJbkRlZmF1bHQAAAAQAAAAAAAAAAxBbHJlYWR5Vm90ZWQAAAARAAAAAAAAAAhOb3RWb3RlZAAAABIAAAAAAAAACE5vQmVhY29uAAAAEwAAAAAAAAANSW52YWxpZEFtb3VudAAAAAAAABQAAAApU8OzIGVudHJhIG5vIGdydXBvIHF1ZW0gbyBhZG1pbiBjb252aWRvdS4AAAAAAAAKTm90SW52aXRlZAAAAAAAFQAAAFNGaW5hbGlkYWRlIGRlIHZvdG8gZGVzY29uaGVjaWRhICh1c2UgMSBwYXJhIGF0dWFsaXphciBvIGdydXBvLCAyIHBhcmEgbyBzb3J0ZWFkb3IpLgAAAAAOVW5rbm93blB1cnBvc2UAAAAAABYAAAA6TmluZ3XDqW0gY29tIHRvZGFzIGFzIHBhcmNlbGFzIHBhZ2FzIHBhcmEgcmVjZWJlciBhIHNvYnJhLgAAAAAAD05vdGhpbmdUb1NldHRsZQAAAAAXAAAAQk8gY29mcmUgbsOjbyB0ZW0gbyBtZXNtbyB2YWxvciBkZSBjYXJ0YSBvdSBhIG1lc21hIG1vZWRhIGRvIGdydXBvLgAAAAAADU1pc2NvbmZpZ3VyZWQAAAAAAAAYAAAAME5lbmh1bSBsYW5jZSBkZSBhc3NlbWJsZWlhIHBhc3NhZGEgcGFyYSByZXRpcmFyLgAAAA9Ob0JpZFRvV2l0aGRyYXcAAAAAGQAAACtBIHBhcnRlIGRhIHNvYnJhIGRlc3RlIG1lbWJybyBqw6EgZm9pIHBhZ2EuAAAAAA5BbHJlYWR5Q2xhaW1lZAAAAAAAGgAAAJNQYXLDom1ldHJvcyBkbyBncnVwbyBmb3JhIGRvcyBsaW1pdGVzICh2YWxvcmVzIHBvc2l0aXZvcywgdGF4YXMgYXTDqSAxMDAlLCBhdMOpCk1BWF9NRU1CRVJTIGNvdGFzIGUgYXTDqSBNQVhfU0xPVFMgY29udGVtcGxhw6fDtWVzIHBvciBhc3NlbWJsZWlhKS4AAAAADUludmFsaWRQYXJhbXMAAAAAAAAb", "AAAAAQAAAAAAAAAAAAAACk1lbWJlckluZm8AAAAAAAQAAAAAAAAADGNvbnRlbXBsYXRlZAAAAAEAAAAAAAAACWRlZmF1bHRlZAAAAAAAAAEAAAApUXVhbnRhcyBwYXJjZWxhcyAoYXNzZW1ibGVpYXMpIGrDoSBwYWdvdS4AAAAAAAAEcGFpZAAAAAQAAABRUGFydGUgZG8gZnVuZG8gY29tdW0gasOhIGFudGVjaXBhZGEgcG9yIGxhbmNlLCBkZXNjb250YWRhIGRhcyBwcsOzeGltYXMgcGFyY2VsYXMuAAAAAAAAB3ByZXBhaWQAAAAACw==", "AAAABQAAAAAAAAAAAAAAC0RyYXdSZXRyaWVkAAAAAAEAAAAMZHJhd19yZXRyaWVkAAAAAwAAAAAAAAAIYXNzZW1ibHkAAAAEAAAAAQAAAAAAAAAFcm91bmQAAAAAAAAGAAAAAAAAAAAAAAAGYmVhY29uAAAAAAATAAAAAAAAAAI=", "AAAABQAAADRPIG1lbWJybyBwYWdvdSBvIHF1ZSBkZXZpYSBlIHNhaXUgZGEgaW5hZGltcGzDqm5jaWEuAAAAAAAAAAtSZWd1bGFyaXplZAAAAAABAAAAC3JlZ3VsYXJpemVkAAAAAAIAAAAAAAAABm1lbWJlcgAAAAAAEwAAAAEAAAAAAAAAD2xldHRlcl91bmZyb3plbgAAAAABAAAAAAAAAAI=", "AAAABQAAAAAAAAAAAAAADEFzc2VtYmx5SGVsZAAAAAEAAAANYXNzZW1ibHlfaGVsZAAAAAAAAAIAAAAAAAAACGFzc2VtYmx5AAAABAAAAAEAAAAAAAAACnJhbmRvbW5lc3MAAAAAA+4AAAAgAAAAAAAAAAI=", "AAAABQAAAC1VbSBsYW5jZSBxdWUgbsOjbyB2ZW5jZXUgdm9sdG91IGEgcXVlbSBvIGRldS4AAAAAAAAAAAAADEJpZFdpdGhkcmF3bgAAAAEAAAANYmlkX3dpdGhkcmF3bgAAAAAAAAIAAAAAAAAABm1lbWJlcgAAAAAAEwAAAAEAAAAAAAAABmFtb3VudAAAAAAACwAAAAAAAAAC", "AAAABQAAAAAAAAAAAAAADENvbnRlbXBsYXRlZAAAAAEAAAAMY29udGVtcGxhdGVkAAAAAwAAAAAAAAAIYXNzZW1ibHkAAAAEAAAAAQAAAAAAAAAGbWVtYmVyAAAAAAATAAAAAQAAABVgc29ydGVpb2Agb3UgYGxhbmNlYC4AAAAAAAACYnkAAAAAABEAAAAAAAAAAg==", "AAAABQAAAAAAAAAAAAAADEdyb3VwU2V0dGxlZAAAAAEAAAANZ3JvdXBfc2V0dGxlZAAAAAAAAAIAAAAAAAAABXNoYXJlAAAAAAAACwAAAAAAAAAAAAAAB21lbWJlcnMAAAAABAAAAAAAAAAC", "AAAABQAAAAAAAAAAAAAADFNoYXJlQ2xhaW1lZAAAAAEAAAANc2hhcmVfY2xhaW1lZAAAAAAAAAIAAAAAAAAABm1lbWJlcgAAAAAAEwAAAAEAAAAAAAAABXNoYXJlAAAAAAAACwAAAAAAAAAC", "AAAABQAAAAAAAAAAAAAADkFzc2VtYmx5Q2xvc2VkAAAAAAABAAAAD2Fzc2VtYmx5X2Nsb3NlZAAAAAADAAAAAAAAAAhhc3NlbWJseQAAAAQAAAABAAAAAAAAAAVyb3VuZAAAAAAAAAYAAAAAAAAAAAAAAAZiZWFjb24AAAAAABMAAAAAAAAAAg==", "AAAABQAAAFlBIGNvbnRlbXBsYcOnw6NvIG7Do28gYWNvbnRlY2V1IHBvcnF1ZSBvIGZ1bmRvIGNvbXVtIGxpdnJlIG7Do28gY29icmlhIGEgY2FydGEgKGFydC4gMjMpLgAAAAAAAAAAAAAOTm90RW5vdWdoRnVuZHMAAAAAAAEAAAAQbm90X2Vub3VnaF9mdW5kcwAAAAIAAAAAAAAACGFzc2VtYmx5AAAABAAAAAEAAAAAAAAAAmJ5AAAAAAARAAAAAAAAAAI=", "AAAABQAAAEdWZXJzw6NvIDI6IHJlc3VtbyBkZSBjYWRhIGFzc2VtYmxlaWEgKHF1YW50b3MgZm9yYW0gY29udGVtcGxhZG9zIG5lbGEpLgAAAAAAAAAAD0Fzc2VtYmx5U3VtbWFyeQAAAAABAAAAEGFzc2VtYmx5X3N1bW1hcnkAAAACAAAAAAAAAAhhc3NlbWJseQAAAAQAAAABAAAAAAAAAAxjb250ZW1wbGF0ZWQAAAAEAAAAAAAAAAI=", "AAAAAAAAAQlMYW5jZSBsaXZyZTogYW50ZWNpcGEgcGFyY2VsYXMgZnV0dXJhcyBwYXJhIHRlbnRhciBhIGNvbnRlbXBsYcOnw6NvIG5lc3RhIGFzc2VtYmxlaWEuClPDsyBxdWVtIGVzdMOhIGVtIGRpYSBlIGFpbmRhIG7Do28gZm9pIGNvbnRlbXBsYWRvLCBhdMOpIG8gc2FsZG8gZGV2ZWRvciwgdW0gcG9yIGFzc2VtYmxlaWEuClVtIGxhbmNlIGRlIGFzc2VtYmxlaWEgcGFzc2FkYSBxdWUgbsOjbyBmb2kgcmV0aXJhZG8gdm9sdGEgYSBxdWVtIG8gZGV1IGFudGVzIGRvIG5vdm8uAAAAAAAAA2JpZAAAAAACAAAAAAAAAAZtZW1iZXIAAAAAABMAAAAAAAAABmFtb3VudAAAAAAACwAAAAEAAAPpAAAAAgAAB9AAAAAKR3JvdXBFcnJvcgAA", "AAAAAAAAAVJQYWdhIGEgcHLDs3hpbWEgcGFyY2VsYSBkZXZpZGE6IGEgZGEgYXNzZW1ibGVpYSBlbSBhbmRhbWVudG8gb3UsIHBhcmEgcXVlbSBhdHJhc291LCBhCm1haXMgYW50aWdhIGVtIGFiZXJ0by4gQSBhc3NpbmF0dXJhIGRvIG1lbWJybyBjb2JyZSBhIGNoYW1hZGEgYW8gY29mcmUgZSBhIHRyYW5zZmVyw6puY2lhCmRvIHRCUkwgZGEgY29udGEgZGVsZS4gUXVlbSBlc3RhdmEgaW5hZGltcGxlbnRlIGUgcXVpdGEgbyBxdWUgZGV2aWEgc2FpIGRhCmluYWRpbXBsw6puY2lhLCBlIGEgY2FydGEgZGVsZSwgc2UgaG91dmVyLCDDqSBkZXNjb25nZWxhZGEgKHNlIG8gZnVuZG8gY29icmlyIG8gc2FsZG8pLgAAAAAAA3BheQAAAAABAAAAAAAAAAZtZW1iZXIAAAAAABMAAAABAAAD6QAAAAIAAAfQAAAACkdyb3VwRXJyb3IAAA==", "AAAAAAAAAAAAAAAEam9pbgAAAAEAAAAAAAAABm1lbWJlcgAAAAAAEwAAAAEAAAPpAAAAAgAAB9AAAAAKR3JvdXBFcnJvcgAA", "AAAAAAAAAENBIHBhcnRlIGRhIHNvYnJhIGRlIGNhZGEgbWVtYnJvIHF1ZSBwYWdvdSB0dWRvICgwIGFudGVzIGRvIGFjZXJ0bykuAAAAAAVzaGFyZQAAAAAAAAAAAAABAAAACw==", "AAAAAAAAAFZDb21lw6dhIGEgcHJpbWVpcmEgYXNzZW1ibGVpYSwgY29tIHRvZGFzIGFzIGNvdGFzIHByZWVuY2hpZGFzIGUgbyBzb3J0ZWFkb3IgZXNjb2xoaWRvLgAAAAAABXN0YXJ0AAAAAAAAAAAAAAEAAAPpAAAAAgAAB9AAAAAKR3JvdXBFcnJvcgAA", "AAAAAAAAAAAAAAAFc3RhdGUAAAAAAAAAAAAAAQAAB9AAAAAFU3RhdGUAAAA=", "AAAAAAAAAAAAAAAFdm90ZXMAAAAAAAACAAAAAAAAAAdwdXJwb3NlAAAAAAQAAAAAAAAABGhhc2gAAAPuAAAAIAAAAAEAAAAE", "AAAAAAAAAAAAAAAGYmVhY29uAAAAAAAAAAAAAQAAA+gAAAAT", "AAAAAAAAAFlPIGFkbWluIGNvbnZpZGEgcXVlbSBwb2RlIGVudHJhciAoYSBhZGVzw6NvLCBxdWUgbnVtYSBhZG1pbmlzdHJhZG9yYSBwYXNzYSBwb3IgYW7DoWxpc2UpLgAAAAAAAAZpbnZpdGUAAAAAAAEAAAAAAAAABm1lbWJlcgAAAAAAEwAAAAEAAAPpAAAAAgAAB9AAAAAKR3JvdXBFcnJvcgAA", "AAAAAAAAAAAAAAAGbWVtYmVyAAAAAAABAAAAAAAAAAZtZW1iZXIAAAAAABMAAAABAAAD6AAAB9AAAAAKTWVtYmVySW5mbwAA", "AAAAAAAAAAAAAAAGcGFyYW1zAAAAAAAAAAAAAQAAB9AAAAAGUGFyYW1zAAA=", "AAAAAAAAAGdBbnRlcyBkbyBpbsOtY2lvLCBvIGFkbWluIHBvZGUgdGlyYXIgdW0gY29udml0ZSBvdSB1bSBtZW1icm8gKHBvciBleGVtcGxvLCBxdWVtIG9jdXBvdSBhCmNvdGEgZSBzdW1pdSkuAAAAAAZyZW1vdmUAAAAAAAEAAAAAAAAABm1lbWJlcgAAAAAAEwAAAAEAAAPpAAAAAgAAB9AAAAAKR3JvdXBFcnJvcgAA", "AAAAAAAAAc9BY2VydG8gZmluYWwgZG8gZ3J1cG8gZW5jZXJyYWRvIChMZWkgMTEuNzk1LzIwMDgsIGFydC4gMzIpOiBmaXhhIGEgcGFydGUgZGUgY2FkYSB1bSBxdWUKcGFnb3UgdG9kYXMgYXMgcGFyY2VsYXMgZSBuw6NvIGVzdMOhIGluYWRpbXBsZW50ZSwgZW0gcGFydGVzIGlndWFpcyBkbyBmdW5kbyBkZSByZXNlcnZhCmUgZG8gZnVuZG8gY29tdW0gcXVlIHNvYnJvdS4gUXVhbHF1ZXIgdW0gY2hhbWEsIHVtYSB2ZXo7IGNhZGEgbWVtYnJvIHJlc2dhdGEgYSBzdWEgY29tCmBjbGFpbV9zaGFyZWAuIENhcnRhcyBhaW5kYSBuw6NvIHVzYWRhcyBjb250aW51YW0gcmVzZXJ2YWRhcyBlIHZhbGVuZG8uIEluYWRpbXBsw6puY2lhcwpwcmVjaXNhbSBzZXIgbWFyY2FkYXMgYW50ZXM6IG8gcXVlIHVtYSBjYXJ0YSBjb25nZWxhZGEgbGliZXJhciBkZXBvaXMgZmljYSBubyBjb2ZyZS4KRGV2b2x2ZSBhIHBhcnRlIGRlIGNhZGEgdW0uAAAAAAZzZXR0bGUAAAAAAAAAAAABAAAD6QAAAAsAAAfQAAAACkdyb3VwRXJyb3IAAA==", "AAAAAAAAACpRdWVtIGRldSBsYW5jZSBuYSBhc3NlbWJsZWlhIGVtIGFuZGFtZW50by4AAAAAAAdiaWRkZXJzAAAAAAAAAAABAAAD6gAAABM=", "AAAAAAAAAAAAAAAHbWVtYmVycwAAAAAAAAAAAQAAA+oAAAAT", "AAAAAAAAAXhUcm9jYSBvIGPDs2RpZ28gZG8gZ3J1cG8sIG5vIG1lc21vIGVuZGVyZcOnbyBlIGNvbSBvIG1lc21vIGVzdGFkby4gU8OzIG8gYWRtaW4gcGVkZSwgZQpzw7MgcGFyYSB1bSBjw7NkaWdvIGFwcm92YWRvIHBlbG9zIG1lbWJyb3MgcGFyYSBlc3NhIGZpbmFsaWRhZGU7IG9zIHZvdG9zIHPDo28gY29uc3VtaWRvcy4KQW50ZXMgZG8gcHJpbWVpcm8gbWVtYnJvLCBvIGFkbWluIHRyb2NhIHNvemluaG8uIEJsb3F1ZWFkbyBlbnF1YW50byB1bWEgYXNzZW1ibGVpYQplc3BlcmEgYSByb2RhZGEgZG8gc29ydGVpby4gVm9sdGFyIGEgdmVyc8OjbyDDqSBvdXRyYSB0cm9jYSwgY29tIHZvdG9zIG5vdm9zLiDDiSBvIHF1ZSBvCmBjdGcgdXBncmFkZSBncm91cGAgY2hhbWEuAAAAB3VwZ3JhZGUAAAAAAQAAAAAAAAANbmV3X3dhc21faGFzaAAAAAAAA+4AAAAgAAAAAQAAA+kAAAACAAAH0AAAAApHcm91cEVycm9yAAA=", "AAAAAAAAAAAAAAAHdmVyc2lvbgAAAAAAAAAAAQAAAAQ=", "AAAAAAAAAalSZWFsaXphIGEgYXNzZW1ibGVpYSBjb20gYSBhc3NpbmF0dXJhIGRhIHJvZGFkYSBmaXhhZGEgbm8gZmVjaGFtZW50by4gUXVhbHF1ZXIgdW0KY2hhbWE6IG8gc29ydGVhZG9yIGdyYXZhZG8gY29uZmVyZSBhIGFzc2luYXR1cmEsIGUgdW1hIGZhbHNhIGRlcnJ1YmEgYSBjaGFtYWRhLiBBCnByaW1laXJhIHZhZ2EgdmFpIHBvciBzb3J0ZWlvLCBhIHNlZ3VuZGEgcGVsbyBtYWlvciBsYW5jZSBlIGFzIHF1ZSBzb2JyYXJlbSBwb3Igbm92b3MKc29ydGVpb3MsIGNhZGEgdW1hIHPDsyBzZSBvIGZ1bmRvIGNvbXVtIGxpdnJlIGNvYnJpciBhIGNhcnRhLiBMYW5jZXMgcGVyZGVkb3JlcyBmaWNhbQplbSBjdXN0w7NkaWEgbm8gY29mcmUgYXTDqSBxdWVtIG9zIGRldSByZXRpcmFyIChgd2l0aGRyYXdfYmlkYCkuIERldm9sdmUgb3MgY29udGVtcGxhZG9zLgAAAAAAAAhhc3NlbWJsZQAAAAEAAAAAAAAABXBvaW50AAAAAAAD7gAAAGAAAAABAAAD6QAAA+oAAAATAAAH0AAAAApHcm91cEVycm9yAAA=", "AAAAAAAAAKNPIGdydXBvIGVzdMOhIGxpZ2FkbyBleGF0YW1lbnRlIGEgZXN0YSBtb2VkYSwgZXN0ZSBjb2ZyZSBlIGVzdGEgY2FydGEgKGFzIGxpZ2HDp8O1ZXMgZG8KY29uc3RydXRvciksIGUgbyBjb2ZyZSB0ZW0gYSBtZXNtYSBtb2VkYSBlIG8gbWVzbW8gdmFsb3IgZGUgY2FydGEgZG8gZ3J1cG8/AAAAAAhpc193aXJlZAAAAAMAAAAAAAAABXRva2VuAAAAAAAAEwAAAAAAAAAFdmF1bHQAAAAAAAATAAAAAAAAAAZjcmVkaXQAAAAAABMAAAABAAAAAQ==", "AAAAAAAAAC9PIGdydXBvIGVzdMOhIHVzYW5kbyBleGF0YW1lbnRlIGVzdGUgc29ydGVhZG9yPwAAAAAJaXNfYmVhY29uAAAAAAAAAQAAAAAAAAAGYmVhY29uAAAAAAATAAAAAQAAAAE=", "AAAAAAAAAAAAAAAKaXNfaW52aXRlZAAAAAAAAQAAAAAAAAAGbWVtYmVyAAAAAAATAAAAAQAAAAE=", "AAAAAAAAAKtTZSBhIHJvZGFkYSBmaXhhZGEgbsOjbyBmb2kgZW50cmVndWUgZW0gRFJBV19USU1FT1VUX1NFQ1MsIHF1YWxxdWVyIHVtIGZpeGEgdW1hIG5vdmEKcm9kYWRhIGZ1dHVyYSwgY29tIG8gc29ydGVhZG9yIHZpZ2VudGUgKHF1ZSwgZGVwb2lzIGRvIGxpbWl0ZSwgcG9kZSB0ZXIgc2lkbyB0cm9jYWRvKS4AAAAACnJldHJ5X2RyYXcAAAAAAAAAAAABAAAD6QAAAAYAAAfQAAAACkdyb3VwRXJyb3IAAA==", "AAAAAAAAAYFFc2NvbGhlIG8gc29ydGVhZG9yLiBBbnRlcyBkbyBwcmltZWlybyBtZW1icm8sIG8gYWRtaW4gZXNjb2xoZSBsaXZyZW1lbnRlICjDqSBvIHByaW1laXJvCmBjdGcgd2lyZWApOyBkZXBvaXMsIHPDsyB1bSBjb250cmF0byBjdWpvIGPDs2RpZ28gYSBtYWlvcmlhIGRvcyBtZW1icm9zIGF0aXZvcyBhcHJvdm91CnBhcmEgZXN0YSBmaW5hbGlkYWRlLCBlIG9zIHZvdG9zIHPDo28gY29uc3VtaWRvcy4gTWVzbW8gZW5kZXJlw6dvIGRlIG5vdm86IG5hZGEgbXVkYSAobwp3aXJlIHJlcGV0ZSBvcyBwYXNzb3MpLiBCbG9xdWVhZG8gZW5xdWFudG8gdW1hIGFzc2VtYmxlaWEgZXNwZXJhIGEgcm9kYWRhIGRvIHNvcnRlaW8sCnNhbHZvIHNlIGEgZXNwZXJhIHBhc3NvdSBkbyBsaW1pdGUuAAAAAAAACnNldF9iZWFjb24AAAAAAAEAAAAAAAAABmJlYWNvbgAAAAAAEwAAAAEAAAPpAAAAAgAAB9AAAAAKR3JvdXBFcnJvcgAA", "AAAAAAAAAHxQYWdhIGEgdW0gbWVtYnJvIHF1ZSBwYWdvdSB0dWRvIGEgcGFydGUgZGVsZSBkYSBzb2JyYSwgdW1hIHZleiBzw7MuIFF1YWxxdWVyIHVtIGNoYW1hCihvIGRpbmhlaXJvIHZhaSBzZW1wcmUgcGFyYSBvIG1lbWJybykuAAAAC2NsYWltX3NoYXJlAAAAAAEAAAAAAAAABm1lbWJlcgAAAAAAEwAAAAEAAAPpAAAACwAAB9AAAAAKR3JvdXBFcnJvcgAA", "AAAAAAAAAAAAAAALaGFzX2NsYWltZWQAAAAAAQAAAAAAAAAGbWVtYmVyAAAAAAATAAAAAQAAAAE=", "AAAAAAAAAEdBIG1haW9yaWEgZG9zIG1lbWJyb3MgYXRpdm9zIGFwcm92b3UgZXN0ZSBjw7NkaWdvIHBhcmEgZXN0YSBmaW5hbGlkYWRlPwAAAAALaXNfYXBwcm92ZWQAAAAAAgAAAAAAAAAHcHVycG9zZQAAAAAEAAAAAAAAAARoYXNoAAAD7gAAACAAAAABAAAAAQ==", "AAAAAAAAABhSZXRpcmEgbyB2b3RvIGRvIG1lbWJyby4AAAALcmV2b2tlX2NvZGUAAAAAAwAAAAAAAAAGbWVtYmVyAAAAAAATAAAAAAAAAAdwdXJwb3NlAAAAAAQAAAAAAAAABGhhc2gAAAPuAAAAIAAAAAEAAAPpAAAAAgAAB9AAAAAKR3JvdXBFcnJvcgAA", "AAAAAAAAAKFWb3RvIGRlIHVtIG1lbWJybyBhdGl2byBhIGZhdm9yIGRlIHVtIGPDs2RpZ28gKGhhc2ggZG8gV0FTTSkgcGFyYSB1bWEgZmluYWxpZGFkZToKUFVSUE9TRV9VUEdSQURFICgxKSwgYXR1YWxpemFyIG8gZ3J1cG87IFBVUlBPU0VfQkVBQ09OICgyKSwgdHJvY2FyIG8gc29ydGVhZG9yLgAAAAAAAAxhcHByb3ZlX2NvZGUAAAADAAAAAAAAAAZtZW1iZXIAAAAAABMAAAAAAAAAB3B1cnBvc2UAAAAABAAAAAAAAAAEaGFzaAAAA+4AAAAgAAAAAQAAA+kAAAACAAAH0AAAAApHcm91cEVycm9yAAA=", "AAAAAAAAANlNYXJjYSBjb21vIGluYWRpbXBsZW50ZSBxdWVtIG7Do28gcGFnb3UgdW1hIGFzc2VtYmxlaWEgasOhIGVuY2VycmFkYSBwYXJhIHBhZ2FtZW50by4KUXVhbHF1ZXIgdW0gY2hhbWEuIEEgY2FydGEgZG8gaW5hZGltcGxlbnRlIMOpIGNvbmdlbGFkYSwgbWVzbW8gdXNhZGEgZW0gcGFydGUsIGUgbyBxdWUKcmVzdGF2YSByZXNlcnZhZG8gdm9sdGEgYW8gZnVuZG8gY29tdW0gbGl2cmUuAAAAAAAADG1hcmtfZGVmYXVsdAAAAAEAAAAAAAAABm1lbWJlcgAAAAAAEwAAAAEAAAPpAAAAAgAAB9AAAAAKR3JvdXBFcnJvcgAA", "AAAAAAAAAQREZXZvbHZlIGEgcXVlbSBvIGRldSB1bSBsYW5jZSBxdWUgbsOjbyB2ZW5jZXUgKGRlIHVtYSBhc3NlbWJsZWlhIGrDoSByZWFsaXphZGEpLiBDYWRhIHVtCnJldGlyYSBvIHNldTogYSBhc3NlbWJsZWlhIG7Do28gZGV2b2x2ZSBsYW5jZSBwb3IgbGFuY2UsIG8gcXVlLCBjb20gbXVpdG9zIGxhbmNlcywKcGFzc2FyaWEgZG8gbGltaXRlIGRlIHVtYSB0cmFuc2HDp8Ojby4gTyBsYW5jZSBkYSBhc3NlbWJsZWlhIGVtIGFuZGFtZW50byBmaWNhIGF0w6kgZWxhLgAAAAx3aXRoZHJhd19iaWQAAAABAAAAAAAAAAZtZW1iZXIAAAAAABMAAAABAAAD6QAAAAsAAAfQAAAACkdyb3VwRXJyb3IAAA==", "AAAAAAAAAU1PIGNvZnJlIHByZWNpc2EgdGVyIG8gbWVzbW8gdmFsb3IgZGUgY2FydGEgZSBhIG1lc21hIG1vZWRhIGRvIGdydXBvOyBzZSBuw6NvIHRpdmVyLAp0b2RhIGNvbnRlbXBsYcOnw6NvIHNlcmlhIHJlY3VzYWRhIHBlbG8gY29mcmUsIGUgbyBkZXBsb3kgZmFsaGEgYXF1aS4gT3MgcGFyw6JtZXRyb3MKdGFtYsOpbSBzw6NvIGNvbmZlcmlkb3M6IHZhbG9yZXMgcG9zaXRpdm9zLCB0YXhhIG1haXMgZnVuZG8gZGUgcmVzZXJ2YSBhdMOpIDEwMCUgZGEKcGFyY2VsYSwgYXTDqSBNQVhfTUVNQkVSUyBjb3RhcyBlIGF0w6kgTUFYX1NMT1RTIGNvbnRlbXBsYcOnw7VlcyBwb3IgYXNzZW1ibGVpYS4AAAAAAAANX19jb25zdHJ1Y3RvcgAAAAAAAAsAAAAAAAAABWFkbWluAAAAAAAAEwAAAAAAAAAFdG9rZW4AAAAAAAATAAAAAAAAAAV2YXVsdAAAAAAAABMAAAAAAAAABmNyZWRpdAAAAAAAEwAAAAAAAAAMY3JlZGl0X3ZhbHVlAAAACwAAAAAAAAALaW5zdGFsbG1lbnQAAAAACwAAAAAAAAAHZmVlX2JwcwAAAAAEAAAAAAAAAAtyZXNlcnZlX2JwcwAAAAAEAAAAAAAAAAttYXhfbWVtYmVycwAAAAAEAAAAAAAAAAphc3NlbWJsaWVzAAAAAAAEAAAAAAAAAAtwZXJpb2Rfc2VjcwAAAAAGAAAAAA==", "AAAAAAAAAKZGZWNoYSBhIGFzc2VtYmxlaWEgZGVwb2lzIGRvIHByYXpvLiBRdWFscXVlciB1bSBjaGFtYS4gRml4YSBhIHJvZGFkYSBkbyBkcmFuZCBxdWUgdmFpCnNvcnRlYXIgKHVtYSBxdWUgYWluZGEgbsOjbyBzYWl1KSBlIGdyYXZhIG8gc29ydGVhZG9yIHZpZ2VudGUuIERldm9sdmUgYSByb2RhZGEuAAAAAAAOY2xvc2VfYXNzZW1ibHkAAAAAAAAAAAABAAAD6QAAAAYAAAfQAAAACkdyb3VwRXJyb3IAAA=="]),
      options
    );
  }

   static deploy<T = Client>(args: { admin: string | Address; token: string | Address; vault: string | Address; credit: string | Address; credit_value: bigint; installment: bigint; fee_bps: number; reserve_bps: number; max_members: number; assemblies: number; period_secs: bigint }, options: MethodOptions & Omit<ContractClientOptions, 'contractId'> & { salt?: Uint8Array; address?: string; } & ({ wasmHash: Uint8Array | string; format?: "hex" | "base64"; externalRef?: never; } | { externalRef: ExternalExecutableRef; wasmHash?: never; format?: never; })): Promise<AssembledTransaction<T>> {
    return ContractClient.deploy(args, options);
  }
  public readonly fromJson = {
    bid : this.txFromJson<Result<null, GroupError>>,  pay : this.txFromJson<Result<null, GroupError>>,  join : this.txFromJson<Result<null, GroupError>>,  share : this.txFromJson<bigint>,  start : this.txFromJson<Result<null, GroupError>>,  state : this.txFromJson<State>,  votes : this.txFromJson<number>,  beacon : this.txFromJson<string | null>,  invite : this.txFromJson<Result<null, GroupError>>,  member : this.txFromJson<MemberInfo | null>,  params : this.txFromJson<Params>,  remove : this.txFromJson<Result<null, GroupError>>,  settle : this.txFromJson<Result<bigint, GroupError>>,  bidders : this.txFromJson<Array<string>>,  members : this.txFromJson<Array<string>>,  upgrade : this.txFromJson<Result<null, GroupError>>,  version : this.txFromJson<number>,  assemble : this.txFromJson<Result<Array<string>, GroupError>>,  is_wired : this.txFromJson<boolean>,  is_beacon : this.txFromJson<boolean>,  is_invited : this.txFromJson<boolean>,  retry_draw : this.txFromJson<Result<bigint, GroupError>>,  set_beacon : this.txFromJson<Result<null, GroupError>>,  claim_share : this.txFromJson<Result<bigint, GroupError>>,  has_claimed : this.txFromJson<boolean>,  is_approved : this.txFromJson<boolean>,  revoke_code : this.txFromJson<Result<null, GroupError>>,  approve_code : this.txFromJson<Result<null, GroupError>>,  mark_default : this.txFromJson<Result<null, GroupError>>,  withdraw_bid : this.txFromJson<Result<bigint, GroupError>>,  close_assembly : this.txFromJson<Result<bigint, GroupError>>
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
  paidEventFilter(topicValues?: { installment?: number; member?: string | Address }): string[] {
    return this.spec.eventTopicFilter("Paid", topicValues);
  }
  /**
   * Build a topics filter row for the "Joined" event, for use in `Api.EventFilter.topics` when calling `server.getEvents`. Omitted fields match any value.
   */
  joinedEventFilter(topicValues?: { member?: string | Address }): string[] {
    return this.spec.eventTopicFilter("Joined", topicValues);
  }
  /**
   * Build a topics filter row for the "Invited" event, for use in `Api.EventFilter.topics` when calling `server.getEvents`. Omitted fields match any value.
   */
  invitedEventFilter(topicValues?: { member?: string | Address }): string[] {
    return this.spec.eventTopicFilter("Invited", topicValues);
  }
  /**
   * Build a topics filter row for the "Removed" event, for use in `Api.EventFilter.topics` when calling `server.getEvents`. Omitted fields match any value.
   */
  removedEventFilter(topicValues?: { member?: string | Address }): string[] {
    return this.spec.eventTopicFilter("Removed", topicValues);
  }
  /**
   * Build a topics filter row for the "CodeVote" event, for use in `Api.EventFilter.topics` when calling `server.getEvents`. Omitted fields match any value.
   */
  codeVoteEventFilter(topicValues?: { purpose?: number; hash?: Uint8Array }): string[] {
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
   * Build a topics filter row for the "DrawRetried" event, for use in `Api.EventFilter.topics` when calling `server.getEvents`. Omitted fields match any value.
   */
  drawRetriedEventFilter(topicValues?: { assembly?: number }): string[] {
    return this.spec.eventTopicFilter("DrawRetried", topicValues);
  }
  /**
   * Build a topics filter row for the "Regularized" event, for use in `Api.EventFilter.topics` when calling `server.getEvents`. Omitted fields match any value.
   */
  regularizedEventFilter(topicValues?: { member?: string | Address }): string[] {
    return this.spec.eventTopicFilter("Regularized", topicValues);
  }
  /**
   * Build a topics filter row for the "AssemblyHeld" event, for use in `Api.EventFilter.topics` when calling `server.getEvents`. Omitted fields match any value.
   */
  assemblyHeldEventFilter(topicValues?: { assembly?: number }): string[] {
    return this.spec.eventTopicFilter("AssemblyHeld", topicValues);
  }
  /**
   * Build a topics filter row for the "BidWithdrawn" event, for use in `Api.EventFilter.topics` when calling `server.getEvents`. Omitted fields match any value.
   */
  bidWithdrawnEventFilter(topicValues?: { member?: string | Address }): string[] {
    return this.spec.eventTopicFilter("BidWithdrawn", topicValues);
  }
  /**
   * Build a topics filter row for the "Contemplated" event, for use in `Api.EventFilter.topics` when calling `server.getEvents`. Omitted fields match any value.
   */
  contemplatedEventFilter(topicValues?: { assembly?: number; member?: string | Address }): string[] {
    return this.spec.eventTopicFilter("Contemplated", topicValues);
  }
  /**
   * Build a topics filter row for the "GroupSettled" event, for use in `Api.EventFilter.topics` when calling `server.getEvents`. Omitted fields match any value.
   */
  groupSettledEventFilter(): string[] {
    return this.spec.eventTopicFilter("GroupSettled");
  }
  /**
   * Build a topics filter row for the "ShareClaimed" event, for use in `Api.EventFilter.topics` when calling `server.getEvents`. Omitted fields match any value.
   */
  shareClaimedEventFilter(topicValues?: { member?: string | Address }): string[] {
    return this.spec.eventTopicFilter("ShareClaimed", topicValues);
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