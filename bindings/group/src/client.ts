import {GroupError, State, MemberInfo, Params, Settlement, ContractEvent} from './types.js';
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
   * mais antiga em aberto; depois da última assembleia, só até o fim da carência. A
   * assinatura do membro cobre a chamada ao cofre e a transferência do tBRL da conta dele.
   * Quem estava inadimplente e quita o que devia sai da inadimplência, e a carta dele, se
   * houver, é descongelada (o valor dela continuou reservado).
   */
  pay(args: { member: string | Address }, options?: MethodOptions): Promise<AssembledTransaction<Result<null, GroupError>>>;
  join(args: { member: string | Address }, options?: MethodOptions): Promise<AssembledTransaction<Result<null, GroupError>>>;
  /**
   * Quantas mudanças de código já aconteceram (votos de antes delas não contam).
   */
  epoch(options?: MethodOptions): Promise<AssembledTransaction<number>>;
  /**
   * Começa a primeira assembleia, com todas as cotas preenchidas e o sorteador escolhido.
   */
  start(options?: MethodOptions): Promise<AssembledTransaction<Result<null, GroupError>>>;
  state(options?: MethodOptions): Promise<AssembledTransaction<State>>;
  /**
   * Quantos votos estão guardados para este código e esta finalidade, na época atual (os de
   * quem ficou inadimplente depois de votar continuam guardados, mas não contam na aprovação).
   */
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
   * Acerto final do grupo encerrado (Lei 11.795/2008, arts. 30 a 32), depois da carência.
   * Fixa como a sobra (o fundo de reserva e o fundo comum livre) é dividida, em três
   * faixas (ver `Settlement`): quem pagou tudo e nunca foi contemplado recebe primeiro o
   * valor da carta em dinheiro; quem nunca foi contemplado e não pagou tudo recebe de volta
   * o que pôs no fundo comum; o resto, em partes iguais entre quem pagou tudo (ou, se
   * ninguém pagou tudo, na proporção das parcelas pagas). Qualquer um chama, uma vez; cada
   * membro resgata a sua parte com `claim_share`, e dinheiro que entrar na sobra depois
   * (uma carta cancelada) também é dividido.
   */
  settle(options?: MethodOptions): Promise<AssembledTransaction<Result<Settlement, GroupError>>>;
  /**
   * Quem deu lance na assembleia em andamento.
   */
  bidders(options?: MethodOptions): Promise<AssembledTransaction<Array<string>>>;
  /**
   * Quanto o membro já resgatou da sobra.
   */
  claimed(args: { member: string | Address }, options?: MethodOptions): Promise<AssembledTransaction<bigint>>;
  members(options?: MethodOptions): Promise<AssembledTransaction<Array<string>>>;
  /**
   * Troca o código do grupo, no mesmo endereço e com o mesmo estado. O admin pede, e só
   * para um código aprovado pela maioria das cotas para essa finalidade; os votos são
   * consumidos. Antes do primeiro membro, o admin troca sozinho. Enquanto uma assembleia
   * espera a rodada do sorteio, não; se a rodada não for entregue em DRAW_TIMEOUT_SECS
   * (o sorteio falha sempre, por exemplo), qualquer um executa a atualização aprovada, e ela
   * fixa junto uma rodada nova, futura. Voltar a versão é outra troca, com votos novos. É o
   * que o `ctg upgrade group` chama.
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
   * Quanto o membro pode resgatar agora (0 antes do acerto ou sem direito).
   */
  claimable(args: { member: string | Address }, options?: MethodOptions): Promise<AssembledTransaction<bigint>>;
  /**
   * O grupo está usando exatamente este sorteador?
   */
  is_beacon(args: { beacon: string | Address }, options?: MethodOptions): Promise<AssembledTransaction<boolean>>;
  is_invited(args: { member: string | Address }, options?: MethodOptions): Promise<AssembledTransaction<boolean>>;
  /**
   * Se a rodada fixada não foi entregue em DRAW_TIMEOUT_SECS e os membros aprovaram outro
   * sorteador (`set_beacon`), qualquer um fixa uma nova rodada futura com ele. Com o mesmo
   * sorteador, ou outro endereço com o mesmo código, não: a rodada antiga pode já ser
   * pública (basta alguém chamar o `assemble`), e uma rodada nova seria um sorteio refeito.
   */
  retry_draw(options?: MethodOptions): Promise<AssembledTransaction<Result<bigint, GroupError>>>;
  /**
   * Escolhe o sorteador. Antes do primeiro membro, o admin escolhe livremente (é o primeiro
   * `ctg wire`); depois, só um contrato cujo código a maioria das cotas aprovou para esta
   * finalidade, e os votos são consumidos. Mesmo endereço de novo: nada muda (o wire repete
   * os passos). Bloqueado enquanto uma assembleia espera a rodada do sorteio, salvo se a
   * rodada não foi entregue em DRAW_TIMEOUT_SECS; aí qualquer um executa a troca aprovada.
   */
  set_beacon(args: { beacon: string | Address }, options?: MethodOptions): Promise<AssembledTransaction<Result<null, GroupError>>>;
  /**
   * Como a sobra é dividida (depois do acerto).
   */
  settlement(options?: MethodOptions): Promise<AssembledTransaction<Settlement | null>>;
  /**
   * Paga a um membro com direito a parte dele da sobra que ainda não resgatou. Qualquer um
   * chama (o dinheiro vai sempre para o membro). Pode ser chamado de novo se entrar mais
   * dinheiro na sobra. Devolve o valor pago.
   */
  claim_share(args: { member: string | Address }, options?: MethodOptions): Promise<AssembledTransaction<Result<bigint, GroupError>>>;
  /**
   * A maioria das cotas aprovou este código para esta finalidade, na época atual?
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
   * Qualquer um chama. A carta do inadimplente é congelada, mesmo usada em parte; o saldo
   * dela continua reservado, para ele, até ele pagar o que deve ou até o fim do grupo.
   */
  mark_default(args: { member: string | Address }, options?: MethodOptions): Promise<AssembledTransaction<Result<null, GroupError>>>;
  /**
   * Devolve a quem o deu um lance que não venceu (de uma assembleia já realizada). Cada um
   * retira o seu: a assembleia não devolve lance por lance, o que, com muitos lances,
   * passaria do limite de uma transação. O lance da assembleia em andamento fica até ela.
   */
  withdraw_bid(args: { member: string | Address }, options?: MethodOptions): Promise<AssembledTransaction<Result<bigint, GroupError>>>;
  /**
   * Depois da carência, cancela a carta de um contemplado que não pagou todas as parcelas
   * (marcando-o inadimplente, se ninguém tinha marcado). O saldo inteiro sai da reserva e
   * entra na sobra (antes ou depois do acerto: a parte de cada um acompanha), e ele passa a
   * ter, na faixa 2 do acerto, o que pôs no fundo comum menos o que já gastou. Qualquer um
   * chama. Devolve o valor que entrou na sobra.
   */
  cancel_letter(args: { member: string | Address }, options?: MethodOptions): Promise<AssembledTransaction<Result<bigint, GroupError>>>;
  /**
   * Fecha a assembleia depois do prazo. Qualquer um chama. Fixa a rodada do drand que vai
   * sortear (uma que ainda não saiu) e grava o sorteador vigente. Devolve a rodada.
   */
  close_assembly(options?: MethodOptions): Promise<AssembledTransaction<Result<bigint, GroupError>>>;
  /**
   * Depois da carência, quem tem carta e pagou todas as parcelas pode receber em dinheiro o
   * saldo que não usou (art. 31, I): sai da reserva da carta dele, sem mexer na sobra. Só o
   * titular pede. Devolve o valor pago.
   */
  cash_out_letter(args: { member: string | Address }, options?: MethodOptions): Promise<AssembledTransaction<Result<bigint, GroupError>>>;
}

// eslint-disable-next-line @typescript-eslint/no-unsafe-declaration-merging -- intentional: Client is both the typed interface and the ContractClient subclass that dispatches its methods via Proxy.
export class Client extends ContractClient {
  constructor(public readonly options: ContractClientOptions) {
    super(
      new Spec(["AAAABQAAAAAAAAAAAAAABFBhaWQAAAABAAAABHBhaWQAAAADAAAAAAAAAAtpbnN0YWxsbWVudAAAAAAEAAAAAQAAAAAAAAAGbWVtYmVyAAAAAAATAAAAAQAAAAAAAAAGY29tbW9uAAAAAAALAAAAAAAAAAI=", "AAAAAgAAAAAAAAAAAAAABVBoYXNlAAAAAAAABQAAAAAAAAAAAAAACk5vdFN0YXJ0ZWQAAAAAAAAAAAA3UmVjZWJlbmRvIHBhcmNlbGFzIGUgbGFuY2VzIGF0w6kgbyBwcmF6byBkYSBhc3NlbWJsZWlhLgAAAAAKQ29sbGVjdGluZwAAAAAAAQAAAFdGZWNoYWRhOiBlc3BlcmEgYSByb2RhZGEgZG8gZHJhbmQgKG7Dum1lcm8gZGEgcm9kYWRhLCBzb3J0ZWFkb3IgZ3JhdmFkbyBubyBmZWNoYW1lbnRvKS4AAAAAB0RyYXdpbmcAAAAAAgAAAAYAAAATAAAAAAAAAJ5Ub2RhcyBhcyBhc3NlbWJsZWlhcyByZWFsaXphZGFzLiBBdMOpIG8gYGRlYWRsaW5lYCBkbyBlc3RhZG8gw6kgYSBjYXLDqm5jaWE6IGFpbmRhIHNlCnBhZ2FtIHBhcmNlbGFzIGF0cmFzYWRhcy4gRGVwb2lzIGRlbGEsIHF1YWxxdWVyIHVtIGZlY2hhIG8gYWNlcnRvIGZpbmFsLgAAAAAACEZpbmlzaGVkAAAAAAAAAEVBY2VydG8gZmVjaGFkbzogY2FkYSBtZW1icm8gY29tIGRpcmVpdG8gcmVzZ2F0YSBhIHN1YSBwYXJ0ZSBkYSBzb2JyYS4AAAAAAAAHU2V0dGxlZAA=", "AAAAAQAAAAAAAAAAAAAABVN0YXRlAAAAAAAABAAAADxBc3NlbWJsZWlhIGVtIGFuZGFtZW50bywgYSBwYXJ0aXIgZGUgMSAoMCBhbnRlcyBkbyBpbsOtY2lvKS4AAAAIYXNzZW1ibHkAAAAEAAAAQlF1YW5kbyBhIGFzc2VtYmxlaWEgZW0gc29ydGVpbyBmb2kgZmVjaGFkYSAob3UgYSByb2RhZGEgcmVmaXhhZGEpLgAAAAAACWNsb3NlZF9hdAAAAAAAAAYAAABXQSBwYXJ0aXIgZGUgcXVhbmRvIGEgYXNzZW1ibGVpYSBwb2RlIHNlciBmZWNoYWRhOyBuYSBmYXNlIEZpbmlzaGVkLCBvIGZpbSBkYSBjYXLDqm5jaWEuAAAAAAhkZWFkbGluZQAAAAYAAAAAAAAABXBoYXNlAAAAAAAH0AAAAAVQaGFzZQAAAA==", "AAAAAQAAADdBIGNhcnRhIGRlIGNyw6lkaXRvLCBjb21vIG8gY29udHJhdG8gYGNyZWRpdGAgYSBndWFyZGEuAAAAAAAAAAAGTGV0dGVyAAAAAAADAAAAAAAAAAZmcm96ZW4AAAAAAAEAAAAAAAAABXNwZW50AAAAAAAACwAAAAAAAAAFdmFsdWUAAAAAAAAL", "AAAAAQAAAAAAAAAAAAAABlBhcmFtcwAAAAAABwAAAAAAAAAKYXNzZW1ibGllcwAAAAAABAAAAAAAAAAMY3JlZGl0X3ZhbHVlAAAACwAAAAAAAAAHZmVlX2JwcwAAAAAEAAAAAAAAAAtpbnN0YWxsbWVudAAAAAALAAAAAAAAAAttYXhfbWVtYmVycwAAAAAEAAAAAAAAAAtwZXJpb2Rfc2VjcwAAAAAGAAAAAAAAAAtyZXNlcnZlX2JwcwAAAAAE", "AAAABQAAAAAAAAAAAAAABkpvaW5lZAAAAAAAAQAAAAZqb2luZWQAAAAAAAEAAAAAAAAABm1lbWJlcgAAAAAAEwAAAAEAAAAC", "AAAAAQAAAJdWb3RvcyBwYXJhIHVtIGPDs2RpZ28gZSB1bWEgZmluYWxpZGFkZSwgY29tIGEgw6lwb2NhIGVtIHF1ZSBmb3JhbSBkYWRvczogdm90b3MgZGUgdW1hCsOpcG9jYSBhbnRlcmlvciAoYW50ZXMgZGUgb3V0cmEgbXVkYW7Dp2EgZGUgY8OzZGlnbykgbsOjbyBjb250YW0uAAAAAAAAAAAHVm90ZVNldAAAAAACAAAAAAAAAAVlcG9jaAAAAAAAAAQAAAAAAAAABnZvdGVycwAAAAAD6gAAABM=", "AAAABQAAAAAAAAAAAAAAB0ludml0ZWQAAAAAAQAAAAdpbnZpdGVkAAAAAAEAAAAAAAAABm1lbWJlcgAAAAAAEwAAAAEAAAAC", "AAAABQAAAAAAAAAAAAAAB1JlbW92ZWQAAAAAAQAAAAdyZW1vdmVkAAAAAAEAAAAAAAAABm1lbWJlcgAAAAAAEwAAAAEAAAAC", "AAAABQAAAAAAAAAAAAAACENvZGVWb3RlAAAAAQAAAAljb2RlX3ZvdGUAAAAAAAAEAAAAAAAAAAdwdXJwb3NlAAAAAAQAAAABAAAAAAAAAARoYXNoAAAD7gAAACAAAAABAAAAAAAAAAZtZW1iZXIAAAAAABMAAAAAAAAAAAAAAAdhcHByb3ZlAAAAAAEAAAAAAAAAAg==", "AAAABQAAAAAAAAAAAAAACFVwZ3JhZGVkAAAAAQAAAAh1cGdyYWRlZAAAAAEAAAAAAAAABGhhc2gAAAPuAAAAIAAAAAAAAAAA", "AAAABQAAAAAAAAAAAAAACUJlYWNvblNldAAAAAAAAAEAAAAKYmVhY29uX3NldAAAAAAAAQAAAAAAAAAGYmVhY29uAAAAAAATAAAAAAAAAAI=", "AAAABQAAAAAAAAAAAAAACUJpZFBsYWNlZAAAAAAAAAEAAAAKYmlkX3BsYWNlZAAAAAAAAwAAAAAAAAAIYXNzZW1ibHkAAAAEAAAAAQAAAAAAAAAGbWVtYmVyAAAAAAATAAAAAQAAAAAAAAAGYW1vdW50AAAAAAALAAAAAAAAAAI=", "AAAABQAAAAAAAAAAAAAACURlZmF1bHRlZAAAAAAAAAEAAAAJZGVmYXVsdGVkAAAAAAAAAgAAAAAAAAAGbWVtYmVyAAAAAAATAAAAAQAAAAAAAAANbGV0dGVyX2Zyb3plbgAAAAAAAAEAAAAAAAAAAg==", "AAAABAAAAAAAAAAAAAAACkdyb3VwRXJyb3IAAAAAAB0AAABTQ8OzZGlnbyAoaGFzaCBkbyBXQVNNKSBzZW0gYSBhcHJvdmHDp8OjbyBkYSBtYWlvcmlhIGRhcyBjb3RhcyBwYXJhIGVzc2EgZmluYWxpZGFkZS4AAAAAC05vdEFwcHJvdmVkAAAAAAEAAAAAAAAACk5vdFN0YXJ0ZWQAAAAAAAIAAAAAAAAADkFscmVhZHlTdGFydGVkAAAAAAADAAAAAAAAAAlHcm91cEZ1bGwAAAAAAAAEAAAAAAAAAA1BbHJlYWR5TWVtYmVyAAAAAAAABQAAAAAAAAAJTm90TWVtYmVyAAAAAAAABgAAADNPIGdydXBvIHPDsyBjb21lw6dhIGNvbSB0b2RhcyBhcyBjb3RhcyBwcmVlbmNoaWRhcy4AAAAAB05vdEZ1bGwAAAAABwAAACtBIG9wZXJhw6fDo28gbsOjbyB2YWxlIG5lc3RhIGZhc2UgZG8gZ3J1cG8uAAAAAApXcm9uZ1BoYXNlAAAAAAAIAAAAQlRvZGFzIGFzIHBhcmNlbGFzIGF0w6kgYSBhc3NlbWJsZWlhIGVtIGFuZGFtZW50byBqw6EgZXN0w6NvIHBhZ2FzLgAAAAAAC0FscmVhZHlQYWlkAAAAAAkAAAA8RmFsdGEgcGFnYXIgYSBwYXJjZWxhIGRlc3RhIGFzc2VtYmxlaWEgKG91IGRlIHVtYSBhbnRlcmlvcikuAAAAB05vdFBhaWQAAAAACgAAAAAAAAATQWxyZWFkeUNvbnRlbXBsYXRlZAAAAAALAAAAH08gbGFuY2UgcGFzc2EgZG8gc2FsZG8gZGV2ZWRvci4AAAAACkJpZFRvb0hpZ2gAAAAAAAwAAABWSsOhIGjDoSBsYW5jZSBkZXN0ZSBtZW1icm8gbmVzdGEgYXNzZW1ibGVpYSAoZSBlbGUgc8OzIHBvZGUgc2VyIHJldGlyYWRvIGRlcG9pcyBkZWxhKS4AAAAAAAlCaWRFeGlzdHMAAAAAAAANAAAAZEFpbmRhIG7Do28gY2hlZ291IGEgaG9yYSAocHJhem8gZGEgYXNzZW1ibGVpYSwgZGEgbm92YSB0ZW50YXRpdmEgZGUgc29ydGVpbyBvdSBkbyBmaW0KZGEgY2Fyw6puY2lhKS4AAAAIVG9vRWFybHkAAAAOAAAAAAAAAAlEZWZhdWx0ZWQAAAAAAAAPAAAAAAAAAAxOb3RJbkRlZmF1bHQAAAAQAAAAAAAAAAxBbHJlYWR5Vm90ZWQAAAARAAAAAAAAAAhOb3RWb3RlZAAAABIAAAAAAAAACE5vQmVhY29uAAAAEwAAAAAAAAANSW52YWxpZEFtb3VudAAAAAAAABQAAAApU8OzIGVudHJhIG5vIGdydXBvIHF1ZW0gbyBhZG1pbiBjb252aWRvdS4AAAAAAAAKTm90SW52aXRlZAAAAAAAFQAAAFNGaW5hbGlkYWRlIGRlIHZvdG8gZGVzY29uaGVjaWRhICh1c2UgMSBwYXJhIGF0dWFsaXphciBvIGdydXBvLCAyIHBhcmEgbyBzb3J0ZWFkb3IpLgAAAAAOVW5rbm93blB1cnBvc2UAAAAAABYAAABITmluZ3XDqW0gcGFnb3UgcGFyY2VsYSBuZW5odW1hOiBuw6NvIGjDoSBzb2JyYSBkZSBuaW5ndcOpbSBwYXJhIGRpdmlkaXIuAAAAD05vdGhpbmdUb1NldHRsZQAAAAAXAAAAQk8gY29mcmUgbsOjbyB0ZW0gbyBtZXNtbyB2YWxvciBkZSBjYXJ0YSBvdSBhIG1lc21hIG1vZWRhIGRvIGdydXBvLgAAAAAADU1pc2NvbmZpZ3VyZWQAAAAAAAAYAAAAME5lbmh1bSBsYW5jZSBkZSBhc3NlbWJsZWlhIHBhc3NhZGEgcGFyYSByZXRpcmFyLgAAAA9Ob0JpZFRvV2l0aGRyYXcAAAAAGQAAAEFOYWRhIG5vdm8gYSByZXNnYXRhcjogYSBwYXJ0ZSBkYSBzb2JyYSBkZXN0ZSBtZW1icm8gasOhIGZvaSBwYWdhLgAAAAAAAA5BbHJlYWR5Q2xhaW1lZAAAAAAAGgAAAJNQYXLDom1ldHJvcyBkbyBncnVwbyBmb3JhIGRvcyBsaW1pdGVzICh2YWxvcmVzIHBvc2l0aXZvcywgdGF4YXMgYXTDqSAxMDAlLCBhdMOpCk1BWF9NRU1CRVJTIGNvdGFzIGUgYXTDqSBNQVhfU0xPVFMgY29udGVtcGxhw6fDtWVzIHBvciBhc3NlbWJsZWlhKS4AAAAADUludmFsaWRQYXJhbXMAAAAAAAAbAAAARU5lbmh1bWEgY2FydGEgY29uZ2VsYWRhIGNvbSBzYWxkbywgZGUgdW0gaW5hZGltcGxlbnRlLCBwYXJhIGNhbmNlbGFyLgAAAAAAAA9Ob3RoaW5nVG9DYW5jZWwAAAAAHAAAADxSb2RhZGEgbm92YSBzw7MgY29tIG91dHJvIHNvcnRlYWRvciwgYXByb3ZhZG8gcGVsb3MgbWVtYnJvcy4AAAAKU2FtZUJlYWNvbgAAAAAAHQ==", "AAAAAQAAAAAAAAAAAAAACk1lbWJlckluZm8AAAAAAAUAAAAAAAAADGNvbnRlbXBsYXRlZAAAAAEAAABOUXVhbnRvIHDDtHMgbm8gZnVuZG8gY29tdW06IGEgcGFydGUgZGUgY2FkYSBwYXJjZWxhIHBhZ2EgZSBvIGxhbmNlIHF1ZSB2ZW5jZXUuAAAAAAALY29udHJpYnV0ZWQAAAAACwAAAAAAAAAJZGVmYXVsdGVkAAAAAAAAAQAAAClRdWFudGFzIHBhcmNlbGFzIChhc3NlbWJsZWlhcykgasOhIHBhZ291LgAAAAAAAARwYWlkAAAABAAAAFFQYXJ0ZSBkbyBmdW5kbyBjb211bSBqw6EgYW50ZWNpcGFkYSBwb3IgbGFuY2UsIGRlc2NvbnRhZGEgZGFzIHByw7N4aW1hcyBwYXJjZWxhcy4AAAAAAAAHcHJlcGFpZAAAAAAL", "AAAAAQAAA3NDb21vIGEgc29icmEgw6kgZGl2aWRpZGEsIGZpeGFkbyBubyBhY2VydG8sIGVtIHRyw6pzIGZhaXhhcywgbmVzdGEgb3JkZW06CjEuIGNhZGEgdW0gZG9zIGBwZW5kaW5nYCAocGFnb3UgdHVkbyBlIG51bmNhIGZvaSBjb250ZW1wbGFkbykgcmVjZWJlIGF0w6kgYHJlZnVuZGA6IG8gdmFsb3IKZGEgY2FydGEsIGxpbWl0YWRvIGFvIHF1ZSBlbGUgcMO0cyBubyBmdW5kbyBjb211bSAoYXJ0LiAzMSk7CjIuIHF1ZW0gbnVuY2EgZm9pIGNvbnRlbXBsYWRvIGUgbsOjbyBwYWdvdSB0dWRvIHJlY2ViZSBkZSB2b2x0YSBvIHF1ZSBww7RzIG5vIGZ1bmRvIGNvbXVtCihhcnQuIDMwKSwgZW0gcHJvcG9yw6fDo28sIGF0w6kgYHJlc3RpdHV0aW9uYCBubyB0b3RhbDsKT3MgY29udGVtcGxhZG9zIHF1ZSBkZWl4YXJhbSBkZSBwYWdhciBlbnRyYW0gbmVzdGEgZmFpeGEgcXVhbmRvIGEgY2FydGEgZGVsZXMgw6kKY2FuY2VsYWRhIChvIHF1ZSBwdXNlcmFtIG1lbm9zIG8gcXVlIGdhc3RhcmFtKSwgYW50ZXMgb3UgZGVwb2lzIGRvIGFjZXJ0bzogYHJlc3RpdHV0aW9uYArDqSBzw7MgYSBwYXJ0ZSBkb3MgbnVuY2EgY29udGVtcGxhZG9zLCBlIGEgc29tYSBjcmVzY2UgY29tIGFzIGNhcnRhcyBjYW5jZWxhZGFzOwozLiBvIHJlc3RvLCBlbSBwYXJ0ZXMgaWd1YWlzIGVudHJlIG9zIGBwYWlkX3VwYCBxdWUgcGFnYXJhbSB0dWRvIG91LCBzZSBuaW5ndcOpbSBwYWdvdSB0dWRvLApuYSBwcm9wb3LDp8OjbyBkYXMgcGFyY2VsYXMgcGFnYXMgKGBpbnN0YWxsbWVudHNgIG5vIHRvdGFsKSBwZWxvcyBudW5jYSBjb250ZW1wbGFkb3MsIG91CnBvciB0b2RvcyAoYGNvbnRlbXBsYXRlZF9zaGFyZWApIHNlIG5lbmh1bSBkb3MgbnVuY2EgY29udGVtcGxhZG9zIHBhZ291IG5hZGEuAAAAAAAAAAAKU2V0dGxlbWVudAAAAAAABgAAAAAAAAASY29udGVtcGxhdGVkX3NoYXJlAAAAAAABAAAAAAAAAAxpbnN0YWxsbWVudHMAAAAEAAAAAAAAAAdwYWlkX3VwAAAAAAQAAAAAAAAAB3BlbmRpbmcAAAAABAAAAAAAAAAGcmVmdW5kAAAAAAALAAAAAAAAAAtyZXN0aXR1dGlvbgAAAAAL", "AAAABQAAAAAAAAAAAAAAC0RyYXdSZXRyaWVkAAAAAAEAAAAMZHJhd19yZXRyaWVkAAAAAwAAAAAAAAAIYXNzZW1ibHkAAAAEAAAAAQAAAAAAAAAFcm91bmQAAAAAAAAGAAAAAAAAAAAAAAAGYmVhY29uAAAAAAATAAAAAAAAAAI=", "AAAABQAAADRPIG1lbWJybyBwYWdvdSBvIHF1ZSBkZXZpYSBlIHNhaXUgZGEgaW5hZGltcGzDqm5jaWEuAAAAAAAAAAtSZWd1bGFyaXplZAAAAAABAAAAC3JlZ3VsYXJpemVkAAAAAAIAAAAAAAAABm1lbWJlcgAAAAAAEwAAAAEAAAAAAAAAD2xldHRlcl91bmZyb3plbgAAAAABAAAAAAAAAAI=", "AAAABQAAAAAAAAAAAAAADEFzc2VtYmx5SGVsZAAAAAEAAAANYXNzZW1ibHlfaGVsZAAAAAAAAAIAAAAAAAAACGFzc2VtYmx5AAAABAAAAAEAAAAAAAAACnJhbmRvbW5lc3MAAAAAA+4AAAAgAAAAAAAAAAI=", "AAAABQAAAC1VbSBsYW5jZSBxdWUgbsOjbyB2ZW5jZXUgdm9sdG91IGEgcXVlbSBvIGRldS4AAAAAAAAAAAAADEJpZFdpdGhkcmF3bgAAAAEAAAANYmlkX3dpdGhkcmF3bgAAAAAAAAIAAAAAAAAABm1lbWJlcgAAAAAAEwAAAAEAAAAAAAAABmFtb3VudAAAAAAACwAAAAAAAAAC", "AAAABQAAAAAAAAAAAAAADENvbnRlbXBsYXRlZAAAAAEAAAAMY29udGVtcGxhdGVkAAAAAwAAAAAAAAAIYXNzZW1ibHkAAAAEAAAAAQAAAAAAAAAGbWVtYmVyAAAAAAATAAAAAQAAABVgc29ydGVpb2Agb3UgYGxhbmNlYC4AAAAAAAACYnkAAAAAABEAAAAAAAAAAg==", "AAAABQAAAAAAAAAAAAAADEdyb3VwU2V0dGxlZAAAAAEAAAANZ3JvdXBfc2V0dGxlZAAAAAAAAAMAAAAAAAAAB3BlbmRpbmcAAAAABAAAAAAAAAAAAAAAB3BhaWRfdXAAAAAABAAAAAAAAABJQSBzb2JyYSBubyBtb21lbnRvIGRvIGFjZXJ0byAobyBxdWUgYXBhcmVjZXIgZGVwb2lzIHRhbWLDqW0gw6kgZGl2aWRpZG8pLgAAAAAAAARwb29sAAAACwAAAAAAAAAC", "AAAABQAAAAAAAAAAAAAADFNoYXJlQ2xhaW1lZAAAAAEAAAANc2hhcmVfY2xhaW1lZAAAAAAAAAIAAAAAAAAABm1lbWJlcgAAAAAAEwAAAAEAAAAAAAAABmFtb3VudAAAAAAACwAAAAAAAAAC", "AAAABQAAAAAAAAAAAAAADkFzc2VtYmx5Q2xvc2VkAAAAAAABAAAAD2Fzc2VtYmx5X2Nsb3NlZAAAAAADAAAAAAAAAAhhc3NlbWJseQAAAAQAAAABAAAAAAAAAAVyb3VuZAAAAAAAAAYAAAAAAAAAAAAAAAZiZWFjb24AAAAAABMAAAAAAAAAAg==", "AAAABQAAAFlBIGNvbnRlbXBsYcOnw6NvIG7Do28gYWNvbnRlY2V1IHBvcnF1ZSBvIGZ1bmRvIGNvbXVtIGxpdnJlIG7Do28gY29icmlhIGEgY2FydGEgKGFydC4gMjMpLgAAAAAAAAAAAAAOTm90RW5vdWdoRnVuZHMAAAAAAAEAAAAQbm90X2Vub3VnaF9mdW5kcwAAAAIAAAAAAAAACGFzc2VtYmx5AAAABAAAAAEAAAAAAAAAAmJ5AAAAAAARAAAAAAAAAAI=", "AAAABQAAAEdWZXJzw6NvIDI6IHJlc3VtbyBkZSBjYWRhIGFzc2VtYmxlaWEgKHF1YW50b3MgZm9yYW0gY29udGVtcGxhZG9zIG5lbGEpLgAAAAAAAAAAD0Fzc2VtYmx5U3VtbWFyeQAAAAABAAAAEGFzc2VtYmx5X3N1bW1hcnkAAAACAAAAAAAAAAhhc3NlbWJseQAAAAQAAAABAAAAAAAAAAxjb250ZW1wbGF0ZWQAAAAEAAAAAAAAAAI=", "AAAABQAAAFhBIGNhcnRhIGRlIHVtIGluYWRpbXBsZW50ZSwgY2FuY2VsYWRhIGRlcG9pcyBkYSBjYXLDqm5jaWE7IG8gc2FsZG8gZGVsYSBlbnRyb3UgbmEgc29icmEuAAAAAAAAAA9MZXR0ZXJDYW5jZWxsZWQAAAAAAQAAABBsZXR0ZXJfY2FuY2VsbGVkAAAAAwAAAAAAAAAGbWVtYmVyAAAAAAATAAAAAQAAACZPIHNhbGRvIGRhIGNhcnRhLCBxdWUgZW50cm91IG5hIHNvYnJhLgAAAAAACHJlbGVhc2VkAAAACwAAAAAAAABZTyBxdWUgZWxlIHBhc3NhIGEgdGVyIG5hIGZhaXhhIDIgZG8gYWNlcnRvOiBvIHF1ZSBww7RzIG5vIGZ1bmRvIGNvbXVtIG1lbm9zIG8gcXVlIGdhc3RvdS4AAAAAAAAEb3dlZAAAAAsAAAAAAAAAAg==", "AAAABQAAAFVTYWxkbyBkZSB1bWEgY2FydGEgbsOjbyB1c2FkYSBwYWdvIGVtIGRpbmhlaXJvIGFvIHRpdHVsYXIsIG5vIGZpbSBkbyBncnVwbyAoYXJ0LiAzMSkuAAAAAAAAAAAAAA9MZXR0ZXJDYXNoZWRPdXQAAAAAAQAAABFsZXR0ZXJfY2FzaGVkX291dAAAAAAAAAIAAAAAAAAABm1lbWJlcgAAAAAAEwAAAAEAAAAAAAAABmFtb3VudAAAAAAACwAAAAAAAAAC", "AAAAAAAAAQlMYW5jZSBsaXZyZTogYW50ZWNpcGEgcGFyY2VsYXMgZnV0dXJhcyBwYXJhIHRlbnRhciBhIGNvbnRlbXBsYcOnw6NvIG5lc3RhIGFzc2VtYmxlaWEuClPDsyBxdWVtIGVzdMOhIGVtIGRpYSBlIGFpbmRhIG7Do28gZm9pIGNvbnRlbXBsYWRvLCBhdMOpIG8gc2FsZG8gZGV2ZWRvciwgdW0gcG9yIGFzc2VtYmxlaWEuClVtIGxhbmNlIGRlIGFzc2VtYmxlaWEgcGFzc2FkYSBxdWUgbsOjbyBmb2kgcmV0aXJhZG8gdm9sdGEgYSBxdWVtIG8gZGV1IGFudGVzIGRvIG5vdm8uAAAAAAAAA2JpZAAAAAACAAAAAAAAAAZtZW1iZXIAAAAAABMAAAAAAAAABmFtb3VudAAAAAAACwAAAAEAAAPpAAAAAgAAB9AAAAAKR3JvdXBFcnJvcgAA", "AAAAAAAAAZRQYWdhIGEgcHLDs3hpbWEgcGFyY2VsYSBkZXZpZGE6IGEgZGEgYXNzZW1ibGVpYSBlbSBhbmRhbWVudG8gb3UsIHBhcmEgcXVlbSBhdHJhc291LCBhCm1haXMgYW50aWdhIGVtIGFiZXJ0bzsgZGVwb2lzIGRhIMO6bHRpbWEgYXNzZW1ibGVpYSwgc8OzIGF0w6kgbyBmaW0gZGEgY2Fyw6puY2lhLiBBCmFzc2luYXR1cmEgZG8gbWVtYnJvIGNvYnJlIGEgY2hhbWFkYSBhbyBjb2ZyZSBlIGEgdHJhbnNmZXLDqm5jaWEgZG8gdEJSTCBkYSBjb250YSBkZWxlLgpRdWVtIGVzdGF2YSBpbmFkaW1wbGVudGUgZSBxdWl0YSBvIHF1ZSBkZXZpYSBzYWkgZGEgaW5hZGltcGzDqm5jaWEsIGUgYSBjYXJ0YSBkZWxlLCBzZQpob3V2ZXIsIMOpIGRlc2NvbmdlbGFkYSAobyB2YWxvciBkZWxhIGNvbnRpbnVvdSByZXNlcnZhZG8pLgAAAANwYXkAAAAAAQAAAAAAAAAGbWVtYmVyAAAAAAATAAAAAQAAA+kAAAACAAAH0AAAAApHcm91cEVycm9yAAA=", "AAAAAAAAAAAAAAAEam9pbgAAAAEAAAAAAAAABm1lbWJlcgAAAAAAEwAAAAEAAAPpAAAAAgAAB9AAAAAKR3JvdXBFcnJvcgAA", "AAAAAAAAAFBRdWFudGFzIG11ZGFuw6dhcyBkZSBjw7NkaWdvIGrDoSBhY29udGVjZXJhbSAodm90b3MgZGUgYW50ZXMgZGVsYXMgbsOjbyBjb250YW0pLgAAAAVlcG9jaAAAAAAAAAAAAAABAAAABA==", "AAAAAAAAAFZDb21lw6dhIGEgcHJpbWVpcmEgYXNzZW1ibGVpYSwgY29tIHRvZGFzIGFzIGNvdGFzIHByZWVuY2hpZGFzIGUgbyBzb3J0ZWFkb3IgZXNjb2xoaWRvLgAAAAAABXN0YXJ0AAAAAAAAAAAAAAEAAAPpAAAAAgAAB9AAAAAKR3JvdXBFcnJvcgAA", "AAAAAAAAAAAAAAAFc3RhdGUAAAAAAAAAAAAAAQAAB9AAAAAFU3RhdGUAAAA=", "AAAAAAAAALhRdWFudG9zIHZvdG9zIGVzdMOjbyBndWFyZGFkb3MgcGFyYSBlc3RlIGPDs2RpZ28gZSBlc3RhIGZpbmFsaWRhZGUsIG5hIMOpcG9jYSBhdHVhbCAob3MgZGUKcXVlbSBmaWNvdSBpbmFkaW1wbGVudGUgZGVwb2lzIGRlIHZvdGFyIGNvbnRpbnVhbSBndWFyZGFkb3MsIG1hcyBuw6NvIGNvbnRhbSBuYSBhcHJvdmHDp8OjbykuAAAABXZvdGVzAAAAAAAAAgAAAAAAAAAHcHVycG9zZQAAAAAEAAAAAAAAAARoYXNoAAAD7gAAACAAAAABAAAABA==", "AAAAAAAAAAAAAAAGYmVhY29uAAAAAAAAAAAAAQAAA+gAAAAT", "AAAAAAAAAFlPIGFkbWluIGNvbnZpZGEgcXVlbSBwb2RlIGVudHJhciAoYSBhZGVzw6NvLCBxdWUgbnVtYSBhZG1pbmlzdHJhZG9yYSBwYXNzYSBwb3IgYW7DoWxpc2UpLgAAAAAAAAZpbnZpdGUAAAAAAAEAAAAAAAAABm1lbWJlcgAAAAAAEwAAAAEAAAPpAAAAAgAAB9AAAAAKR3JvdXBFcnJvcgAA", "AAAAAAAAAAAAAAAGbWVtYmVyAAAAAAABAAAAAAAAAAZtZW1iZXIAAAAAABMAAAABAAAD6AAAB9AAAAAKTWVtYmVySW5mbwAA", "AAAAAAAAAAAAAAAGcGFyYW1zAAAAAAAAAAAAAQAAB9AAAAAGUGFyYW1zAAA=", "AAAAAAAAAGdBbnRlcyBkbyBpbsOtY2lvLCBvIGFkbWluIHBvZGUgdGlyYXIgdW0gY29udml0ZSBvdSB1bSBtZW1icm8gKHBvciBleGVtcGxvLCBxdWVtIG9jdXBvdSBhCmNvdGEgZSBzdW1pdSkuAAAAAAZyZW1vdmUAAAAAAAEAAAAAAAAABm1lbWJlcgAAAAAAEwAAAAEAAAPpAAAAAgAAB9AAAAAKR3JvdXBFcnJvcgAA", "AAAAAAAAAoNBY2VydG8gZmluYWwgZG8gZ3J1cG8gZW5jZXJyYWRvIChMZWkgMTEuNzk1LzIwMDgsIGFydHMuIDMwIGEgMzIpLCBkZXBvaXMgZGEgY2Fyw6puY2lhLgpGaXhhIGNvbW8gYSBzb2JyYSAobyBmdW5kbyBkZSByZXNlcnZhIGUgbyBmdW5kbyBjb211bSBsaXZyZSkgw6kgZGl2aWRpZGEsIGVtIHRyw6pzCmZhaXhhcyAodmVyIGBTZXR0bGVtZW50YCk6IHF1ZW0gcGFnb3UgdHVkbyBlIG51bmNhIGZvaSBjb250ZW1wbGFkbyByZWNlYmUgcHJpbWVpcm8gbwp2YWxvciBkYSBjYXJ0YSBlbSBkaW5oZWlybzsgcXVlbSBudW5jYSBmb2kgY29udGVtcGxhZG8gZSBuw6NvIHBhZ291IHR1ZG8gcmVjZWJlIGRlIHZvbHRhCm8gcXVlIHDDtHMgbm8gZnVuZG8gY29tdW07IG8gcmVzdG8sIGVtIHBhcnRlcyBpZ3VhaXMgZW50cmUgcXVlbSBwYWdvdSB0dWRvIChvdSwgc2UKbmluZ3XDqW0gcGFnb3UgdHVkbywgbmEgcHJvcG9yw6fDo28gZGFzIHBhcmNlbGFzIHBhZ2FzKS4gUXVhbHF1ZXIgdW0gY2hhbWEsIHVtYSB2ZXo7IGNhZGEKbWVtYnJvIHJlc2dhdGEgYSBzdWEgcGFydGUgY29tIGBjbGFpbV9zaGFyZWAsIGUgZGluaGVpcm8gcXVlIGVudHJhciBuYSBzb2JyYSBkZXBvaXMKKHVtYSBjYXJ0YSBjYW5jZWxhZGEpIHRhbWLDqW0gw6kgZGl2aWRpZG8uAAAAAAZzZXR0bGUAAAAAAAAAAAABAAAD6QAAB9AAAAAKU2V0dGxlbWVudAAAAAAH0AAAAApHcm91cEVycm9yAAA=", "AAAAAAAAACpRdWVtIGRldSBsYW5jZSBuYSBhc3NlbWJsZWlhIGVtIGFuZGFtZW50by4AAAAAAAdiaWRkZXJzAAAAAAAAAAABAAAD6gAAABM=", "AAAAAAAAACZRdWFudG8gbyBtZW1icm8gasOhIHJlc2dhdG91IGRhIHNvYnJhLgAAAAAAB2NsYWltZWQAAAAAAQAAAAAAAAAGbWVtYmVyAAAAAAATAAAAAQAAAAs=", "AAAAAAAAAAAAAAAHbWVtYmVycwAAAAAAAAAAAQAAA+oAAAAT", "AAAAAAAAAitUcm9jYSBvIGPDs2RpZ28gZG8gZ3J1cG8sIG5vIG1lc21vIGVuZGVyZcOnbyBlIGNvbSBvIG1lc21vIGVzdGFkby4gTyBhZG1pbiBwZWRlLCBlIHPDswpwYXJhIHVtIGPDs2RpZ28gYXByb3ZhZG8gcGVsYSBtYWlvcmlhIGRhcyBjb3RhcyBwYXJhIGVzc2EgZmluYWxpZGFkZTsgb3Mgdm90b3Mgc8Ojbwpjb25zdW1pZG9zLiBBbnRlcyBkbyBwcmltZWlybyBtZW1icm8sIG8gYWRtaW4gdHJvY2Egc296aW5oby4gRW5xdWFudG8gdW1hIGFzc2VtYmxlaWEKZXNwZXJhIGEgcm9kYWRhIGRvIHNvcnRlaW8sIG7Do287IHNlIGEgcm9kYWRhIG7Do28gZm9yIGVudHJlZ3VlIGVtIERSQVdfVElNRU9VVF9TRUNTCihvIHNvcnRlaW8gZmFsaGEgc2VtcHJlLCBwb3IgZXhlbXBsbyksIHF1YWxxdWVyIHVtIGV4ZWN1dGEgYSBhdHVhbGl6YcOnw6NvIGFwcm92YWRhLCBlIGVsYQpmaXhhIGp1bnRvIHVtYSByb2RhZGEgbm92YSwgZnV0dXJhLiBWb2x0YXIgYSB2ZXJzw6NvIMOpIG91dHJhIHRyb2NhLCBjb20gdm90b3Mgbm92b3MuIMOJIG8KcXVlIG8gYGN0ZyB1cGdyYWRlIGdyb3VwYCBjaGFtYS4AAAAAB3VwZ3JhZGUAAAAAAQAAAAAAAAANbmV3X3dhc21faGFzaAAAAAAAA+4AAAAgAAAAAQAAA+kAAAACAAAH0AAAAApHcm91cEVycm9yAAA=", "AAAAAAAAAAAAAAAHdmVyc2lvbgAAAAAAAAAAAQAAAAQ=", "AAAAAAAAAalSZWFsaXphIGEgYXNzZW1ibGVpYSBjb20gYSBhc3NpbmF0dXJhIGRhIHJvZGFkYSBmaXhhZGEgbm8gZmVjaGFtZW50by4gUXVhbHF1ZXIgdW0KY2hhbWE6IG8gc29ydGVhZG9yIGdyYXZhZG8gY29uZmVyZSBhIGFzc2luYXR1cmEsIGUgdW1hIGZhbHNhIGRlcnJ1YmEgYSBjaGFtYWRhLiBBCnByaW1laXJhIHZhZ2EgdmFpIHBvciBzb3J0ZWlvLCBhIHNlZ3VuZGEgcGVsbyBtYWlvciBsYW5jZSBlIGFzIHF1ZSBzb2JyYXJlbSBwb3Igbm92b3MKc29ydGVpb3MsIGNhZGEgdW1hIHPDsyBzZSBvIGZ1bmRvIGNvbXVtIGxpdnJlIGNvYnJpciBhIGNhcnRhLiBMYW5jZXMgcGVyZGVkb3JlcyBmaWNhbQplbSBjdXN0w7NkaWEgbm8gY29mcmUgYXTDqSBxdWVtIG9zIGRldSByZXRpcmFyIChgd2l0aGRyYXdfYmlkYCkuIERldm9sdmUgb3MgY29udGVtcGxhZG9zLgAAAAAAAAhhc3NlbWJsZQAAAAEAAAAAAAAABXBvaW50AAAAAAAD7gAAAGAAAAABAAAD6QAAA+oAAAATAAAH0AAAAApHcm91cEVycm9yAAA=", "AAAAAAAAAKNPIGdydXBvIGVzdMOhIGxpZ2FkbyBleGF0YW1lbnRlIGEgZXN0YSBtb2VkYSwgZXN0ZSBjb2ZyZSBlIGVzdGEgY2FydGEgKGFzIGxpZ2HDp8O1ZXMgZG8KY29uc3RydXRvciksIGUgbyBjb2ZyZSB0ZW0gYSBtZXNtYSBtb2VkYSBlIG8gbWVzbW8gdmFsb3IgZGUgY2FydGEgZG8gZ3J1cG8/AAAAAAhpc193aXJlZAAAAAMAAAAAAAAABXRva2VuAAAAAAAAEwAAAAAAAAAFdmF1bHQAAAAAAAATAAAAAAAAAAZjcmVkaXQAAAAAABMAAAABAAAAAQ==", "AAAAAAAAAEdRdWFudG8gbyBtZW1icm8gcG9kZSByZXNnYXRhciBhZ29yYSAoMCBhbnRlcyBkbyBhY2VydG8gb3Ugc2VtIGRpcmVpdG8pLgAAAAAJY2xhaW1hYmxlAAAAAAAAAQAAAAAAAAAGbWVtYmVyAAAAAAATAAAAAQAAAAs=", "AAAAAAAAAC9PIGdydXBvIGVzdMOhIHVzYW5kbyBleGF0YW1lbnRlIGVzdGUgc29ydGVhZG9yPwAAAAAJaXNfYmVhY29uAAAAAAAAAQAAAAAAAAAGYmVhY29uAAAAAAATAAAAAQAAAAE=", "AAAAAAAAAAAAAAAKaXNfaW52aXRlZAAAAAAAAQAAAAAAAAAGbWVtYmVyAAAAAAATAAAAAQAAAAE=", "AAAAAAAAAV1TZSBhIHJvZGFkYSBmaXhhZGEgbsOjbyBmb2kgZW50cmVndWUgZW0gRFJBV19USU1FT1VUX1NFQ1MgZSBvcyBtZW1icm9zIGFwcm92YXJhbSBvdXRybwpzb3J0ZWFkb3IgKGBzZXRfYmVhY29uYCksIHF1YWxxdWVyIHVtIGZpeGEgdW1hIG5vdmEgcm9kYWRhIGZ1dHVyYSBjb20gZWxlLiBDb20gbyBtZXNtbwpzb3J0ZWFkb3IsIG91IG91dHJvIGVuZGVyZcOnbyBjb20gbyBtZXNtbyBjw7NkaWdvLCBuw6NvOiBhIHJvZGFkYSBhbnRpZ2EgcG9kZSBqw6Egc2VyCnDDumJsaWNhIChiYXN0YSBhbGd1w6ltIGNoYW1hciBvIGBhc3NlbWJsZWApLCBlIHVtYSByb2RhZGEgbm92YSBzZXJpYSB1bSBzb3J0ZWlvIHJlZmVpdG8uAAAAAAAACnJldHJ5X2RyYXcAAAAAAAAAAAABAAAD6QAAAAYAAAfQAAAACkdyb3VwRXJyb3IAAA==", "AAAAAAAAAbhFc2NvbGhlIG8gc29ydGVhZG9yLiBBbnRlcyBkbyBwcmltZWlybyBtZW1icm8sIG8gYWRtaW4gZXNjb2xoZSBsaXZyZW1lbnRlICjDqSBvIHByaW1laXJvCmBjdGcgd2lyZWApOyBkZXBvaXMsIHPDsyB1bSBjb250cmF0byBjdWpvIGPDs2RpZ28gYSBtYWlvcmlhIGRhcyBjb3RhcyBhcHJvdm91IHBhcmEgZXN0YQpmaW5hbGlkYWRlLCBlIG9zIHZvdG9zIHPDo28gY29uc3VtaWRvcy4gTWVzbW8gZW5kZXJlw6dvIGRlIG5vdm86IG5hZGEgbXVkYSAobyB3aXJlIHJlcGV0ZQpvcyBwYXNzb3MpLiBCbG9xdWVhZG8gZW5xdWFudG8gdW1hIGFzc2VtYmxlaWEgZXNwZXJhIGEgcm9kYWRhIGRvIHNvcnRlaW8sIHNhbHZvIHNlIGEKcm9kYWRhIG7Do28gZm9pIGVudHJlZ3VlIGVtIERSQVdfVElNRU9VVF9TRUNTOyBhw60gcXVhbHF1ZXIgdW0gZXhlY3V0YSBhIHRyb2NhIGFwcm92YWRhLgAAAApzZXRfYmVhY29uAAAAAAABAAAAAAAAAAZiZWFjb24AAAAAABMAAAABAAAD6QAAAAIAAAfQAAAACkdyb3VwRXJyb3IAAA==", "AAAAAAAAACxDb21vIGEgc29icmEgw6kgZGl2aWRpZGEgKGRlcG9pcyBkbyBhY2VydG8pLgAAAApzZXR0bGVtZW50AAAAAAAAAAAAAQAAA+gAAAfQAAAAClNldHRsZW1lbnQAAA==", "AAAAAAAAANVQYWdhIGEgdW0gbWVtYnJvIGNvbSBkaXJlaXRvIGEgcGFydGUgZGVsZSBkYSBzb2JyYSBxdWUgYWluZGEgbsOjbyByZXNnYXRvdS4gUXVhbHF1ZXIgdW0KY2hhbWEgKG8gZGluaGVpcm8gdmFpIHNlbXByZSBwYXJhIG8gbWVtYnJvKS4gUG9kZSBzZXIgY2hhbWFkbyBkZSBub3ZvIHNlIGVudHJhciBtYWlzCmRpbmhlaXJvIG5hIHNvYnJhLiBEZXZvbHZlIG8gdmFsb3IgcGFnby4AAAAAAAALY2xhaW1fc2hhcmUAAAAAAQAAAAAAAAAGbWVtYmVyAAAAAAATAAAAAQAAA+kAAAALAAAH0AAAAApHcm91cEVycm9yAAA=", "AAAAAAAAAE9BIG1haW9yaWEgZGFzIGNvdGFzIGFwcm92b3UgZXN0ZSBjw7NkaWdvIHBhcmEgZXN0YSBmaW5hbGlkYWRlLCBuYSDDqXBvY2EgYXR1YWw/AAAAAAtpc19hcHByb3ZlZAAAAAACAAAAAAAAAAdwdXJwb3NlAAAAAAQAAAAAAAAABGhhc2gAAAPuAAAAIAAAAAEAAAAB", "AAAAAAAAABhSZXRpcmEgbyB2b3RvIGRvIG1lbWJyby4AAAALcmV2b2tlX2NvZGUAAAAAAwAAAAAAAAAGbWVtYmVyAAAAAAATAAAAAAAAAAdwdXJwb3NlAAAAAAQAAAAAAAAABGhhc2gAAAPuAAAAIAAAAAEAAAPpAAAAAgAAB9AAAAAKR3JvdXBFcnJvcgAA", "AAAAAAAAAKFWb3RvIGRlIHVtIG1lbWJybyBhdGl2byBhIGZhdm9yIGRlIHVtIGPDs2RpZ28gKGhhc2ggZG8gV0FTTSkgcGFyYSB1bWEgZmluYWxpZGFkZToKUFVSUE9TRV9VUEdSQURFICgxKSwgYXR1YWxpemFyIG8gZ3J1cG87IFBVUlBPU0VfQkVBQ09OICgyKSwgdHJvY2FyIG8gc29ydGVhZG9yLgAAAAAAAAxhcHByb3ZlX2NvZGUAAAADAAAAAAAAAAZtZW1iZXIAAAAAABMAAAAAAAAAB3B1cnBvc2UAAAAABAAAAAAAAAAEaGFzaAAAA+4AAAAgAAAAAQAAA+kAAAACAAAH0AAAAApHcm91cEVycm9yAAA=", "AAAAAAAAAQBNYXJjYSBjb21vIGluYWRpbXBsZW50ZSBxdWVtIG7Do28gcGFnb3UgdW1hIGFzc2VtYmxlaWEgasOhIGVuY2VycmFkYSBwYXJhIHBhZ2FtZW50by4KUXVhbHF1ZXIgdW0gY2hhbWEuIEEgY2FydGEgZG8gaW5hZGltcGxlbnRlIMOpIGNvbmdlbGFkYSwgbWVzbW8gdXNhZGEgZW0gcGFydGU7IG8gc2FsZG8KZGVsYSBjb250aW51YSByZXNlcnZhZG8sIHBhcmEgZWxlLCBhdMOpIGVsZSBwYWdhciBvIHF1ZSBkZXZlIG91IGF0w6kgbyBmaW0gZG8gZ3J1cG8uAAAADG1hcmtfZGVmYXVsdAAAAAEAAAAAAAAABm1lbWJlcgAAAAAAEwAAAAEAAAPpAAAAAgAAB9AAAAAKR3JvdXBFcnJvcgAA", "AAAAAAAAAQREZXZvbHZlIGEgcXVlbSBvIGRldSB1bSBsYW5jZSBxdWUgbsOjbyB2ZW5jZXUgKGRlIHVtYSBhc3NlbWJsZWlhIGrDoSByZWFsaXphZGEpLiBDYWRhIHVtCnJldGlyYSBvIHNldTogYSBhc3NlbWJsZWlhIG7Do28gZGV2b2x2ZSBsYW5jZSBwb3IgbGFuY2UsIG8gcXVlLCBjb20gbXVpdG9zIGxhbmNlcywKcGFzc2FyaWEgZG8gbGltaXRlIGRlIHVtYSB0cmFuc2HDp8Ojby4gTyBsYW5jZSBkYSBhc3NlbWJsZWlhIGVtIGFuZGFtZW50byBmaWNhIGF0w6kgZWxhLgAAAAx3aXRoZHJhd19iaWQAAAABAAAAAAAAAAZtZW1iZXIAAAAAABMAAAABAAAD6QAAAAsAAAfQAAAACkdyb3VwRXJyb3IAAA==", "AAAAAAAAAU1PIGNvZnJlIHByZWNpc2EgdGVyIG8gbWVzbW8gdmFsb3IgZGUgY2FydGEgZSBhIG1lc21hIG1vZWRhIGRvIGdydXBvOyBzZSBuw6NvIHRpdmVyLAp0b2RhIGNvbnRlbXBsYcOnw6NvIHNlcmlhIHJlY3VzYWRhIHBlbG8gY29mcmUsIGUgbyBkZXBsb3kgZmFsaGEgYXF1aS4gT3MgcGFyw6JtZXRyb3MKdGFtYsOpbSBzw6NvIGNvbmZlcmlkb3M6IHZhbG9yZXMgcG9zaXRpdm9zLCB0YXhhIG1haXMgZnVuZG8gZGUgcmVzZXJ2YSBhdMOpIDEwMCUgZGEKcGFyY2VsYSwgYXTDqSBNQVhfTUVNQkVSUyBjb3RhcyBlIGF0w6kgTUFYX1NMT1RTIGNvbnRlbXBsYcOnw7VlcyBwb3IgYXNzZW1ibGVpYS4AAAAAAAANX19jb25zdHJ1Y3RvcgAAAAAAAAsAAAAAAAAABWFkbWluAAAAAAAAEwAAAAAAAAAFdG9rZW4AAAAAAAATAAAAAAAAAAV2YXVsdAAAAAAAABMAAAAAAAAABmNyZWRpdAAAAAAAEwAAAAAAAAAMY3JlZGl0X3ZhbHVlAAAACwAAAAAAAAALaW5zdGFsbG1lbnQAAAAACwAAAAAAAAAHZmVlX2JwcwAAAAAEAAAAAAAAAAtyZXNlcnZlX2JwcwAAAAAEAAAAAAAAAAttYXhfbWVtYmVycwAAAAAEAAAAAAAAAAphc3NlbWJsaWVzAAAAAAAEAAAAAAAAAAtwZXJpb2Rfc2VjcwAAAAAGAAAAAA==", "AAAAAAAAAYtEZXBvaXMgZGEgY2Fyw6puY2lhLCBjYW5jZWxhIGEgY2FydGEgZGUgdW0gY29udGVtcGxhZG8gcXVlIG7Do28gcGFnb3UgdG9kYXMgYXMgcGFyY2VsYXMKKG1hcmNhbmRvLW8gaW5hZGltcGxlbnRlLCBzZSBuaW5ndcOpbSB0aW5oYSBtYXJjYWRvKS4gTyBzYWxkbyBpbnRlaXJvIHNhaSBkYSByZXNlcnZhIGUKZW50cmEgbmEgc29icmEgKGFudGVzIG91IGRlcG9pcyBkbyBhY2VydG86IGEgcGFydGUgZGUgY2FkYSB1bSBhY29tcGFuaGEpLCBlIGVsZSBwYXNzYSBhCnRlciwgbmEgZmFpeGEgMiBkbyBhY2VydG8sIG8gcXVlIHDDtHMgbm8gZnVuZG8gY29tdW0gbWVub3MgbyBxdWUgasOhIGdhc3RvdS4gUXVhbHF1ZXIgdW0KY2hhbWEuIERldm9sdmUgbyB2YWxvciBxdWUgZW50cm91IG5hIHNvYnJhLgAAAAANY2FuY2VsX2xldHRlcgAAAAAAAAEAAAAAAAAABm1lbWJlcgAAAAAAEwAAAAEAAAPpAAAACwAAB9AAAAAKR3JvdXBFcnJvcgAA", "AAAAAAAAAKZGZWNoYSBhIGFzc2VtYmxlaWEgZGVwb2lzIGRvIHByYXpvLiBRdWFscXVlciB1bSBjaGFtYS4gRml4YSBhIHJvZGFkYSBkbyBkcmFuZCBxdWUgdmFpCnNvcnRlYXIgKHVtYSBxdWUgYWluZGEgbsOjbyBzYWl1KSBlIGdyYXZhIG8gc29ydGVhZG9yIHZpZ2VudGUuIERldm9sdmUgYSByb2RhZGEuAAAAAAAOY2xvc2VfYXNzZW1ibHkAAAAAAAAAAAABAAAD6QAAAAYAAAfQAAAACkdyb3VwRXJyb3IAAA==", "AAAAAAAAANZEZXBvaXMgZGEgY2Fyw6puY2lhLCBxdWVtIHRlbSBjYXJ0YSBlIHBhZ291IHRvZGFzIGFzIHBhcmNlbGFzIHBvZGUgcmVjZWJlciBlbSBkaW5oZWlybyBvCnNhbGRvIHF1ZSBuw6NvIHVzb3UgKGFydC4gMzEsIEkpOiBzYWkgZGEgcmVzZXJ2YSBkYSBjYXJ0YSBkZWxlLCBzZW0gbWV4ZXIgbmEgc29icmEuIFPDsyBvCnRpdHVsYXIgcGVkZS4gRGV2b2x2ZSBvIHZhbG9yIHBhZ28uAAAAAAAPY2FzaF9vdXRfbGV0dGVyAAAAAAEAAAAAAAAABm1lbWJlcgAAAAAAEwAAAAEAAAPpAAAACwAAB9AAAAAKR3JvdXBFcnJvcgAA"]),
      options
    );
  }

   static deploy<T = Client>(args: { admin: string | Address; token: string | Address; vault: string | Address; credit: string | Address; credit_value: bigint; installment: bigint; fee_bps: number; reserve_bps: number; max_members: number; assemblies: number; period_secs: bigint }, options: MethodOptions & Omit<ContractClientOptions, 'contractId'> & { salt?: Uint8Array; address?: string; } & ({ wasmHash: Uint8Array | string; format?: "hex" | "base64"; externalRef?: never; } | { externalRef: ExternalExecutableRef; wasmHash?: never; format?: never; })): Promise<AssembledTransaction<T>> {
    return ContractClient.deploy(args, options);
  }
  public readonly fromJson = {
    bid : this.txFromJson<Result<null, GroupError>>,  pay : this.txFromJson<Result<null, GroupError>>,  join : this.txFromJson<Result<null, GroupError>>,  epoch : this.txFromJson<number>,  start : this.txFromJson<Result<null, GroupError>>,  state : this.txFromJson<State>,  votes : this.txFromJson<number>,  beacon : this.txFromJson<string | null>,  invite : this.txFromJson<Result<null, GroupError>>,  member : this.txFromJson<MemberInfo | null>,  params : this.txFromJson<Params>,  remove : this.txFromJson<Result<null, GroupError>>,  settle : this.txFromJson<Result<Settlement, GroupError>>,  bidders : this.txFromJson<Array<string>>,  claimed : this.txFromJson<bigint>,  members : this.txFromJson<Array<string>>,  upgrade : this.txFromJson<Result<null, GroupError>>,  version : this.txFromJson<number>,  assemble : this.txFromJson<Result<Array<string>, GroupError>>,  is_wired : this.txFromJson<boolean>,  claimable : this.txFromJson<bigint>,  is_beacon : this.txFromJson<boolean>,  is_invited : this.txFromJson<boolean>,  retry_draw : this.txFromJson<Result<bigint, GroupError>>,  set_beacon : this.txFromJson<Result<null, GroupError>>,  settlement : this.txFromJson<Settlement | null>,  claim_share : this.txFromJson<Result<bigint, GroupError>>,  is_approved : this.txFromJson<boolean>,  revoke_code : this.txFromJson<Result<null, GroupError>>,  approve_code : this.txFromJson<Result<null, GroupError>>,  mark_default : this.txFromJson<Result<null, GroupError>>,  withdraw_bid : this.txFromJson<Result<bigint, GroupError>>,  cancel_letter : this.txFromJson<Result<bigint, GroupError>>,  close_assembly : this.txFromJson<Result<bigint, GroupError>>,  cash_out_letter : this.txFromJson<Result<bigint, GroupError>>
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
  /**
   * Build a topics filter row for the "LetterCancelled" event, for use in `Api.EventFilter.topics` when calling `server.getEvents`. Omitted fields match any value.
   */
  letterCancelledEventFilter(topicValues?: { member?: string | Address }): string[] {
    return this.spec.eventTopicFilter("LetterCancelled", topicValues);
  }
  /**
   * Build a topics filter row for the "LetterCashedOut" event, for use in `Api.EventFilter.topics` when calling `server.getEvents`. Omitted fields match any value.
   */
  letterCashedOutEventFilter(topicValues?: { member?: string | Address }): string[] {
    return this.spec.eventTopicFilter("LetterCashedOut", topicValues);
  }
}