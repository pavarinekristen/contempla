#![no_std]
//! O grupo de consórcio. Regras da Lei 11.795/2008 que o contrato segue:
//!
//! - cada parcela soma a parte do fundo comum, a taxa de administração e o fundo de reserva
//!   (art. 27), e o cofre guarda cada parte num balde;
//! - a cada assembleia, contemplação por sorteio e por lance (art. 22, §1º), só entre quem
//!   está em dia;
//! - só contempla se o fundo comum livre cobrir a carta (art. 23);
//! - no fim, a sobra é dividida entre quem pagou tudo (art. 32).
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
//! ou trocar o sorteador), só conta depois que o grupo começa (com todas as cotas), é
//! consumido quando usado, e nada muda enquanto uma assembleia espera a rodada do sorteio.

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

/// Se a rodada fixada não for entregue em 1 hora (o drand parou, o sorteador quebrou),
/// qualquer pessoa pode fixar outra (`retry_draw`), e o sorteador pode ser trocado.
pub const DRAW_TIMEOUT_SECS: u64 = 3_600;

/// Teto de cotas de um grupo. O sorteio e a contagem de votos leem a entrada de cada membro
/// numa transação só; o teste `largest_allowed_group_fits_the_network_limits` roda um grupo
/// deste tamanho inteiro, com o group em WASM, dentro dos limites de transação da rede.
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
    /// Código (hash do WASM) sem a aprovação da maioria dos membros ativos para essa finalidade.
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
    /// Ainda não chegou a hora (prazo da assembleia ou da nova tentativa de sorteio).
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
    /// Ninguém com todas as parcelas pagas para receber a sobra.
    NothingToSettle = 23,
    /// O cofre não tem o mesmo valor de carta ou a mesma moeda do grupo.
    Misconfigured = 24,
    /// Nenhum lance de assembleia passada para retirar.
    NoBidToWithdraw = 25,
    /// A parte da sobra deste membro já foi paga.
    AlreadyClaimed = 26,
    /// Parâmetros do grupo fora dos limites (valores positivos, taxas até 100%, até
    /// MAX_MEMBERS cotas e até MAX_SLOTS contemplações por assembleia).
    InvalidParams = 27,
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
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Phase {
    NotStarted,
    /// Recebendo parcelas e lances até o prazo da assembleia.
    Collecting,
    /// Fechada: espera a rodada do drand (número da rodada, sorteador gravado no fechamento).
    Drawing(u64, Address),
    /// Todas as assembleias realizadas; falta o acerto final.
    Finished,
    /// Sobra dividida entre quem pagou tudo.
    Settled,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct State {
    /// Assembleia em andamento, a partir de 1 (0 antes do início).
    pub assembly: u32,
    /// A partir de quando a assembleia pode ser fechada.
    pub deadline: u64,
    pub phase: Phase,
    /// Quando a assembleia em sorteio foi fechada (ou a rodada refixada).
    pub closed_at: u64,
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
    /// A parte da sobra de cada membro que pagou tudo, fixada no acerto.
    Share,
    Claimed(Address),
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
    pub share: i128,
    pub members: u32,
}

#[contractevent]
pub struct ShareClaimed {
    #[topic]
    pub member: Address,
    pub share: i128,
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

fn votes(env: &Env, purpose: u32, hash: &BytesN<32>) -> Vec<Address> {
    env.storage().persistent().get(&DataKey::Votes(purpose, hash.clone())).unwrap_or(Vec::new(env))
}

fn check_purpose(purpose: u32) -> Result<(), GroupError> {
    if purpose == PURPOSE_UPGRADE || purpose == PURPOSE_BEACON {
        Ok(())
    } else {
        Err(GroupError::UnknownPurpose)
    }
}

/// Pagou todas as parcelas do grupo e não está inadimplente: tem parte na sobra (art. 32).
fn paid_everything(env: &Env, p: &Params, m: &Address) -> bool {
    let info = member(env, m).unwrap_or_default();
    info.paid >= p.assemblies && !info.defaulted
}

/// Membros que votam: os que não estão inadimplentes.
fn active(env: &Env) -> Vec<Address> {
    let mut out = Vec::new(env);
    for m in members(env).iter() {
        if !member(env, &m).unwrap_or_default().defaulted {
            out.push_back(m);
        }
    }
    out
}

/// A maioria dos membros ativos aprovou este código para esta finalidade? Antes do início
/// (cotas ainda abertas) nenhuma aprovação conta: ninguém aprova sozinho num grupo vazio.
fn approved(env: &Env, purpose: u32, hash: &BytesN<32>) -> bool {
    if state(env).phase == Phase::NotStarted {
        return false;
    }
    let active = active(env);
    let mut count: u32 = 0;
    for v in votes(env, purpose, hash).iter() {
        if active.contains(&v) {
            count += 1;
        }
    }
    count * 2 > active.len()
}

/// Os votos valem para uma mudança só: usados, somem.
fn consume(env: &Env, purpose: u32, hash: &BytesN<32>) {
    env.storage().persistent().remove(&DataKey::Votes(purpose, hash.clone()));
}

/// A assembleia em sorteio esperou mais que DRAW_TIMEOUT_SECS pela rodada?
fn draw_timed_out(env: &Env, st: &State) -> bool {
    matches!(st.phase, Phase::Drawing(..)) && env.ledger().timestamp() >= st.closed_at + DRAW_TIMEOUT_SECS
}

/// Nada muda no grupo enquanto uma assembleia espera a rodada do sorteio, a não ser que a
/// espera tenha passado do limite.
fn no_pending_draw(env: &Env) -> Result<(), GroupError> {
    let st = state(env);
    if matches!(st.phase, Phase::Drawing(..)) && !draw_timed_out(env, &st) {
        return Err(GroupError::WrongPhase);
    }
    Ok(())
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
    /// `ctg wire`); depois, só um contrato cujo código a maioria dos membros ativos aprovou
    /// para esta finalidade, e os votos são consumidos. Mesmo endereço de novo: nada muda (o
    /// wire repete os passos). Bloqueado enquanto uma assembleia espera a rodada do sorteio,
    /// salvo se a espera passou do limite.
    pub fn set_beacon(env: Env, beacon: Address) -> Result<(), GroupError> {
        admin(&env).require_auth();
        if get::<Address>(&env, &DataKey::Beacon) == Some(beacon.clone()) {
            return Ok(());
        }
        no_pending_draw(&env)?;
        if !members(&env).is_empty() {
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
        let mut list = members(&env);
        if list.len() >= params(&env).max_members {
            return Err(GroupError::GroupFull);
        }
        if list.contains(&member) {
            return Err(GroupError::AlreadyMember);
        }
        list.push_back(member.clone());
        set(&env, &DataKey::Members, &list);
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
        Ok(())
    }

    /// Paga a próxima parcela devida: a da assembleia em andamento ou, para quem atrasou, a
    /// mais antiga em aberto. A assinatura do membro cobre a chamada ao cofre e a transferência
    /// do tBRL da conta dele. Quem estava inadimplente e quita o que devia sai da
    /// inadimplência, e a carta dele, se houver, é descongelada (se o fundo cobrir o saldo).
    pub fn pay(env: Env, member: Address) -> Result<(), GroupError> {
        member.require_auth();
        let st = state(&env);
        if st.phase != Phase::Collecting {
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
        // Em dia: nenhuma parcela de assembleia já encerrada em aberto.
        let regularized = info.defaulted && info.paid + 1 >= st.assembly;
        if regularized {
            info.defaulted = false;
        }
        save_member(&env, &member, &info);
        vault(&env).deposit(&member, &common, &reserve_fund, &fee);
        Paid { installment, member: member.clone(), common }.publish(&env);
        if regularized {
            let mut unfrozen = false;
            if let Some(letter) = credit(&env).letter(&member) {
                if letter.frozen {
                    let remaining = letter.value - letter.spent;
                    if remaining > 0 {
                        authorize_reserve(&env, &member, remaining);
                    }
                    unfrozen = credit(&env).try_unfreeze(&member).is_ok();
                }
            }
            Regularized { member, letter_unfrozen: unfrozen }.publish(&env);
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
        AssemblyClosed { assembly: st.assembly, round, beacon }.publish(&env);
        Ok(round)
    }

    /// Se a rodada fixada não foi entregue em DRAW_TIMEOUT_SECS, qualquer um fixa uma nova
    /// rodada futura, com o sorteador vigente (que, depois do limite, pode ter sido trocado).
    pub fn retry_draw(env: Env) -> Result<u64, GroupError> {
        let mut st = state(&env);
        if !matches!(st.phase, Phase::Drawing(..)) {
            return Err(GroupError::WrongPhase);
        }
        if !draw_timed_out(&env, &st) {
            return Err(GroupError::TooEarly);
        }
        let now = env.ledger().timestamp();
        let beacon: Address = get(&env, &DataKey::Beacon).ok_or(GroupError::NoBeacon)?;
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
        // Vagas por assembleia: as cotas divididas pelas assembleias (4 cotas em 2: 2 vagas),
        // para todos serem contemplados até o fim do grupo, se houver dinheiro.
        let slots = p.max_members.div_ceil(p.assemblies);

        // 1. Sorteio.
        draw(&env, st.assembly, &randomness, 0, &mut winners, &p, &vault);

        // 2. Lance: o maior entre quem continua elegível; empate decidido pelo mesmo número.
        // O valor de cada lance vem do próprio grupo (o cofre guarda o mesmo), sem uma chamada
        // ao cofre por lance.
        let bids: Map<Address, i128> = get(&env, &DataKey::Bidders).unwrap();
        if winners.len() < slots {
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
        if cfg!(feature = "v2") {
            AssemblySummary { assembly: st.assembly, contemplated: winners.len() }.publish(&env);
        }
        if st.assembly < p.assemblies {
            st.assembly += 1;
            st.deadline = env.ledger().timestamp() + p.period_secs;
            st.phase = Phase::Collecting;
        } else {
            st.phase = Phase::Finished;
        }
        set(&env, &DataKey::State, &st);
        Ok(winners)
    }

    /// Marca como inadimplente quem não pagou uma assembleia já encerrada para pagamento.
    /// Qualquer um chama. A carta do inadimplente é congelada, mesmo usada em parte, e o que
    /// restava reservado volta ao fundo comum livre.
    pub fn mark_default(env: Env, member: Address) -> Result<(), GroupError> {
        let st = state(&env);
        let mut info = self::member(&env, &member).ok_or(GroupError::NotMember)?;
        let due = match st.phase {
            Phase::NotStarted => return Err(GroupError::NotStarted),
            Phase::Collecting => st.assembly - 1,
            Phase::Drawing(..) => st.assembly,
            Phase::Finished | Phase::Settled => params(&env).assemblies,
        };
        if info.defaulted || info.paid >= due {
            return Err(GroupError::NotInDefault);
        }
        info.defaulted = true;
        save_member(&env, &member, &info);
        let frozen = info.contemplated && credit(&env).try_freeze(&member).is_ok();
        Defaulted { member, letter_frozen: frozen }.publish(&env);
        Ok(())
    }

    /// Acerto final do grupo encerrado (Lei 11.795/2008, art. 32): fixa a parte de cada um que
    /// pagou todas as parcelas e não está inadimplente, em partes iguais do fundo de reserva
    /// e do fundo comum que sobrou. Qualquer um chama, uma vez; cada membro resgata a sua com
    /// `claim_share`. Cartas ainda não usadas continuam reservadas e valendo. Inadimplências
    /// precisam ser marcadas antes: o que uma carta congelada liberar depois fica no cofre.
    /// Devolve a parte de cada um.
    pub fn settle(env: Env) -> Result<i128, GroupError> {
        let mut st = state(&env);
        if st.phase != Phase::Finished {
            return Err(GroupError::WrongPhase);
        }
        let p = params(&env);
        let mut paid_up: u32 = 0;
        for m in members(&env).iter() {
            if paid_everything(&env, &p, &m) {
                paid_up += 1;
            }
        }
        if paid_up == 0 {
            return Err(GroupError::NothingToSettle);
        }
        let share = vault(&env).settleable() / paid_up as i128;
        set(&env, &DataKey::Share, &share);
        st.phase = Phase::Settled;
        set(&env, &DataKey::State, &st);
        GroupSettled { share, members: paid_up }.publish(&env);
        Ok(share)
    }

    /// Paga a um membro que pagou tudo a parte dele da sobra, uma vez só. Qualquer um chama
    /// (o dinheiro vai sempre para o membro).
    pub fn claim_share(env: Env, member: Address) -> Result<i128, GroupError> {
        if state(&env).phase != Phase::Settled {
            return Err(GroupError::WrongPhase);
        }
        if self::member(&env, &member).is_none() {
            return Err(GroupError::NotMember);
        }
        if !paid_everything(&env, &params(&env), &member) {
            return Err(GroupError::NotPaid);
        }
        let key = DataKey::Claimed(member.clone());
        if env.storage().persistent().has(&key) {
            return Err(GroupError::AlreadyClaimed);
        }
        set_persistent(&env, &key, &true);
        let share: i128 = get(&env, &DataKey::Share).unwrap_or(0);
        if share > 0 {
            vault(&env).settle_to(&member, &share);
        }
        ShareClaimed { member, share }.publish(&env);
        Ok(share)
    }

    /// A parte da sobra de cada membro que pagou tudo (0 antes do acerto).
    pub fn share(env: Env) -> i128 {
        get(&env, &DataKey::Share).unwrap_or(0)
    }

    pub fn has_claimed(env: Env, member: Address) -> bool {
        env.storage().persistent().has(&DataKey::Claimed(member))
    }

    /// Voto de um membro ativo a favor de um código (hash do WASM) para uma finalidade:
    /// PURPOSE_UPGRADE (1), atualizar o grupo; PURPOSE_BEACON (2), trocar o sorteador.
    pub fn approve_code(env: Env, member: Address, purpose: u32, hash: BytesN<32>) -> Result<(), GroupError> {
        member.require_auth();
        check_purpose(purpose)?;
        let info = self::member(&env, &member).ok_or(GroupError::NotMember)?;
        if info.defaulted {
            return Err(GroupError::Defaulted);
        }
        let mut v = votes(&env, purpose, &hash);
        if v.contains(&member) {
            return Err(GroupError::AlreadyVoted);
        }
        v.push_back(member.clone());
        set_persistent(&env, &DataKey::Votes(purpose, hash.clone()), &v);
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
        set_persistent(&env, &DataKey::Votes(purpose, hash.clone()), &v);
        CodeVote { purpose, hash, member, approve: false }.publish(&env);
        Ok(())
    }

    /// A maioria dos membros ativos aprovou este código para esta finalidade?
    pub fn is_approved(env: Env, purpose: u32, hash: BytesN<32>) -> bool {
        approved(&env, purpose, &hash)
    }

    pub fn votes(env: Env, purpose: u32, hash: BytesN<32>) -> u32 {
        votes(&env, purpose, &hash).len()
    }

    /// Troca o código do grupo, no mesmo endereço e com o mesmo estado. Só o admin pede, e
    /// só para um código aprovado pelos membros para essa finalidade; os votos são consumidos.
    /// Antes do primeiro membro, o admin troca sozinho. Bloqueado enquanto uma assembleia
    /// espera a rodada do sorteio. Voltar a versão é outra troca, com votos novos. É o que o
    /// `ctg upgrade group` chama.
    pub fn upgrade(env: Env, new_wasm_hash: BytesN<32>) -> Result<(), GroupError> {
        admin(&env).require_auth();
        no_pending_draw(&env)?;
        if !members(&env).is_empty() {
            if !approved(&env, PURPOSE_UPGRADE, &new_wasm_hash) {
                return Err(GroupError::NotApproved);
            }
            consume(&env, PURPOSE_UPGRADE, &new_wasm_hash);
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
