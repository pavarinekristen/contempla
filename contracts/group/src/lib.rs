#![no_std]
//! O grupo de consórcio. Regras da Lei 11.795/2008 que o contrato segue:
//!
//! - cada parcela soma a parte do fundo comum, a taxa de administração e o fundo de reserva
//!   (art. 27), e o cofre guarda cada parte num balde;
//! - a cada assembleia, contemplação por sorteio e por lance (art. 22, §1º), só entre quem
//!   está em dia;
//! - só contempla se o fundo comum livre cobrir a carta (art. 23);
//! - quem atrasa sai do sorteio e da votação, e a carta dele fica congelada (com o valor
//!   ainda reservado) até ele pagar o que deve; depois da última assembleia há uma carência
//!   de um período para as parcelas atrasadas;
//! - a cada assembleia, as vagas são o que falta contemplar dividido pelas assembleias que
//!   faltam (até MAX_SLOTS), então uma vaga perdida por falta de dinheiro volta depois;
//! - no fim (arts. 30 a 32), quem pagou tudo e nunca foi contemplado recebe primeiro, em
//!   dinheiro, o valor da carta (até o que pôs no fundo comum); quem nunca foi contemplado e
//!   não pagou tudo recebe de volta o que pôs no fundo comum; o resto da sobra é dividido entre
//!   quem pagou tudo (ou, se ninguém pagou tudo, na proporção das parcelas pagas); quem tem
//!   carta e pagou tudo pode trocar o saldo dela por dinheiro (art. 31); a carta de quem
//!   continuou inadimplente é cancelada e o saldo dela entra na sobra.
//!
//! Nenhuma operação paga uma lista de pessoas de uma vez: o lance que perdeu é retirado por
//! quem o deu (`withdraw_bid`) e cada membro resgata a própria parte da sobra
//! (`claim_share`). Assim o custo de cada transação não cresce com o número de lances ou de
//! membros além do que cabe no limite da rede (ver MAX_MEMBERS e MAX_SLOTS).
//!
//! O sorteio usa uma rodada do drand fixada no fechamento da assembleia, que ninguém conhece
//! antes de ser publicada, e o grupo grava junto qual sorteador confere a rodada.
//!
//! Mudanças de código passam pelos membros: cada voto diz para que serve (atualizar o grupo
//! ou trocar o sorteador), só conta depois que o grupo começa (com todas as cotas), precisa
//! da maioria de todas as cotas (membros marcados como inadimplentes não votam, salvo para
//! tirar o grupo de um sorteio preso), vale só na assembleia em que foi dado e até a próxima
//! mudança de código, e é consumido quando usado. Enquanto uma assembleia espera a rodada do sorteio, nada
//! muda; se a rodada não for entregue em 1 hora (o drand parou, o sorteio falha), uma mudança
//! aprovada pode ser executada por qualquer um, e a atualização do grupo fixa junto uma rodada
//! nova, futura: o código que vai sortear nunca é escolhido com o número já conhecido.

use soroban_sdk::{
    auth::{ContractContext, InvokerContractAuthEntry, SubContractInvocation},
    contract, contractclient, contracterror, contractevent, contractimpl, contracttype, panic_with_error, vec, Address,
    Bytes, BytesN, Env, Executable, IntoVal, Map, Symbol, Vec,
};

const DAY: u32 = 17_280;
const BUMP: u32 = 120 * DAY;
const THRESHOLD: u32 = BUMP - DAY;

/// Rodadas do drand entre o fechamento da assembleia e a rodada do sorteio (3 s cada): uns
/// 30 s, mais do que um ledger leva para fechar, para ninguém conhecer o número antes.
pub const DRAW_DELAY_ROUNDS: u64 = 10;

/// Se a rodada fixada não for entregue em 1 hora (o drand parou, o sorteador quebrou), os
/// membros podem aprovar outro sorteador (com outro código), e com ele qualquer pessoa fixa
/// uma rodada nova (`retry_draw`); ou aprovar uma atualização do grupo, que fixa uma rodada
/// nova junto. Com o mesmo código de sorteador, não: a rodada antiga já pode ser pública, e
/// uma rodada nova seria um sorteio refeito.
pub const DRAW_TIMEOUT_SECS: u64 = 3_600;

/// Teto de cotas de um grupo. O sorteio, a contagem de votos e o acerto leem a entrada de
/// cada membro numa transação só; o teste `largest_allowed_group_fits_the_network_limits`
/// roda um grupo deste tamanho inteiro, com o group em WASM e uma atualização aprovada, dentro
/// dos limites de transação da rede.
pub const MAX_MEMBERS: u32 = 100;
/// Teto de contemplações por assembleia (cotas divididas pelas assembleias, arredondado para
/// cima): cada contemplação emite uma carta e reserva o valor no cofre, na mesma transação.
pub const MAX_SLOTS: u32 = 4;

/// Finalidade de um voto: atualizar o código do grupo.
pub const PURPOSE_UPGRADE: u32 = 1;
/// Finalidade de um voto: trocar o sorteador.
pub const PURPOSE_BEACON: u32 = 2;

#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq, PartialOrd, Ord)]
#[repr(u32)]
pub enum GroupError {
    /// Código (hash do WASM) sem a aprovação da maioria das cotas para essa finalidade.
    NotApproved = 1,
    NotStarted = 2,
    AlreadyStarted = 3,
    GroupFull = 4,
    AlreadyMember = 5,
    NotMember = 6,
    /// O grupo só começa com todas as cotas preenchidas.
    NotFull = 7,
    /// A operação não vale nesta fase do grupo.
    WrongPhase = 8,
    /// Todas as parcelas até a assembleia em andamento já estão pagas.
    AlreadyPaid = 9,
    /// Falta pagar a parcela desta assembleia (ou de uma anterior).
    NotPaid = 10,
    AlreadyContemplated = 11,
    /// O lance passa do saldo devedor.
    BidTooHigh = 12,
    /// Já há lance deste membro nesta assembleia (e ele só pode ser retirado depois dela).
    BidExists = 13,
    /// Ainda não chegou a hora (prazo da assembleia, da nova tentativa de sorteio ou do fim
    /// da carência).
    TooEarly = 14,
    Defaulted = 15,
    NotInDefault = 16,
    AlreadyVoted = 17,
    NotVoted = 18,
    NoBeacon = 19,
    InvalidAmount = 20,
    /// Só entra no grupo quem o admin convidou.
    NotInvited = 21,
    /// Finalidade de voto desconhecida (use 1 para atualizar o grupo, 2 para o sorteador).
    UnknownPurpose = 22,
    /// Ninguém pagou parcela nenhuma: não há sobra de ninguém para dividir.
    NothingToSettle = 23,
    /// O cofre não tem o mesmo valor de carta ou a mesma moeda do grupo.
    Misconfigured = 24,
    /// Nenhum lance de assembleia passada para retirar.
    NoBidToWithdraw = 25,
    /// Nada novo a resgatar: a parte da sobra deste membro já foi paga.
    AlreadyClaimed = 26,
    /// Parâmetros do grupo fora dos limites (valores positivos, taxas até 100%, até
    /// MAX_MEMBERS cotas e até MAX_SLOTS contemplações por assembleia).
    InvalidParams = 27,
    /// Nenhuma carta congelada com saldo, de um inadimplente, para cancelar.
    NothingToCancel = 28,
    /// Rodada nova só com outro sorteador, aprovado pelos membros.
    SameBeacon = 29,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Params {
    pub credit_value: i128,
    pub installment: i128,
    pub fee_bps: u32,
    pub reserve_bps: u32,
    pub max_members: u32,
    pub assemblies: u32,
    pub period_secs: u64,
}

#[contracttype]
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct MemberInfo {
    /// Quantas parcelas (assembleias) já pagou.
    pub paid: u32,
    pub contemplated: bool,
    pub defaulted: bool,
    /// Parte do fundo comum já antecipada por lance, descontada das próximas parcelas.
    pub prepaid: i128,
    /// Quanto pôs no fundo comum: a parte de cada parcela paga e o lance que venceu.
    pub contributed: i128,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Phase {
    NotStarted,
    /// Recebendo parcelas e lances até o prazo da assembleia.
    Collecting,
    /// Fechada: espera a rodada do drand (número da rodada, sorteador gravado no fechamento).
    Drawing(u64, Address),
    /// Todas as assembleias realizadas. Até o `deadline` do estado é a carência: ainda se
    /// pagam parcelas atrasadas. Depois dela, qualquer um fecha o acerto final.
    Finished,
    /// Acerto fechado: cada membro com direito resgata a sua parte da sobra.
    Settled,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct State {
    /// Assembleia em andamento, a partir de 1 (0 antes do início).
    pub assembly: u32,
    /// A partir de quando a assembleia pode ser fechada; na fase Finished, o fim da carência.
    pub deadline: u64,
    pub phase: Phase,
    /// Quando a assembleia em sorteio foi fechada (ou a rodada refixada).
    pub closed_at: u64,
}

/// Votos para um código e uma finalidade, com a época em que foram dados: votos de uma
/// época anterior (antes de outra mudança de código) não contam.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct VoteSet {
    pub epoch: u32,
    pub voters: Vec<Address>,
}

/// Como a sobra é dividida, fixado no acerto, em três faixas, nesta ordem:
/// 1. cada um dos `pending` (pagou tudo e nunca foi contemplado) recebe até `refund`: o valor
///    da carta, limitado ao que ele pôs no fundo comum (art. 31);
/// 2. quem nunca foi contemplado e não pagou tudo recebe de volta o que pôs no fundo comum
///    (art. 30), em proporção, até `restitution` no total;
///    Os contemplados que deixaram de pagar entram nesta faixa quando a carta deles é
///    cancelada (o que puseram menos o que gastaram), antes ou depois do acerto: `restitution`
///    é só a parte dos nunca contemplados, e a soma cresce com as cartas canceladas;
/// 3. o resto, em partes iguais entre os `paid_up` que pagaram tudo ou, se ninguém pagou tudo,
///    na proporção das parcelas pagas (`installments` no total) pelos nunca contemplados, ou
///    por todos (`contemplated_share`) se nenhum dos nunca contemplados pagou nada.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Settlement {
    pub pending: u32,
    pub refund: i128,
    pub restitution: i128,
    pub paid_up: u32,
    pub installments: u32,
    pub contemplated_share: bool,
}

/// A carta de crédito, como o contrato `credit` a guarda.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Letter {
    pub value: i128,
    pub spent: i128,
    pub frozen: bool,
}

#[contracttype]
#[derive(Clone)]
enum DataKey {
    Admin,
    Token,
    Vault,
    Credit,
    Params,
    Beacon,
    State,
    Members,
    /// Lances da assembleia em andamento: membro e valor (o mesmo que o cofre guarda).
    Bidders,
    Invited(Address),
    Member(Address),
    Votes(u32, BytesN<32>),
    /// Conta as mudanças de código (atualização do grupo, troca do sorteador) e o início.
    Epoch,
    /// Alguém já entrou no grupo: daí em diante, mudança de código só com votos.
    Opened,
    Settlement,
    /// Quanto da sobra cada membro já resgatou, e o total resgatado.
    Claimed(Address),
    TotalClaimed,
    /// O que um contemplado que deixou de pagar recebe na faixa 2 (o que pôs no fundo comum
    /// menos o que gastou), fixado quando a carta dele é cancelada, e a soma de todos.
    Owed(Address),
    OwedTotal,
}

#[contractclient(name = "VaultClient")]
pub trait VaultInterface {
    fn deposit(env: Env, member: Address, common: i128, reserve_fund: i128, fee: i128);
    fn escrow_bid(env: Env, member: Address, amount: i128);
    fn refund_bid(env: Env, member: Address) -> i128;
    fn commit_bid(env: Env, member: Address) -> i128;
    fn settle_to(env: Env, member: Address, amount: i128);
    fn available(env: Env) -> i128;
    fn settleable(env: Env) -> i128;
    fn bid_of(env: Env, member: Address) -> i128;
    fn credit_value(env: Env) -> i128;
    fn token(env: Env) -> Address;
}

#[contractclient(name = "CreditClient")]
pub trait CreditInterface {
    fn issue(env: Env, holder: Address, value: i128);
    fn freeze(env: Env, holder: Address);
    fn unfreeze(env: Env, holder: Address);
    fn cancel(env: Env, holder: Address) -> i128;
    fn cash_out(env: Env, holder: Address) -> i128;
    fn letter(env: Env, holder: Address) -> Option<Letter>;
}

#[contractclient(name = "BeaconClient")]
pub trait BeaconInterface {
    fn verify(env: Env, round: u64, point: BytesN<96>) -> BytesN<32>;
    fn round_at(env: Env, timestamp: u64) -> u64;
}

#[contractevent]
pub struct Invited {
    #[topic]
    pub member: Address,
}

#[contractevent]
pub struct Removed {
    #[topic]
    pub member: Address,
}

#[contractevent]
pub struct Joined {
    #[topic]
    pub member: Address,
}

#[contractevent]
pub struct Paid {
    #[topic]
    pub installment: u32,
    #[topic]
    pub member: Address,
    pub common: i128,
}

/// O membro pagou o que devia e saiu da inadimplência.
#[contractevent]
pub struct Regularized {
    #[topic]
    pub member: Address,
    pub letter_unfrozen: bool,
}

#[contractevent]
pub struct BidPlaced {
    #[topic]
    pub assembly: u32,
    #[topic]
    pub member: Address,
    pub amount: i128,
}

/// Um lance que não venceu voltou a quem o deu.
#[contractevent]
pub struct BidWithdrawn {
    #[topic]
    pub member: Address,
    pub amount: i128,
}

#[contractevent]
pub struct AssemblyClosed {
    #[topic]
    pub assembly: u32,
    pub round: u64,
    pub beacon: Address,
}

#[contractevent]
pub struct DrawRetried {
    #[topic]
    pub assembly: u32,
    pub round: u64,
    pub beacon: Address,
}

#[contractevent]
pub struct Contemplated {
    #[topic]
    pub assembly: u32,
    #[topic]
    pub member: Address,
    /// `sorteio` ou `lance`.
    pub by: Symbol,
}

/// A contemplação não aconteceu porque o fundo comum livre não cobria a carta (art. 23).
#[contractevent]
pub struct NotEnoughFunds {
    #[topic]
    pub assembly: u32,
    pub by: Symbol,
}

#[contractevent]
pub struct AssemblyHeld {
    #[topic]
    pub assembly: u32,
    pub randomness: BytesN<32>,
}

/// Versão 2: resumo de cada assembleia (quantos foram contemplados nela).
#[contractevent]
pub struct AssemblySummary {
    #[topic]
    pub assembly: u32,
    pub contemplated: u32,
}

#[contractevent]
pub struct Defaulted {
    #[topic]
    pub member: Address,
    pub letter_frozen: bool,
}

#[contractevent]
pub struct CodeVote {
    #[topic]
    pub purpose: u32,
    #[topic]
    pub hash: BytesN<32>,
    pub member: Address,
    pub approve: bool,
}

#[contractevent]
pub struct BeaconSet {
    pub beacon: Address,
}

#[contractevent(data_format = "single-value")]
pub struct Upgraded {
    pub hash: BytesN<32>,
}

#[contractevent]
pub struct GroupSettled {
    pub pending: u32,
    pub paid_up: u32,
    /// A sobra no momento do acerto (o que aparecer depois também é dividido).
    pub pool: i128,
}

/// Saldo de uma carta não usada pago em dinheiro ao titular, no fim do grupo (art. 31).
#[contractevent]
pub struct LetterCashedOut {
    #[topic]
    pub member: Address,
    pub amount: i128,
}

#[contractevent]
pub struct ShareClaimed {
    #[topic]
    pub member: Address,
    pub amount: i128,
}

/// A carta de um inadimplente, cancelada depois da carência; o saldo dela entrou na sobra.
#[contractevent]
pub struct LetterCancelled {
    #[topic]
    pub member: Address,
    /// O saldo da carta, que entrou na sobra.
    pub released: i128,
    /// O que ele passa a ter na faixa 2 do acerto: o que pôs no fundo comum menos o que gastou.
    pub owed: i128,
}

#[contract]
pub struct Group;

fn get<V: soroban_sdk::TryFromVal<Env, soroban_sdk::Val>>(env: &Env, key: &DataKey) -> Option<V> {
    env.storage().instance().extend_ttl(THRESHOLD, BUMP);
    env.storage().instance().get(key)
}

fn set<V: soroban_sdk::IntoVal<Env, soroban_sdk::Val>>(env: &Env, key: &DataKey, value: &V) {
    env.storage().instance().set(key, value);
}

fn set_persistent<V: soroban_sdk::IntoVal<Env, soroban_sdk::Val>>(env: &Env, key: &DataKey, value: &V) {
    env.storage().persistent().set(key, value);
    env.storage().persistent().extend_ttl(key, THRESHOLD, BUMP);
}

fn admin(env: &Env) -> Address {
    get(env, &DataKey::Admin).unwrap()
}

fn params(env: &Env) -> Params {
    get(env, &DataKey::Params).unwrap()
}

fn state(env: &Env) -> State {
    get(env, &DataKey::State).unwrap()
}

fn members(env: &Env) -> Vec<Address> {
    get(env, &DataKey::Members).unwrap_or(Vec::new(env))
}

fn member(env: &Env, m: &Address) -> Option<MemberInfo> {
    env.storage().persistent().get(&DataKey::Member(m.clone()))
}

fn save_member(env: &Env, m: &Address, info: &MemberInfo) {
    set_persistent(env, &DataKey::Member(m.clone()), info);
}

fn vault(env: &Env) -> VaultClient<'_> {
    VaultClient::new(env, &get::<Address>(env, &DataKey::Vault).unwrap())
}

fn credit(env: &Env) -> CreditClient<'_> {
    CreditClient::new(env, &get::<Address>(env, &DataKey::Credit).unwrap())
}

fn epoch(env: &Env) -> u32 {
    get(env, &DataKey::Epoch).unwrap_or(0)
}

/// Uma mudança de código aconteceu: os votos dados antes, para qualquer código, deixam de valer.
fn bump_epoch(env: &Env) {
    set(env, &DataKey::Epoch, &(epoch(env) + 1));
}

/// Quem votou neste código para esta finalidade, na época atual.
fn votes(env: &Env, purpose: u32, hash: &BytesN<32>) -> Vec<Address> {
    match env.storage().persistent().get::<_, VoteSet>(&DataKey::Votes(purpose, hash.clone())) {
        Some(v) if v.epoch == epoch(env) => v.voters,
        _ => Vec::new(env),
    }
}

fn save_votes(env: &Env, purpose: u32, hash: &BytesN<32>, voters: &Vec<Address>) {
    set_persistent(env, &DataKey::Votes(purpose, hash.clone()), &VoteSet { epoch: epoch(env), voters: voters.clone() });
}

fn check_purpose(purpose: u32) -> Result<(), GroupError> {
    if purpose == PURPOSE_UPGRADE || purpose == PURPOSE_BEACON {
        Ok(())
    } else {
        Err(GroupError::UnknownPurpose)
    }
}

/// Pagou todas as parcelas do grupo e não está inadimplente: tem parte na sobra (art. 32).
fn paid_all(p: &Params, info: &MemberInfo) -> bool {
    info.paid >= p.assemblies && !info.defaulted
}

/// Quantas parcelas alguém precisa ter pago para estar em dia, nesta fase: todas as das
/// assembleias já fechadas para pagamento.
fn due(env: &Env, st: &State) -> u32 {
    match st.phase {
        Phase::NotStarted => 0,
        Phase::Collecting => st.assembly - 1,
        Phase::Drawing(..) => st.assembly,
        Phase::Finished | Phase::Settled => params(env).assemblies,
    }
}

/// A carência depois da última assembleia já acabou (ou o acerto já foi fechado)?
fn grace_over(env: &Env, st: &State) -> bool {
    match st.phase {
        Phase::Finished => env.ledger().timestamp() >= st.deadline,
        Phase::Settled => true,
        _ => false,
    }
}

/// A maioria de todas as cotas aprovou este código para esta finalidade? Só votam membros
/// não marcados como inadimplentes (salvo com o sorteio preso), mas a maioria é das cotas:
/// marcar inadimplentes não baixa o número de votos necessários. Antes do início (cotas ainda
/// abertas) nenhuma aprovação conta.
fn approved(env: &Env, purpose: u32, hash: &BytesN<32>) -> bool {
    let st = state(env);
    if st.phase == Phase::NotStarted {
        return false;
    }
    // Com o sorteio preso, todas as cotas votam: senão, marcar inadimplentes (ninguém paga
    // durante o sorteio) poderia deixar o grupo sem maioria possível para sair dele.
    let stuck = draw_timed_out(env, &st);
    let mut count: u32 = 0;
    for v in votes(env, purpose, hash).iter() {
        if member(env, &v).is_some_and(|info| stuck || !info.defaulted) {
            count += 1;
        }
    }
    count * 2 > params(env).max_members
}

/// Os votos valem para uma mudança só: usados, somem, e a época muda.
fn consume(env: &Env, purpose: u32, hash: &BytesN<32>) {
    env.storage().persistent().remove(&DataKey::Votes(purpose, hash.clone()));
    bump_epoch(env);
}

/// A assembleia em sorteio esperou mais que DRAW_TIMEOUT_SECS pela rodada?
fn draw_timed_out(env: &Env, st: &State) -> bool {
    matches!(st.phase, Phase::Drawing(..)) && env.ledger().timestamp() >= st.closed_at + DRAW_TIMEOUT_SECS
}

/// Alguém já entrou no grupo (mesmo que tenha sido removido depois)?
fn opened(env: &Env) -> bool {
    get(env, &DataKey::Opened).unwrap_or(false)
}

/// Quem pode pedir uma mudança de código (já aprovada pelos membros): o admin; e, com uma
/// assembleia presa no sorteio além do limite de espera, qualquer um, para o grupo não
/// depender do admin para sair do impasse. Devolve se o sorteio está preso.
fn authorize_change(env: &Env, st: &State) -> Result<bool, GroupError> {
    if matches!(st.phase, Phase::Drawing(..)) {
        if !draw_timed_out(env, st) {
            return Err(GroupError::WrongPhase);
        }
        return Ok(true);
    }
    admin(env).require_auth();
    Ok(false)
}

/// Pagou tudo e nunca foi contemplado: faixa 1 do acerto (art. 31).
fn pending(p: &Params, info: &MemberInfo) -> bool {
    paid_all(p, info) && !info.contemplated
}

fn owed(env: &Env, m: &Address) -> i128 {
    env.storage().persistent().get(&DataKey::Owed(m.clone())).unwrap_or(0)
}

fn owed_total(env: &Env) -> i128 {
    get(env, &DataKey::OwedTotal).unwrap_or(0)
}

/// Faixa 2 do acerto (art. 30): quem nunca foi contemplado e não pagou tudo recebe o que pôs
/// no fundo comum; o contemplado que deixou de pagar, o que pôs menos o que gastou, fixado no
/// cancelamento da carta dele.
fn restitution_of(env: &Env, p: &Params, m: &Address, info: &MemberInfo) -> i128 {
    if paid_all(p, info) {
        0
    } else if info.contemplated {
        owed(env, m)
    } else {
        info.contributed
    }
}

/// Entra na divisão proporcional da faixa 3 (quando ninguém pagou tudo)?
fn shares_pro_rata(s: &Settlement, info: &MemberInfo) -> bool {
    info.paid > 0 && (s.contemplated_share || !info.contemplated)
}

/// Tem alguma parte na sobra?
fn has_share(env: &Env, p: &Params, s: &Settlement, m: &Address, info: &MemberInfo) -> bool {
    pending(p, info)
        || restitution_of(env, p, m, info) > 0
        || if s.paid_up > 0 { paid_all(p, info) } else { shares_pro_rata(s, info) }
}

/// Quanto cabe ao membro de uma sobra que já somou `cumulative` (o que está no cofre mais o
/// que já foi resgatado), somando as três faixas. Cresce com `cumulative`, e a soma de todos
/// nunca passa dele.
fn entitled(env: &Env, p: &Params, s: &Settlement, m: &Address, info: &MemberInfo, cumulative: i128) -> i128 {
    let mut total = 0;
    let first = s.refund * s.pending as i128;
    if s.pending > 0 && pending(p, info) {
        total += s.refund.min(cumulative / s.pending as i128);
    }
    // A faixa 2 cresce com as cartas canceladas depois do acerto; como cada cancelamento põe
    // na sobra pelo menos o que acrescenta à faixa, a parte de ninguém diminui.
    let second = s.restitution + owed_total(env);
    let after_first = (cumulative - first).max(0);
    let r = restitution_of(env, p, m, info);
    if r > 0 && second > 0 {
        total += after_first.min(second) * r / second;
    }
    let rest = (after_first - second).max(0);
    if s.paid_up > 0 {
        if paid_all(p, info) {
            total += rest / s.paid_up as i128;
        }
    } else if s.installments > 0 && shares_pro_rata(s, info) {
        total += rest * info.paid as i128 / s.installments as i128;
    }
    total
}

fn claimed(env: &Env, m: &Address) -> i128 {
    env.storage().persistent().get(&DataKey::Claimed(m.clone())).unwrap_or(0)
}

/// Quanto o membro ainda pode resgatar: a parte dele de tudo o que a sobra já teve (o que
/// está no cofre mais o que já foi resgatado), menos o que ele já resgatou. Se aparecer
/// dinheiro depois do acerto (uma carta cancelada), a parte de cada um cresce junto.
fn claimable(env: &Env, m: &Address) -> i128 {
    let Some(s) = get::<Settlement>(env, &DataKey::Settlement) else {
        return 0;
    };
    let Some(info) = member(env, m) else {
        return 0;
    };
    let p = params(env);
    if !has_share(env, &p, &s, m, &info) {
        return 0;
    }
    let total_claimed: i128 = get(env, &DataKey::TotalClaimed).unwrap_or(0);
    let cumulative = vault(env).settleable() + total_claimed;
    entitled(env, &p, &s, m, &info, cumulative) - claimed(env, m)
}

/// Escolhe um índice em 0..n (n > 0) a partir do número aleatório da rodada, sem viés de
/// módulo. `purpose` separa escolhas independentes feitas com o mesmo número. Adaptado de
/// nema1502/stellar-randomness-examples (Apache-2.0), função `pick`.
fn pick(env: &Env, random: &BytesN<32>, purpose: &[u8], n: u32) -> u32 {
    let n = n as u64;
    let limit = u64::MAX - u64::MAX % n;
    let mut counter: u32 = 0;
    loop {
        let mut input = Bytes::from_array(env, &random.to_array());
        input.extend_from_slice(purpose);
        input.extend_from_array(&counter.to_be_bytes());
        let digest = env.crypto().sha256(&input).to_array();
        let x = u64::from_be_bytes(digest[..8].try_into().unwrap());
        if x < limit {
            return (x % n) as u32;
        }
        counter += 1;
    }
}

/// Autoriza, em nome do grupo, a reserva que a carta vai pedir ao cofre: quem chama o
/// cofre é a carta, e o cofre exige também a assinatura do grupo.
fn authorize_reserve(env: &Env, holder: &Address, amount: i128) {
    let vault_id: Address = get(env, &DataKey::Vault).unwrap();
    env.authorize_as_current_contract(vec![
        env,
        InvokerContractAuthEntry::Contract(SubContractInvocation {
            context: ContractContext {
                contract: vault_id,
                fn_name: Symbol::new(env, "reserve"),
                args: (holder.clone(), amount).into_val(env),
            },
            sub_invocations: vec![env],
        }),
    ]);
}

/// Emite a carta do contemplado, com o valor reservado no cofre na mesma transação.
fn contemplate(env: &Env, assembly: u32, winner: &Address, value: i128, by: Symbol) {
    let mut info = member(env, winner).unwrap();
    info.contemplated = true;
    save_member(env, winner, &info);
    authorize_reserve(env, winner, value);
    credit(env).issue(winner, &value);
    Contemplated { assembly, member: winner.clone(), by }.publish(env);
}

/// Um sorteio entre quem pagou esta assembleia, não foi contemplado e não está inadimplente.
/// `n` separa sorteios da mesma assembleia. Contempla só se o fundo comum livre cobrir a
/// carta (art. 23). Devolve se contemplou alguém.
fn draw(env: &Env, assembly: u32, randomness: &BytesN<32>, n: u32, winners: &mut Vec<Address>, p: &Params, vault: &VaultClient) -> bool {
    let mut eligible = Vec::new(env);
    for m in members(env).iter() {
        let info = member(env, &m).unwrap();
        if info.paid >= assembly && !info.contemplated && !info.defaulted {
            eligible.push_back(m);
        }
    }
    if eligible.is_empty() {
        return false;
    }
    let c = n.to_be_bytes();
    let tag = [b's', b'o', b'r', b't', b'e', b'i', b'o', c[0], c[1], c[2], c[3]];
    let w = eligible.get(pick(env, randomness, &tag, eligible.len())).unwrap();
    if vault.available() < p.credit_value {
        NotEnoughFunds { assembly, by: Symbol::new(env, "sorteio") }.publish(env);
        return false;
    }
    contemplate(env, assembly, &w, p.credit_value, Symbol::new(env, "sorteio"));
    winners.push_back(w);
    true
}

#[contractimpl]
impl Group {
    /// O cofre precisa ter o mesmo valor de carta e a mesma moeda do grupo; se não tiver,
    /// toda contemplação seria recusada pelo cofre, e o deploy falha aqui. Os parâmetros
    /// também são conferidos: valores positivos, taxa mais fundo de reserva até 100% da
    /// parcela, até MAX_MEMBERS cotas e até MAX_SLOTS contemplações por assembleia.
    #[allow(clippy::too_many_arguments)]
    pub fn __constructor(
        env: Env,
        admin: Address,
        token: Address,
        vault: Address,
        credit: Address,
        credit_value: i128,
        installment: i128,
        fee_bps: u32,
        reserve_bps: u32,
        max_members: u32,
        assemblies: u32,
        period_secs: u64,
    ) {
        if credit_value <= 0
            || installment <= 0
            || fee_bps + reserve_bps > 10_000
            || max_members == 0
            || max_members > MAX_MEMBERS
            || assemblies == 0
            || max_members.div_ceil(assemblies) > MAX_SLOTS
            || period_secs == 0
        {
            panic_with_error!(&env, GroupError::InvalidParams);
        }
        let v = VaultClient::new(&env, &vault);
        if v.credit_value() != credit_value || v.token() != token {
            panic_with_error!(&env, GroupError::Misconfigured);
        }
        set(&env, &DataKey::Admin, &admin);
        set(&env, &DataKey::Token, &token);
        set(&env, &DataKey::Vault, &vault);
        set(&env, &DataKey::Credit, &credit);
        set(&env, &DataKey::Params, &Params { credit_value, installment, fee_bps, reserve_bps, max_members, assemblies, period_secs });
        set(&env, &DataKey::State, &State { assembly: 0, deadline: 0, phase: Phase::NotStarted, closed_at: 0 });
        set(&env, &DataKey::Members, &Vec::<Address>::new(&env));
        set(&env, &DataKey::Bidders, &Map::<Address, i128>::new(&env));
        env.storage().instance().extend_ttl(THRESHOLD, BUMP);
    }

    /// Escolhe o sorteador. Antes do primeiro membro, o admin escolhe livremente (é o primeiro
    /// `ctg wire`); depois, só um contrato cujo código a maioria das cotas aprovou para esta
    /// finalidade, e os votos são consumidos. Mesmo endereço de novo: nada muda (o wire repete
    /// os passos). Bloqueado enquanto uma assembleia espera a rodada do sorteio, salvo se a
    /// rodada não foi entregue em DRAW_TIMEOUT_SECS; aí qualquer um executa a troca aprovada.
    pub fn set_beacon(env: Env, beacon: Address) -> Result<(), GroupError> {
        // O mesmo sorteador de novo não muda nada, em qualquer fase: o `ctg wire` roda a
        // qualquer hora, inclusive com um sorteio pendente.
        if get::<Address>(&env, &DataKey::Beacon) == Some(beacon.clone()) {
            return Ok(());
        }
        let st = state(&env);
        authorize_change(&env, &st)?;
        if !opened(&env) {
            bump_epoch(&env);
        } else {
            let hash = match beacon.executable() {
                Some(Executable::Wasm(hash)) if approved(&env, PURPOSE_BEACON, &hash) => hash,
                _ => return Err(GroupError::NotApproved),
            };
            consume(&env, PURPOSE_BEACON, &hash);
        }
        set(&env, &DataKey::Beacon, &beacon);
        BeaconSet { beacon }.publish(&env);
        Ok(())
    }

    /// O admin convida quem pode entrar (a adesão, que numa administradora passa por análise).
    pub fn invite(env: Env, member: Address) -> Result<(), GroupError> {
        admin(&env).require_auth();
        if state(&env).phase != Phase::NotStarted {
            return Err(GroupError::AlreadyStarted);
        }
        set_persistent(&env, &DataKey::Invited(member.clone()), &true);
        Invited { member }.publish(&env);
        Ok(())
    }

    /// Antes do início, o admin pode tirar um convite ou um membro (por exemplo, quem ocupou a
    /// cota e sumiu).
    pub fn remove(env: Env, member: Address) -> Result<(), GroupError> {
        admin(&env).require_auth();
        if state(&env).phase != Phase::NotStarted {
            return Err(GroupError::AlreadyStarted);
        }
        let mut list = members(&env);
        if let Some(i) = list.first_index_of(&member) {
            list.remove(i);
            set(&env, &DataKey::Members, &list);
            env.storage().persistent().remove(&DataKey::Member(member.clone()));
        }
        env.storage().persistent().remove(&DataKey::Invited(member.clone()));
        Removed { member }.publish(&env);
        Ok(())
    }

    pub fn join(env: Env, member: Address) -> Result<(), GroupError> {
        member.require_auth();
        if state(&env).phase != Phase::NotStarted {
            return Err(GroupError::AlreadyStarted);
        }
        if !env.storage().persistent().has(&DataKey::Invited(member.clone())) {
            return Err(GroupError::NotInvited);
        }
        // Sem sorteador ligado, o grupo nunca começaria: e, com alguém dentro, ligar um já
        // exigiria votos, que antes do início não contam.
        if get::<Address>(&env, &DataKey::Beacon).is_none() {
            return Err(GroupError::NoBeacon);
        }
        let mut list = members(&env);
        if list.len() >= params(&env).max_members {
            return Err(GroupError::GroupFull);
        }
        if list.contains(&member) {
            return Err(GroupError::AlreadyMember);
        }
        list.push_back(member.clone());
        set(&env, &DataKey::Members, &list);
        set(&env, &DataKey::Opened, &true);
        save_member(&env, &member, &MemberInfo::default());
        Joined { member }.publish(&env);
        Ok(())
    }

    /// Começa a primeira assembleia, com todas as cotas preenchidas e o sorteador escolhido.
    pub fn start(env: Env) -> Result<(), GroupError> {
        admin(&env).require_auth();
        if state(&env).phase != Phase::NotStarted {
            return Err(GroupError::AlreadyStarted);
        }
        let p = params(&env);
        if members(&env).len() < p.max_members {
            return Err(GroupError::NotFull);
        }
        if get::<Address>(&env, &DataKey::Beacon).is_none() {
            return Err(GroupError::NoBeacon);
        }
        let deadline = env.ledger().timestamp() + p.period_secs;
        set(&env, &DataKey::State, &State { assembly: 1, deadline, phase: Phase::Collecting, closed_at: 0 });
        // Votos dados antes do início (com as cotas ainda mudando) não valem depois dele.
        bump_epoch(&env);
        Ok(())
    }

    /// Paga a próxima parcela devida: a da assembleia em andamento ou, para quem atrasou, a
    /// mais antiga em aberto; depois da última assembleia, só até o fim da carência. A
    /// assinatura do membro cobre a chamada ao cofre e a transferência do tBRL da conta dele.
    /// Quem estava inadimplente e quita o que devia sai da inadimplência, e a carta dele, se
    /// houver, é descongelada (o valor dela continuou reservado).
    pub fn pay(env: Env, member: Address) -> Result<(), GroupError> {
        member.require_auth();
        let st = state(&env);
        let open = match st.phase {
            Phase::Collecting => true,
            Phase::Finished => env.ledger().timestamp() < st.deadline,
            _ => false,
        };
        if !open {
            return Err(GroupError::WrongPhase);
        }
        let mut info = self::member(&env, &member).ok_or(GroupError::NotMember)?;
        let installment = info.paid + 1;
        if installment > st.assembly {
            return Err(GroupError::AlreadyPaid);
        }
        let p = params(&env);
        let from_prepaid = info.prepaid.min(p.installment);
        let common = p.installment - from_prepaid;
        let fee = p.installment * p.fee_bps as i128 / 10_000;
        let reserve_fund = p.installment * p.reserve_bps as i128 / 10_000;
        info.prepaid -= from_prepaid;
        info.paid = installment;
        info.contributed += common;
        // Em dia: nenhuma parcela de assembleia já encerrada em aberto.
        let regularized = info.defaulted && info.paid >= due(&env, &st);
        if regularized {
            info.defaulted = false;
        }
        save_member(&env, &member, &info);
        vault(&env).deposit(&member, &common, &reserve_fund, &fee);
        Paid { installment, member: member.clone(), common }.publish(&env);
        if regularized {
            if info.contemplated {
                credit(&env).unfreeze(&member);
            }
            Regularized { member, letter_unfrozen: info.contemplated }.publish(&env);
        }
        Ok(())
    }

    /// Lance livre: antecipa parcelas futuras para tentar a contemplação nesta assembleia.
    /// Só quem está em dia e ainda não foi contemplado, até o saldo devedor, um por assembleia.
    /// Um lance de assembleia passada que não foi retirado volta a quem o deu antes do novo.
    pub fn bid(env: Env, member: Address, amount: i128) -> Result<(), GroupError> {
        member.require_auth();
        let st = state(&env);
        if st.phase != Phase::Collecting {
            return Err(GroupError::WrongPhase);
        }
        let info = self::member(&env, &member).ok_or(GroupError::NotMember)?;
        if info.defaulted {
            return Err(GroupError::Defaulted);
        }
        if info.contemplated {
            return Err(GroupError::AlreadyContemplated);
        }
        if info.paid < st.assembly {
            return Err(GroupError::NotPaid);
        }
        if amount <= 0 {
            return Err(GroupError::InvalidAmount);
        }
        let p = params(&env);
        let debt = p.installment * (p.assemblies - info.paid) as i128 - info.prepaid;
        if amount > debt {
            return Err(GroupError::BidTooHigh);
        }
        let mut bids: Map<Address, i128> = get(&env, &DataKey::Bidders).unwrap();
        if bids.contains_key(member.clone()) {
            return Err(GroupError::BidExists);
        }
        bids.set(member.clone(), amount);
        set(&env, &DataKey::Bidders, &bids);
        let vault = vault(&env);
        if vault.bid_of(&member) > 0 {
            let old = vault.refund_bid(&member);
            BidWithdrawn { member: member.clone(), amount: old }.publish(&env);
        }
        vault.escrow_bid(&member, &amount);
        BidPlaced { assembly: st.assembly, member, amount }.publish(&env);
        Ok(())
    }

    /// Devolve a quem o deu um lance que não venceu (de uma assembleia já realizada). Cada um
    /// retira o seu: a assembleia não devolve lance por lance, o que, com muitos lances,
    /// passaria do limite de uma transação. O lance da assembleia em andamento fica até ela.
    pub fn withdraw_bid(env: Env, member: Address) -> Result<i128, GroupError> {
        member.require_auth();
        let bids: Map<Address, i128> = get(&env, &DataKey::Bidders).unwrap();
        if bids.contains_key(member.clone()) {
            return Err(GroupError::BidExists);
        }
        let vault = vault(&env);
        if vault.bid_of(&member) <= 0 {
            return Err(GroupError::NoBidToWithdraw);
        }
        let amount = vault.refund_bid(&member);
        BidWithdrawn { member, amount }.publish(&env);
        Ok(amount)
    }

    /// Fecha a assembleia depois do prazo. Qualquer um chama. Fixa a rodada do drand que vai
    /// sortear (uma que ainda não saiu) e grava o sorteador vigente. Devolve a rodada.
    pub fn close_assembly(env: Env) -> Result<u64, GroupError> {
        let mut st = state(&env);
        if st.phase != Phase::Collecting {
            return Err(GroupError::WrongPhase);
        }
        let now = env.ledger().timestamp();
        if now < st.deadline {
            return Err(GroupError::TooEarly);
        }
        let beacon: Address = get(&env, &DataKey::Beacon).ok_or(GroupError::NoBeacon)?;
        let round = BeaconClient::new(&env, &beacon).round_at(&now) + DRAW_DELAY_ROUNDS;
        st.phase = Phase::Drawing(round, beacon.clone());
        st.closed_at = now;
        set(&env, &DataKey::State, &st);
        // Votos dados antes do fechamento não servem para mexer no sorteio pendente: se ele
        // ficar preso, a saída precisa de votos dados depois, por uma maioria das cotas.
        bump_epoch(&env);
        AssemblyClosed { assembly: st.assembly, round, beacon }.publish(&env);
        Ok(round)
    }

    /// Se a rodada fixada não foi entregue em DRAW_TIMEOUT_SECS e os membros aprovaram outro
    /// sorteador (`set_beacon`), qualquer um fixa uma nova rodada futura com ele. Com o mesmo
    /// sorteador, ou outro endereço com o mesmo código, não: a rodada antiga pode já ser
    /// pública (basta alguém chamar o `assemble`), e uma rodada nova seria um sorteio refeito.
    pub fn retry_draw(env: Env) -> Result<u64, GroupError> {
        let mut st = state(&env);
        let recorded = match &st.phase {
            Phase::Drawing(_, b) => b.clone(),
            _ => return Err(GroupError::WrongPhase),
        };
        if !draw_timed_out(&env, &st) {
            return Err(GroupError::TooEarly);
        }
        let now = env.ledger().timestamp();
        let beacon: Address = get(&env, &DataKey::Beacon).ok_or(GroupError::NoBeacon)?;
        if beacon == recorded || beacon.executable() == recorded.executable() {
            return Err(GroupError::SameBeacon);
        }
        let round = BeaconClient::new(&env, &beacon).round_at(&now) + DRAW_DELAY_ROUNDS;
        st.phase = Phase::Drawing(round, beacon.clone());
        st.closed_at = now;
        set(&env, &DataKey::State, &st);
        DrawRetried { assembly: st.assembly, round, beacon }.publish(&env);
        Ok(round)
    }

    /// Realiza a assembleia com a assinatura da rodada fixada no fechamento. Qualquer um
    /// chama: o sorteador gravado confere a assinatura, e uma falsa derruba a chamada. A
    /// primeira vaga vai por sorteio, a segunda pelo maior lance e as que sobrarem por novos
    /// sorteios, cada uma só se o fundo comum livre cobrir a carta. Lances perdedores ficam
    /// em custódia no cofre até quem os deu retirar (`withdraw_bid`). Devolve os contemplados.
    pub fn assemble(env: Env, point: BytesN<96>) -> Result<Vec<Address>, GroupError> {
        let mut st = state(&env);
        let (round, beacon) = match st.phase.clone() {
            Phase::Drawing(round, beacon) => (round, beacon),
            _ => return Err(GroupError::WrongPhase),
        };
        let randomness = BeaconClient::new(&env, &beacon).verify(&round, &point);
        let p = params(&env);
        let vault = vault(&env);
        let mut winners = Vec::new(&env);
        // Vagas: quem falta contemplar dividido pelas assembleias que faltam (4 cotas em 2: 2
        // vagas), até MAX_SLOTS. Uma vaga perdida por falta de dinheiro volta nas seguintes.
        let mut waiting: u32 = 0;
        for m in members(&env).iter() {
            if !member(&env, &m).unwrap().contemplated {
                waiting += 1;
            }
        }
        let slots = waiting.div_ceil(p.assemblies - st.assembly + 1).min(MAX_SLOTS);
        // O lance sempre tem a sua vaga depois do sorteio, se houver dinheiro (com uma vaga só
        // por assembleia, senão nenhum lance venceria).
        let bid_room = slots.max(2).min(MAX_SLOTS);

        // 1. Sorteio.
        draw(&env, st.assembly, &randomness, 0, &mut winners, &p, &vault);

        // 2. Lance: o maior entre quem continua elegível; empate decidido pelo mesmo número.
        // O valor de cada lance vem do próprio grupo (o cofre guarda o mesmo), sem uma chamada
        // ao cofre por lance.
        let bids: Map<Address, i128> = get(&env, &DataKey::Bidders).unwrap();
        if winners.len() < bid_room {
            let mut best: i128 = 0;
            let mut tied = Vec::new(&env);
            for (b, amount) in bids.iter() {
                let info = member(&env, &b).unwrap();
                if info.contemplated || info.defaulted {
                    continue;
                }
                if amount > best {
                    best = amount;
                    tied = vec![&env, b];
                } else if amount == best && amount > 0 {
                    tied.push_back(b);
                }
            }
            if !tied.is_empty() {
                let w = tied.get(pick(&env, &randomness, b"lance", tied.len())).unwrap();
                if vault.available() + best >= p.credit_value {
                    vault.commit_bid(&w);
                    let mut info = member(&env, &w).unwrap();
                    info.prepaid += best;
                    info.contributed += best;
                    save_member(&env, &w, &info);
                    contemplate(&env, st.assembly, &w, p.credit_value, Symbol::new(&env, "lance"));
                    winners.push_back(w);
                } else {
                    NotEnoughFunds { assembly: st.assembly, by: Symbol::new(&env, "lance") }.publish(&env);
                }
            }
        }

        // 3. Vagas que sobraram (sem lance válido, como na última assembleia, em que ninguém
        // tem parcela a antecipar): novos sorteios, enquanto houver quem e dinheiro.
        let mut n: u32 = 1;
        while winners.len() < slots && draw(&env, st.assembly, &randomness, n, &mut winners, &p, &vault) {
            n += 1;
        }

        // Os lances que perderam continuam no cofre, em nome de quem os deu, até a retirada.
        set(&env, &DataKey::Bidders, &Map::<Address, i128>::new(&env));

        AssemblyHeld { assembly: st.assembly, randomness }.publish(&env);
        // Votos valem dentro de uma assembleia: os que ninguém usou não ficam guardados para
        // sempre.
        bump_epoch(&env);
        if cfg!(feature = "v2") {
            AssemblySummary { assembly: st.assembly, contemplated: winners.len() }.publish(&env);
        }
        if st.assembly < p.assemblies {
            st.assembly += 1;
            st.deadline = env.ledger().timestamp() + p.period_secs;
            st.phase = Phase::Collecting;
        } else {
            // Carência de um período para as parcelas atrasadas, antes do acerto.
            st.deadline = env.ledger().timestamp() + p.period_secs;
            st.phase = Phase::Finished;
        }
        set(&env, &DataKey::State, &st);
        Ok(winners)
    }

    /// Marca como inadimplente quem não pagou uma assembleia já encerrada para pagamento.
    /// Qualquer um chama. A carta do inadimplente é congelada, mesmo usada em parte; o saldo
    /// dela continua reservado, para ele, até ele pagar o que deve ou até o fim do grupo.
    pub fn mark_default(env: Env, member: Address) -> Result<(), GroupError> {
        let st = state(&env);
        if st.phase == Phase::NotStarted {
            return Err(GroupError::NotStarted);
        }
        let mut info = self::member(&env, &member).ok_or(GroupError::NotMember)?;
        if info.defaulted || info.paid >= due(&env, &st) {
            return Err(GroupError::NotInDefault);
        }
        info.defaulted = true;
        save_member(&env, &member, &info);
        if info.contemplated {
            credit(&env).freeze(&member);
        }
        Defaulted { member, letter_frozen: info.contemplated }.publish(&env);
        Ok(())
    }

    /// Depois da carência, cancela a carta de um contemplado que não pagou todas as parcelas
    /// (marcando-o inadimplente, se ninguém tinha marcado). O saldo inteiro sai da reserva e
    /// entra na sobra (antes ou depois do acerto: a parte de cada um acompanha), e ele passa a
    /// ter, na faixa 2 do acerto, o que pôs no fundo comum menos o que já gastou. Qualquer um
    /// chama. Devolve o valor que entrou na sobra.
    pub fn cancel_letter(env: Env, member: Address) -> Result<i128, GroupError> {
        let st = state(&env);
        if !grace_over(&env, &st) {
            return Err(GroupError::TooEarly);
        }
        let mut info = self::member(&env, &member).ok_or(GroupError::NotMember)?;
        if !info.contemplated {
            return Err(GroupError::NothingToCancel);
        }
        if !info.defaulted {
            // Contemplado que não pagou tudo e nunca foi marcado: marca e congela agora.
            if paid_all(&params(&env), &info) {
                return Err(GroupError::NothingToCancel);
            }
            info.defaulted = true;
            save_member(&env, &member, &info);
            credit(&env).freeze(&member);
            Defaulted { member: member.clone(), letter_frozen: true }.publish(&env);
        }
        let (spent, remaining) = match credit(&env).letter(&member) {
            Some(l) if l.frozen && l.value > l.spent => (l.spent, l.value - l.spent),
            _ => return Err(GroupError::NothingToCancel),
        };
        // O saldo inteiro vai para a sobra. Ele passa a ter, na faixa 2 do acerto, o que pôs no
        // fundo comum menos o que já gastou da carta: depois de quem pagou tudo e ficou sem
        // carta, junto com quem nunca foi contemplado e deixou de pagar.
        let released = credit(&env).cancel(&member);
        let owed = (info.contributed - spent).max(0).min(remaining);
        if owed > 0 {
            set_persistent(&env, &DataKey::Owed(member.clone()), &owed);
            set(&env, &DataKey::OwedTotal, &(owed_total(&env) + owed));
        }
        LetterCancelled { member, released, owed }.publish(&env);
        Ok(released)
    }

    /// Acerto final do grupo encerrado (Lei 11.795/2008, arts. 30 a 32), depois da carência.
    /// Fixa como a sobra (o fundo de reserva e o fundo comum livre) é dividida, em três
    /// faixas (ver `Settlement`): quem pagou tudo e nunca foi contemplado recebe primeiro o
    /// valor da carta em dinheiro; quem nunca foi contemplado e não pagou tudo recebe de volta
    /// o que pôs no fundo comum; o resto, em partes iguais entre quem pagou tudo (ou, se
    /// ninguém pagou tudo, na proporção das parcelas pagas). Qualquer um chama, uma vez; cada
    /// membro resgata a sua parte com `claim_share`, e dinheiro que entrar na sobra depois
    /// (uma carta cancelada) também é dividido.
    pub fn settle(env: Env) -> Result<Settlement, GroupError> {
        let mut st = state(&env);
        if st.phase != Phase::Finished {
            return Err(GroupError::WrongPhase);
        }
        if !grace_over(&env, &st) {
            return Err(GroupError::TooEarly);
        }
        let p = params(&env);
        let mut s = Settlement {
            pending: 0,
            refund: p.credit_value.min(p.installment * p.assemblies as i128),
            restitution: 0,
            paid_up: 0,
            installments: 0,
            contemplated_share: false,
        };
        let mut all_installments: u32 = 0;
        for m in members(&env).iter() {
            let info = member(&env, &m).unwrap_or_default();
            if paid_all(&p, &info) {
                s.paid_up += 1;
            }
            if pending(&p, &info) {
                s.pending += 1;
            }
            if !info.contemplated && !paid_all(&p, &info) {
                s.restitution += info.contributed;
            }
            if !info.contemplated {
                s.installments += info.paid;
            }
            all_installments += info.paid;
        }
        if all_installments == 0 {
            return Err(GroupError::NothingToSettle);
        }
        if s.paid_up == 0 && s.installments == 0 {
            // Ninguém pagou tudo e os nunca contemplados não pagaram nada: a faixa 3 vai, na
            // proporção das parcelas, para todos.
            s.installments = all_installments;
            s.contemplated_share = true;
        }
        set(&env, &DataKey::Settlement, &s);
        st.phase = Phase::Settled;
        set(&env, &DataKey::State, &st);
        // Votos dados antes do acerto não valem depois dele.
        bump_epoch(&env);
        let pool = vault(&env).settleable();
        GroupSettled { pending: s.pending, paid_up: s.paid_up, pool }.publish(&env);
        Ok(s)
    }

    /// Depois da carência, quem tem carta e pagou todas as parcelas pode receber em dinheiro o
    /// saldo que não usou (art. 31, I): sai da reserva da carta dele, sem mexer na sobra. Só o
    /// titular pede. Devolve o valor pago.
    pub fn cash_out_letter(env: Env, member: Address) -> Result<i128, GroupError> {
        member.require_auth();
        if !grace_over(&env, &state(&env)) {
            return Err(GroupError::TooEarly);
        }
        let info = self::member(&env, &member).ok_or(GroupError::NotMember)?;
        if !paid_all(&params(&env), &info) {
            return Err(GroupError::NotPaid);
        }
        match credit(&env).letter(&member) {
            Some(l) if !l.frozen && l.value > l.spent => {}
            _ => return Err(GroupError::NothingToCancel),
        }
        let amount = credit(&env).cash_out(&member);
        LetterCashedOut { member, amount }.publish(&env);
        Ok(amount)
    }

    /// Paga a um membro com direito a parte dele da sobra que ainda não resgatou. Qualquer um
    /// chama (o dinheiro vai sempre para o membro). Pode ser chamado de novo se entrar mais
    /// dinheiro na sobra. Devolve o valor pago.
    pub fn claim_share(env: Env, member: Address) -> Result<i128, GroupError> {
        if state(&env).phase != Phase::Settled {
            return Err(GroupError::WrongPhase);
        }
        if self::member(&env, &member).is_none() {
            return Err(GroupError::NotMember);
        }
        let s: Settlement = get(&env, &DataKey::Settlement).unwrap();
        let info = self::member(&env, &member).unwrap();
        if !has_share(&env, &params(&env), &s, &member, &info) {
            return Err(GroupError::NotPaid);
        }
        let amount = claimable(&env, &member);
        if amount <= 0 {
            return Err(GroupError::AlreadyClaimed);
        }
        set_persistent(&env, &DataKey::Claimed(member.clone()), &(claimed(&env, &member) + amount));
        let total: i128 = get(&env, &DataKey::TotalClaimed).unwrap_or(0);
        set(&env, &DataKey::TotalClaimed, &(total + amount));
        vault(&env).settle_to(&member, &amount);
        ShareClaimed { member, amount }.publish(&env);
        Ok(amount)
    }

    /// Quanto o membro pode resgatar agora (0 antes do acerto ou sem direito).
    pub fn claimable(env: Env, member: Address) -> i128 {
        claimable(&env, &member)
    }

    /// Quanto o membro já resgatou da sobra.
    pub fn claimed(env: Env, member: Address) -> i128 {
        claimed(&env, &member)
    }

    /// Como a sobra é dividida (depois do acerto).
    pub fn settlement(env: Env) -> Option<Settlement> {
        get(&env, &DataKey::Settlement)
    }

    /// Voto de um membro ativo a favor de um código (hash do WASM) para uma finalidade:
    /// PURPOSE_UPGRADE (1), atualizar o grupo; PURPOSE_BEACON (2), trocar o sorteador.
    pub fn approve_code(env: Env, member: Address, purpose: u32, hash: BytesN<32>) -> Result<(), GroupError> {
        member.require_auth();
        check_purpose(purpose)?;
        let info = self::member(&env, &member).ok_or(GroupError::NotMember)?;
        if info.defaulted && !draw_timed_out(&env, &state(&env)) {
            return Err(GroupError::Defaulted);
        }
        let mut v = votes(&env, purpose, &hash);
        if v.contains(&member) {
            return Err(GroupError::AlreadyVoted);
        }
        v.push_back(member.clone());
        save_votes(&env, purpose, &hash, &v);
        CodeVote { purpose, hash, member, approve: true }.publish(&env);
        Ok(())
    }

    /// Retira o voto do membro.
    pub fn revoke_code(env: Env, member: Address, purpose: u32, hash: BytesN<32>) -> Result<(), GroupError> {
        member.require_auth();
        check_purpose(purpose)?;
        let mut v = votes(&env, purpose, &hash);
        let i = v.first_index_of(&member).ok_or(GroupError::NotVoted)?;
        v.remove(i);
        save_votes(&env, purpose, &hash, &v);
        CodeVote { purpose, hash, member, approve: false }.publish(&env);
        Ok(())
    }

    /// A maioria das cotas aprovou este código para esta finalidade, na época atual?
    pub fn is_approved(env: Env, purpose: u32, hash: BytesN<32>) -> bool {
        approved(&env, purpose, &hash)
    }

    /// Quantos votos estão guardados para este código e esta finalidade, na época atual (os de
    /// quem ficou inadimplente depois de votar continuam guardados, mas não contam na aprovação).
    pub fn votes(env: Env, purpose: u32, hash: BytesN<32>) -> u32 {
        votes(&env, purpose, &hash).len()
    }

    /// Quantas mudanças de código já aconteceram (votos de antes delas não contam).
    pub fn epoch(env: Env) -> u32 {
        epoch(&env)
    }

    /// Troca o código do grupo, no mesmo endereço e com o mesmo estado. O admin pede, e só
    /// para um código aprovado pela maioria das cotas para essa finalidade; os votos são
    /// consumidos. Antes do primeiro membro, o admin troca sozinho. Enquanto uma assembleia
    /// espera a rodada do sorteio, não; se a rodada não for entregue em DRAW_TIMEOUT_SECS
    /// (o sorteio falha sempre, por exemplo), qualquer um executa a atualização aprovada, e ela
    /// fixa junto uma rodada nova, futura. Voltar a versão é outra troca, com votos novos. É o
    /// que o `ctg upgrade group` chama.
    pub fn upgrade(env: Env, new_wasm_hash: BytesN<32>) -> Result<(), GroupError> {
        let mut st = state(&env);
        let stuck = authorize_change(&env, &st)?;
        if !opened(&env) {
            bump_epoch(&env);
        } else {
            if !approved(&env, PURPOSE_UPGRADE, &new_wasm_hash) {
                return Err(GroupError::NotApproved);
            }
            consume(&env, PURPOSE_UPGRADE, &new_wasm_hash);
        }
        if stuck {
            // Sorteio preso além do limite: o código novo sorteia com uma rodada nova, futura,
            // e nunca com o número da rodada antiga, que já pode ser público.
            let now = env.ledger().timestamp();
            let beacon: Address = get(&env, &DataKey::Beacon).ok_or(GroupError::NoBeacon)?;
            let round = BeaconClient::new(&env, &beacon).round_at(&now) + DRAW_DELAY_ROUNDS;
            st.phase = Phase::Drawing(round, beacon.clone());
            st.closed_at = now;
            set(&env, &DataKey::State, &st);
            DrawRetried { assembly: st.assembly, round, beacon }.publish(&env);
        }
        env.deployer().update_current_contract_wasm(new_wasm_hash.clone());
        Upgraded { hash: new_wasm_hash }.publish(&env);
        Ok(())
    }

    /// O grupo está usando exatamente este sorteador?
    pub fn is_beacon(env: Env, beacon: Address) -> bool {
        get::<Address>(&env, &DataKey::Beacon) == Some(beacon)
    }

    /// O grupo está ligado exatamente a esta moeda, este cofre e esta carta (as ligações do
    /// construtor), e o cofre tem a mesma moeda e o mesmo valor de carta do grupo?
    pub fn is_wired(env: Env, token: Address, vault: Address, credit: Address) -> bool {
        if get::<Address>(&env, &DataKey::Token) != Some(token.clone())
            || get::<Address>(&env, &DataKey::Vault) != Some(vault.clone())
            || get::<Address>(&env, &DataKey::Credit) != Some(credit)
        {
            return false;
        }
        let v = VaultClient::new(&env, &vault);
        v.credit_value() == params(&env).credit_value && v.token() == token
    }

    pub fn is_invited(env: Env, member: Address) -> bool {
        env.storage().persistent().has(&DataKey::Invited(member))
    }

    pub fn beacon(env: Env) -> Option<Address> {
        get(&env, &DataKey::Beacon)
    }

    pub fn state(env: Env) -> State {
        state(&env)
    }

    pub fn members(env: Env) -> Vec<Address> {
        members(&env)
    }

    pub fn member(env: Env, member: Address) -> Option<MemberInfo> {
        self::member(&env, &member)
    }

    /// Quem deu lance na assembleia em andamento.
    pub fn bidders(env: Env) -> Vec<Address> {
        get::<Map<Address, i128>>(&env, &DataKey::Bidders).unwrap().keys()
    }

    pub fn params(env: Env) -> Params {
        params(&env)
    }

    pub fn version() -> u32 {
        if cfg!(feature = "v2") {
            2
        } else {
            1
        }
    }
}

#[cfg(test)]
mod test;
