#![no_std]
//! O grupo de consórcio. Regras da Lei 11.795/2008 que o contrato segue:
//!
//! - cada parcela soma a parte do fundo comum, a taxa de administração e o fundo de reserva
//!   (art. 27), e o cofre guarda cada parte num balde;
//! - a cada assembleia, contemplação por sorteio e por lance (art. 22, §1º), só entre quem
//!   está em dia;
//! - só contempla se o fundo comum livre cobrir a carta (art. 23).
//!
//! O sorteio usa uma rodada do drand fixada no fechamento da assembleia, que ninguém
//! conhece antes de ser publicada, e o sorteador grava junto qual contrato confere a rodada.
//! O código do grupo só muda (upgrade) para um código que a maioria dos membros ativos
//! aprovou, e o sorteador só é trocado por um contrato cujo código também foi aprovado.

use soroban_sdk::{
    auth::{ContractContext, InvokerContractAuthEntry, SubContractInvocation},
    contract, contractclient, contracterror, contractevent, contractimpl, contracttype, vec, Address, Bytes, BytesN, Env,
    Executable, IntoVal, Symbol, Vec,
};

const DAY: u32 = 17_280;
const BUMP: u32 = 120 * DAY;
const THRESHOLD: u32 = BUMP - DAY;

/// Rodadas do drand entre o fechamento da assembleia e a rodada do sorteio (3 s cada): uns
/// 30 s, mais do que um ledger leva para fechar, para ninguém conhecer o número antes.
pub const DRAW_DELAY_ROUNDS: u64 = 10;

#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq, PartialOrd, Ord)]
#[repr(u32)]
pub enum GroupError {
    /// Código (hash do WASM) sem a aprovação da maioria dos membros ativos.
    NotApproved = 1,
    NotStarted = 2,
    AlreadyStarted = 3,
    GroupFull = 4,
    AlreadyMember = 5,
    NotMember = 6,
    /// O grupo só começa com todas as cotas preenchidas.
    NotFull = 7,
    /// A operação não vale nesta fase da assembleia.
    WrongPhase = 8,
    AlreadyPaid = 9,
    /// Falta pagar a parcela desta assembleia (ou de uma anterior).
    NotPaid = 10,
    AlreadyContemplated = 11,
    /// O lance passa do saldo devedor.
    BidTooHigh = 12,
    BidExists = 13,
    /// A assembleia ainda não chegou ao prazo.
    TooEarly = 14,
    Defaulted = 15,
    NotInDefault = 16,
    AlreadyVoted = 17,
    NotVoted = 18,
    NoBeacon = 19,
    InvalidAmount = 20,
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
    Finished,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct State {
    /// Assembleia em andamento, a partir de 1 (0 antes do início).
    pub assembly: u32,
    /// A partir de quando a assembleia pode ser fechada.
    pub deadline: u64,
    pub phase: Phase,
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
    Bidders,
    Member(Address),
    Votes(BytesN<32>),
}

#[contractclient(name = "VaultClient")]
pub trait VaultInterface {
    fn deposit(env: Env, member: Address, common: i128, reserve_fund: i128, fee: i128);
    fn escrow_bid(env: Env, member: Address, amount: i128);
    fn refund_bid(env: Env, member: Address) -> i128;
    fn commit_bid(env: Env, member: Address) -> i128;
    fn available(env: Env) -> i128;
    fn bid_of(env: Env, member: Address) -> i128;
}

#[contractclient(name = "CreditClient")]
pub trait CreditInterface {
    fn issue(env: Env, holder: Address, value: i128);
    fn freeze(env: Env, holder: Address);
}

#[contractclient(name = "BeaconClient")]
pub trait BeaconInterface {
    fn verify(env: Env, round: u64, point: BytesN<96>) -> BytesN<32>;
    fn round_at(env: Env, timestamp: u64) -> u64;
}

#[contractevent]
pub struct Joined {
    #[topic]
    pub member: Address,
}

#[contractevent]
pub struct Paid {
    #[topic]
    pub assembly: u32,
    #[topic]
    pub member: Address,
    pub common: i128,
}

#[contractevent]
pub struct BidPlaced {
    #[topic]
    pub assembly: u32,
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
    pub hash: BytesN<32>,
    #[topic]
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

#[contract]
pub struct Group;

fn get<V: soroban_sdk::TryFromVal<Env, soroban_sdk::Val>>(env: &Env, key: &DataKey) -> Option<V> {
    env.storage().instance().extend_ttl(THRESHOLD, BUMP);
    env.storage().instance().get(key)
}

fn set<V: soroban_sdk::IntoVal<Env, soroban_sdk::Val>>(env: &Env, key: &DataKey, value: &V) {
    env.storage().instance().set(key, value);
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
    let key = DataKey::Member(m.clone());
    env.storage().persistent().set(&key, info);
    env.storage().persistent().extend_ttl(&key, THRESHOLD, BUMP);
}

fn vault(env: &Env) -> VaultClient<'_> {
    VaultClient::new(env, &get::<Address>(env, &DataKey::Vault).unwrap())
}

fn votes(env: &Env, hash: &BytesN<32>) -> Vec<Address> {
    env.storage().persistent().get(&DataKey::Votes(hash.clone())).unwrap_or(Vec::new(env))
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

fn approved(env: &Env, hash: &BytesN<32>) -> bool {
    let active = active(env);
    let mut count: u32 = 0;
    for v in votes(env, hash).iter() {
        if active.contains(&v) {
            count += 1;
        }
    }
    count * 2 > active.len()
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

/// Emite a carta do contemplado. A carta reserva o valor no cofre, e o cofre exige a
/// assinatura do grupo nessa reserva: como quem chama o cofre é a carta, o grupo autoriza a
/// subchamada antes (`authorize_as_current_contract`).
fn contemplate(env: &Env, assembly: u32, winner: &Address, value: i128, by: Symbol) {
    let mut info = member(env, winner).unwrap();
    info.contemplated = true;
    save_member(env, winner, &info);
    let vault_id: Address = get(env, &DataKey::Vault).unwrap();
    env.authorize_as_current_contract(vec![
        env,
        InvokerContractAuthEntry::Contract(SubContractInvocation {
            context: ContractContext {
                contract: vault_id,
                fn_name: Symbol::new(env, "reserve"),
                args: (winner.clone(), value).into_val(env),
            },
            sub_invocations: vec![env],
        }),
    ]);
    CreditClient::new(env, &get::<Address>(env, &DataKey::Credit).unwrap()).issue(winner, &value);
    Contemplated { assembly, member: winner.clone(), by }.publish(env);
}

/// Um sorteio entre quem pagou esta assembleia, não foi contemplado e não está inadimplente.
/// `n` separa sorteios da mesma assembleia. Contempla só se o fundo comum livre cobrir a
/// carta (art. 23). Devolve se contemplou alguém.
fn draw(env: &Env, assembly: u32, randomness: &BytesN<32>, n: u8, winners: &mut Vec<Address>, p: &Params, vault: &VaultClient) -> bool {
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
    let tag = [b's', b'o', b'r', b't', b'e', b'i', b'o', n];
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
        set(&env, &DataKey::Admin, &admin);
        set(&env, &DataKey::Token, &token);
        set(&env, &DataKey::Vault, &vault);
        set(&env, &DataKey::Credit, &credit);
        set(&env, &DataKey::Params, &Params { credit_value, installment, fee_bps, reserve_bps, max_members, assemblies, period_secs });
        set(&env, &DataKey::State, &State { assembly: 0, deadline: 0, phase: Phase::NotStarted });
        set(&env, &DataKey::Members, &Vec::<Address>::new(&env));
        set(&env, &DataKey::Bidders, &Vec::<Address>::new(&env));
        env.storage().instance().extend_ttl(THRESHOLD, BUMP);
    }

    /// Escolhe o sorteador. Antes da primeira adesão, o admin escolhe livremente (não há quem
    /// vote); depois, só um contrato cujo código a maioria dos membros ativos aprovou. Mesmo
    /// endereço de novo: nada muda (o `ctg wire` repete os passos a cada execução). A troca
    /// não mexe numa assembleia já fechada, que guarda o sorteador do fechamento.
    pub fn set_beacon(env: Env, beacon: Address) -> Result<(), GroupError> {
        admin(&env).require_auth();
        if get::<Address>(&env, &DataKey::Beacon) == Some(beacon.clone()) {
            return Ok(());
        }
        if !members(&env).is_empty() {
            match beacon.executable() {
                Some(Executable::Wasm(hash)) if approved(&env, &hash) => {}
                _ => return Err(GroupError::NotApproved),
            }
        }
        set(&env, &DataKey::Beacon, &beacon);
        BeaconSet { beacon }.publish(&env);
        Ok(())
    }

    pub fn join(env: Env, member: Address) -> Result<(), GroupError> {
        member.require_auth();
        if state(&env).phase != Phase::NotStarted {
            return Err(GroupError::AlreadyStarted);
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
        set(&env, &DataKey::State, &State { assembly: 1, deadline, phase: Phase::Collecting });
        Ok(())
    }

    /// Paga a parcela da assembleia em andamento. A assinatura do membro cobre a chamada ao
    /// cofre e a transferência do tBRL da conta dele.
    pub fn pay(env: Env, member: Address) -> Result<(), GroupError> {
        member.require_auth();
        let st = state(&env);
        if st.phase != Phase::Collecting {
            return Err(GroupError::WrongPhase);
        }
        let mut info = self::member(&env, &member).ok_or(GroupError::NotMember)?;
        if info.defaulted {
            return Err(GroupError::Defaulted);
        }
        if info.paid >= st.assembly {
            return Err(GroupError::AlreadyPaid);
        }
        if info.paid + 1 < st.assembly {
            return Err(GroupError::NotPaid);
        }
        let p = params(&env);
        let from_prepaid = info.prepaid.min(p.installment);
        let common = p.installment - from_prepaid;
        let fee = p.installment * p.fee_bps as i128 / 10_000;
        let reserve_fund = p.installment * p.reserve_bps as i128 / 10_000;
        info.prepaid -= from_prepaid;
        info.paid = st.assembly;
        save_member(&env, &member, &info);
        vault(&env).deposit(&member, &common, &reserve_fund, &fee);
        Paid { assembly: st.assembly, member, common }.publish(&env);
        Ok(())
    }

    /// Lance livre: antecipa parcelas futuras para tentar a contemplação nesta assembleia.
    /// Só quem está em dia e ainda não foi contemplado, até o saldo devedor, um por assembleia.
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
        let mut bidders: Vec<Address> = get(&env, &DataKey::Bidders).unwrap();
        if bidders.contains(&member) {
            return Err(GroupError::BidExists);
        }
        bidders.push_back(member.clone());
        set(&env, &DataKey::Bidders, &bidders);
        vault(&env).escrow_bid(&member, &amount);
        BidPlaced { assembly: st.assembly, member, amount }.publish(&env);
        Ok(())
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
        set(&env, &DataKey::State, &st);
        AssemblyClosed { assembly: st.assembly, round, beacon }.publish(&env);
        Ok(round)
    }

    /// Realiza a assembleia com a assinatura da rodada fixada no fechamento. Qualquer um
    /// chama: o sorteador gravado confere a assinatura, e uma falsa derruba a chamada. A
    /// primeira vaga vai por sorteio, a segunda pelo maior lance e as que sobrarem por novos
    /// sorteios, cada uma só se o fundo comum livre cobrir a carta. Lances perdedores voltam
    /// a quem os deu. Devolve os contemplados.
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
        let bidders: Vec<Address> = get(&env, &DataKey::Bidders).unwrap();
        if winners.len() < slots {
            let mut best: i128 = 0;
            let mut tied = Vec::new(&env);
            for b in bidders.iter() {
                let info = member(&env, &b).unwrap();
                if info.contemplated || info.defaulted {
                    continue;
                }
                let amount = vault.bid_of(&b);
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
        let mut n: u8 = 1;
        while winners.len() < slots && draw(&env, st.assembly, &randomness, n, &mut winners, &p, &vault) {
            n += 1;
        }

        // Os lances que sobraram voltam a quem os deu.
        for b in bidders.iter() {
            if vault.bid_of(&b) > 0 {
                vault.refund_bid(&b);
            }
        }
        set(&env, &DataKey::Bidders, &Vec::<Address>::new(&env));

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
    /// Qualquer um chama. A carta do inadimplente, se ainda não foi usada, é congelada.
    pub fn mark_default(env: Env, member: Address) -> Result<(), GroupError> {
        let st = state(&env);
        let mut info = self::member(&env, &member).ok_or(GroupError::NotMember)?;
        let due = match st.phase {
            Phase::NotStarted => return Err(GroupError::NotStarted),
            Phase::Collecting => st.assembly - 1,
            Phase::Drawing(..) => st.assembly,
            Phase::Finished => params(&env).assemblies,
        };
        if info.defaulted || info.paid >= due {
            return Err(GroupError::NotInDefault);
        }
        info.defaulted = true;
        save_member(&env, &member, &info);
        let mut frozen = false;
        if info.contemplated {
            let credit = CreditClient::new(&env, &get::<Address>(&env, &DataKey::Credit).unwrap());
            // Carta já usada não congela; a inadimplência fica registrada mesmo assim.
            frozen = credit.try_freeze(&member).is_ok();
        }
        Defaulted { member, letter_frozen: frozen }.publish(&env);
        Ok(())
    }

    /// Voto de um membro ativo a favor de um código (hash do WASM).
    pub fn approve_code(env: Env, member: Address, hash: BytesN<32>) -> Result<(), GroupError> {
        member.require_auth();
        let info = self::member(&env, &member).ok_or(GroupError::NotMember)?;
        if info.defaulted {
            return Err(GroupError::Defaulted);
        }
        let mut v = votes(&env, &hash);
        if v.contains(&member) {
            return Err(GroupError::AlreadyVoted);
        }
        v.push_back(member.clone());
        let key = DataKey::Votes(hash.clone());
        env.storage().persistent().set(&key, &v);
        env.storage().persistent().extend_ttl(&key, THRESHOLD, BUMP);
        CodeVote { hash, member, approve: true }.publish(&env);
        Ok(())
    }

    /// Retira o voto do membro.
    pub fn revoke_code(env: Env, member: Address, hash: BytesN<32>) -> Result<(), GroupError> {
        member.require_auth();
        let v = votes(&env, &hash);
        let i = v.first_index_of(&member).ok_or(GroupError::NotVoted)?;
        let mut v = v;
        v.remove(i);
        env.storage().persistent().set(&DataKey::Votes(hash.clone()), &v);
        CodeVote { hash, member, approve: false }.publish(&env);
        Ok(())
    }

    /// A maioria dos membros ativos aprovou este código?
    pub fn is_approved(env: Env, hash: BytesN<32>) -> bool {
        approved(&env, &hash)
    }

    pub fn votes(env: Env, hash: BytesN<32>) -> u32 {
        votes(&env, &hash).len()
    }

    /// Troca o código do grupo, no mesmo endereço e com o mesmo estado. Só o admin pede, e
    /// só para um código aprovado pelos membros (antes da primeira adesão, sem membros, o
    /// admin troca sozinho). Voltar a versão é outra troca, para o código antigo, que também
    /// precisa estar aprovado. É o que o `ctg upgrade group` chama.
    pub fn upgrade(env: Env, new_wasm_hash: BytesN<32>) -> Result<(), GroupError> {
        admin(&env).require_auth();
        if !members(&env).is_empty() && !approved(&env, &new_wasm_hash) {
            return Err(GroupError::NotApproved);
        }
        env.deployer().update_current_contract_wasm(new_wasm_hash.clone());
        Upgraded { hash: new_wasm_hash }.publish(&env);
        Ok(())
    }

    /// O grupo está usando exatamente este sorteador?
    pub fn is_beacon(env: Env, beacon: Address) -> bool {
        get::<Address>(&env, &DataKey::Beacon) == Some(beacon)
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

    pub fn bidders(env: Env) -> Vec<Address> {
        get(&env, &DataKey::Bidders).unwrap()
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
