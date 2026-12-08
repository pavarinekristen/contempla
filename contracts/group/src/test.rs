//! Testes do grupo com os outros cinco contratos de verdade (WASM) e duas rodadas reais do
//! drand quicknet. As autorizações entre contratos (o grupo assinando a reserva que a carta
//! pede ao cofre) rodam sem simulação de assinatura: só as assinaturas de pessoas (membros e
//! admin) são simuladas, e mesmo essas, nos testes de autorização, uma a uma.
extern crate std;

use crate::{
    Group, GroupClient, GroupError, MemberInfo, Phase, Settlement, DRAW_DELAY_ROUNDS, DRAW_TIMEOUT_SECS, MAX_MEMBERS, MAX_SLOTS,
    PURPOSE_BEACON, PURPOSE_UPGRADE,
};
use soroban_sdk::testutils::{
    Address as _, AuthorizedFunction, AuthorizedInvocation, Ledger as _, MockAuth, MockAuthInvoke,
};
use soroban_sdk::{bytesn, contract, contractimpl, symbol_short, Address, BytesN, Env, IntoVal, Symbol, Vec};

mod brl {
    soroban_sdk::contractimport!(file = "../../target/wasm32v1-none/release/brl.wasm");
}
mod registry {
    soroban_sdk::contractimport!(file = "../../target/wasm32v1-none/release/registry.wasm");
}
mod beacon {
    soroban_sdk::contractimport!(file = "../../target/versions/v1/beacon.wasm");
}
mod beacon_v2 {
    soroban_sdk::contractimport!(file = "../../target/versions/v2/beacon.wasm");
}
mod vault {
    soroban_sdk::contractimport!(file = "../../target/wasm32v1-none/release/vault.wasm");
}
mod credit {
    soroban_sdk::contractimport!(file = "../../target/wasm32v1-none/release/credit.wasm");
}
mod group_v1 {
    soroban_sdk::contractimport!(file = "../../target/versions/v1/group.wasm");
}
mod group_v2 {
    soroban_sdk::contractimport!(file = "../../target/versions/v2/group.wasm");
}

// Valores da demonstração (tBRL com 7 casas).
const CARTA: i128 = 10_000_000_000; // 1.000 tBRL
const PARCELA: i128 = 5_000_000_000; // 500 tBRL para o fundo comum
const FEE_BPS: u32 = 1_000; // 10% de taxa de administração
const RESERVE_BPS: u32 = 200; // 2% de fundo de reserva
const TOTAL: i128 = PARCELA + PARCELA / 10 + PARCELA / 50; // 560 tBRL por parcela
const RESERVA: i128 = PARCELA / 50; // 10 tBRL de fundo de reserva por parcela
const PERIOD: u64 = 180;

// Duas rodadas reais da quicknet (buscadas com `node scripts/drand-round.mjs <rodada>`). O
// fechamento de cada assembleia é feito no instante em que a rodada fixada (a de agora mais
// DRAW_DELAY_ROUNDS) é exatamente uma delas.
const GENESIS: u64 = 1_692_803_367;
const ROUND_A: u64 = 34_620_392;
const ROUND_B: u64 = 34_620_500;
const fn close_time(round: u64) -> u64 {
    GENESIS + 3 * (round - DRAW_DELAY_ROUNDS - 1)
}
const CLOSE_1: u64 = close_time(ROUND_A);
const CLOSE_2: u64 = close_time(ROUND_B);
const START: u64 = CLOSE_1 - PERIOD - 30;

fn point_a(env: &Env) -> BytesN<96> {
    bytesn!(env, 0x17006f527451307e90541f52842329c3fce59e2164cbfa1de7a6212006447d14d599bd4b107c6a7e0ed8570ee1295a1d0a889bc8f6685c20074acc2cd19db6a3008cba28dd661700596e0c60762b302f8b36e3a3ca45a04822346eab77e1a552)
}
fn point_b(env: &Env) -> BytesN<96> {
    bytesn!(env, 0x08911f412e4bec058ed6b09f2d9d3990c8f29d428e727e51b28188e72addf52315a609ad9be630b2afc4852442ca94f107aa23a56ee72d3dee01fd728d36fbe58171b1bbe4935f8e8a8e33d4ab3df0247419d561d841ef6a8dcc4da511383589)
}

struct Ctx {
    env: Env,
    admin: Address,
    m: [Address; 4], // ana, bruno, carla, davi
    loja: Address,
    brl: brl::Client<'static>,
    beacon: Address,
    vault: vault::Client<'static>,
    credit: credit::Client<'static>,
    registry: Address,
    group: GroupClient<'static>,
}

/// Grafo completo, ligado como o `ctg wire` liga, com os 4 membros convidados e no grupo:
/// 4 cotas e 2 assembleias (2 vagas por assembleia).
fn setup() -> Ctx {
    setup_with(|env, args| env.register(Group, args), 2)
}

type Args = (Address, Address, Address, Address, i128, i128, u32, u32, u32, u32, u64);

fn setup_with(register_group: impl FnOnce(&Env, Args) -> Address, assemblies: u32) -> Ctx {
    let env = Env::default();
    env.ledger().set_timestamp(START);
    env.cost_estimate().budget().reset_unlimited();
    let admin = Address::generate(&env);
    let m = [Address::generate(&env), Address::generate(&env), Address::generate(&env), Address::generate(&env)];
    let loja = Address::generate(&env);
    let brl_id = env.register(brl::WASM, (admin.clone(),));
    let registry_id = env.register(registry::WASM, (admin.clone(),));
    let beacon_id = env.register(beacon::WASM, ());
    let vault_id = env.register(vault::WASM, (admin.clone(), brl_id.clone(), CARTA));
    let credit_id = env.register(credit::WASM, (admin.clone(), vault_id.clone(), registry_id.clone()));
    let group_id = register_group(
        &env,
        (admin.clone(), brl_id.clone(), vault_id.clone(), credit_id.clone(), CARTA, PARCELA, FEE_BPS, RESERVE_BPS, 4, assemblies, PERIOD),
    );
    let t = Ctx {
        brl: brl::Client::new(&env, &brl_id),
        vault: vault::Client::new(&env, &vault_id),
        credit: credit::Client::new(&env, &credit_id),
        group: GroupClient::new(&env, &group_id),
        registry: registry_id.clone(),
        beacon: beacon_id,
        env,
        admin,
        m,
        loja,
    };
    t.env.mock_all_auths();
    t.vault.set_authorities(&group_id, &credit_id);
    t.credit.set_group(&group_id);
    t.group.set_beacon(&t.beacon);
    registry::Client::new(&t.env, &registry_id).accredit(&t.loja, &symbol_short!("veiculo"));
    for who in t.m.iter() {
        t.brl.mint(who, &(5 * TOTAL));
        t.group.invite(who);
        t.group.join(who);
    }
    t.env.set_auths(&[]);
    t
}

impl Ctx {
    fn as_people(&self) {
        self.env.mock_all_auths();
    }
    fn start(&self) {
        self.as_people();
        self.group.start();
        self.env.set_auths(&[]);
    }
    fn pay(&self, who: &[usize]) {
        self.as_people();
        for &i in who {
            self.group.pay(&self.m[i]);
        }
        self.env.set_auths(&[]);
    }
    fn bid(&self, i: usize, amount: i128) {
        self.as_people();
        self.group.bid(&self.m[i], &amount);
        self.env.set_auths(&[]);
    }
    /// Fecha e realiza a assembleia, sem nenhuma assinatura simulada.
    fn hold(&self, close_at: u64, point: &BytesN<96>) -> Vec<Address> {
        self.env.ledger().set_timestamp(close_at);
        self.group.close_assembly();
        self.env.ledger().set_timestamp(close_at + 40);
        self.group.assemble(point)
    }
    fn info(&self, i: usize) -> MemberInfo {
        self.group.member(&self.m[i]).unwrap()
    }
    fn contemplated(&self) -> std::vec::Vec<usize> {
        (0..4).filter(|&i| self.info(i).contemplated).collect()
    }
}

fn wasm_hash(env: &Env, wasm: &[u8]) -> BytesN<32> {
    env.deployer().upload_contract_wasm(wasm)
}

fn vote(t: &Ctx, who: &[usize], purpose: u32, hash: &BytesN<32>) {
    t.as_people();
    for &i in who {
        t.group.approve_code(&t.m[i], &purpose, hash);
    }
    t.env.set_auths(&[]);
}

// ------------------------------------------------------------------ adesão e início

#[test]
fn join_and_start_rules() {
    let t = setup();
    t.as_people();
    let extra = Address::generate(&t.env);
    assert_eq!(t.group.try_join(&extra), Err(Ok(GroupError::NotInvited)), "só entra quem o admin convidou");
    t.group.invite(&extra);
    assert_eq!(t.group.try_join(&extra), Err(Ok(GroupError::GroupFull)));
    assert_eq!(t.group.members().len(), 4);
    // Só o admin começa.
    t.env.mock_auths(&[MockAuth {
        address: &t.m[0],
        invoke: &MockAuthInvoke { contract: &t.group.address, fn_name: "start", args: ().into_val(&t.env), sub_invokes: &[] },
    }]);
    assert!(t.group.try_start().is_err());
    t.start();
    assert_eq!(t.group.state().phase, Phase::Collecting);
    assert_eq!(t.group.state().deadline, START + PERIOD);
    t.as_people();
    assert_eq!(t.group.try_join(&extra), Err(Ok(GroupError::AlreadyStarted)));
    assert_eq!(t.group.try_start(), Err(Ok(GroupError::AlreadyStarted)));
    assert_eq!(t.group.try_remove(&t.m[0]), Err(Ok(GroupError::AlreadyStarted)));
}

#[test]
fn only_the_admin_invites_and_removes_before_start() {
    let t = setup();
    let golpe = Address::generate(&t.env);
    t.env.mock_auths(&[MockAuth {
        address: &golpe,
        invoke: &MockAuthInvoke { contract: &t.group.address, fn_name: "invite", args: (&golpe,).into_val(&t.env), sub_invokes: &[] },
    }]);
    assert!(t.group.try_invite(&golpe).is_err());
    assert!(!t.group.is_invited(&golpe));
    // Nem tira ninguém: remover também é só do admin.
    t.env.mock_auths(&[MockAuth {
        address: &golpe,
        invoke: &MockAuthInvoke { contract: &t.group.address, fn_name: "remove", args: (&t.m[3],).into_val(&t.env), sub_invokes: &[] },
    }]);
    assert!(t.group.try_remove(&t.m[3]).is_err());
    assert_eq!(t.group.members().len(), 4);
    // O admin tira quem ocupou a cota antes do início; a cota volta a ficar livre.
    t.as_people();
    t.group.remove(&t.m[3]);
    assert_eq!(t.group.members().len(), 3);
    assert_eq!(t.group.member(&t.m[3]), None);
    assert_eq!(t.group.try_join(&t.m[3]), Err(Ok(GroupError::NotInvited)));
    assert_eq!(t.group.try_start(), Err(Ok(GroupError::NotFull)));
    // Convidado de novo, só ele mesmo entra: ninguém ocupa a cota no lugar dele.
    t.group.invite(&t.m[3]);
    t.env.mock_auths(&[MockAuth {
        address: &golpe,
        invoke: &MockAuthInvoke { contract: &t.group.address, fn_name: "join", args: (&t.m[3],).into_val(&t.env), sub_invokes: &[] },
    }]);
    assert!(t.group.try_join(&t.m[3]).is_err());
    assert_eq!(t.group.members().len(), 3);
    t.as_people();
    t.group.join(&t.m[3]);
    assert_eq!(t.group.members().len(), 4);
}

#[test]
fn constructor_edges_are_checked_and_a_mismatched_vault_is_refused() {
    let t = setup();
    assert!(t.group.is_wired(&t.brl.address, &t.vault.address, &t.credit.address));
    let other = Address::generate(&t.env);
    assert!(!t.group.is_wired(&other, &t.vault.address, &t.credit.address));
    assert!(!t.group.is_wired(&t.brl.address, &t.vault.address, &other));
    assert!(t.credit.is_linked(&t.vault.address, &t.registry));
    assert!(!t.credit.is_linked(&t.vault.address, &other));
    // Um cofre com outro valor de carta: toda contemplação seria recusada pelo cofre, então
    // o grupo não aceita nascer ligado a ele.
    let odd_vault = t.env.register(vault::WASM, (t.admin.clone(), t.brl.address.clone(), CARTA + 1));
    let args: Args = (t.admin.clone(), t.brl.address.clone(), odd_vault, t.credit.address.clone(), CARTA, PARCELA, FEE_BPS, RESERVE_BPS, 4, 2, PERIOD);
    let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| t.env.register(Group, args)));
    assert!(r.is_err(), "o construtor deveria recusar o cofre com outro valor de carta");
    // Um cofre com outra moeda, idem.
    let other_token = t.env.register(brl::WASM, (t.admin.clone(),));
    let odd_vault = t.env.register(vault::WASM, (t.admin.clone(), other_token, CARTA));
    let args: Args = (t.admin.clone(), t.brl.address.clone(), odd_vault, t.credit.address.clone(), CARTA, PARCELA, FEE_BPS, RESERVE_BPS, 4, 2, PERIOD);
    let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| t.env.register(Group, args)));
    assert!(r.is_err(), "o construtor deveria recusar o cofre com outra moeda");
}

#[test]
fn constructor_refuses_parameters_outside_the_limits() {
    // (cotas, assembleias, taxa, fundo de reserva, valor da carta, parcela, prazo)
    type P = (u32, u32, u32, u32, i128, i128, u64);
    let ok: P = (MAX_MEMBERS, MAX_MEMBERS / MAX_SLOTS, 9_800, 200, CARTA, PARCELA, PERIOD);
    let bad: [(&str, P); 8] = [
        ("cotas acima do teto", (MAX_MEMBERS + 1, MAX_MEMBERS, FEE_BPS, RESERVE_BPS, CARTA, PARCELA, PERIOD)),
        ("contemplações por assembleia acima do teto", (4 * MAX_SLOTS + 1, 4, FEE_BPS, RESERVE_BPS, CARTA, PARCELA, PERIOD)),
        ("nenhuma cota", (0, 1, FEE_BPS, RESERVE_BPS, CARTA, PARCELA, PERIOD)),
        ("nenhuma assembleia", (4, 0, FEE_BPS, RESERVE_BPS, CARTA, PARCELA, PERIOD)),
        ("taxa mais fundo de reserva acima de 100%", (4, 2, 9_801, 200, CARTA, PARCELA, PERIOD)),
        ("carta sem valor", (4, 2, FEE_BPS, RESERVE_BPS, 0, PARCELA, PERIOD)),
        ("parcela sem valor", (4, 2, FEE_BPS, RESERVE_BPS, CARTA, 0, PERIOD)),
        ("prazo zero", (4, 2, FEE_BPS, RESERVE_BPS, CARTA, PARCELA, 0)),
    ];
    let register = |p: P| {
        let t = setup();
        let vault_id = t.env.register(vault::WASM, (t.admin.clone(), t.brl.address.clone(), p.4));
        let args: Args = (t.admin.clone(), t.brl.address.clone(), vault_id, t.credit.address.clone(), p.4, p.5, p.2, p.3, p.0, p.1, p.6);
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            t.env.register(Group, args);
        }))
        .is_ok()
    };
    assert!(register(ok), "o maior grupo permitido nasce");
    for (why, p) in bad {
        assert!(!register(p), "o construtor deveria recusar: {why}");
    }
}

// ------------------------------------------------------------------ parcelas

#[test]
fn payment_auth_tree_is_exact() {
    // Uma assinatura do membro, no group.pay, cobre a transferência do tBRL dele para o cofre,
    // dois contratos abaixo (group, vault, brl). O vault.deposit não pede a assinatura do
    // membro: quem ele confere é o grupo, que é o invocador direto.
    let t = setup();
    t.start();
    t.as_people();
    t.group.pay(&t.m[0]);
    assert_eq!(
        t.env.auths(),
        std::vec![(
            t.m[0].clone(),
            AuthorizedInvocation {
                function: AuthorizedFunction::Contract((t.group.address.clone(), Symbol::new(&t.env, "pay"), (&t.m[0],).into_val(&t.env))),
                sub_invocations: std::vec![AuthorizedInvocation {
                    function: AuthorizedFunction::Contract((
                        t.brl.address.clone(),
                        Symbol::new(&t.env, "transfer"),
                        (&t.m[0], &t.vault.address, TOTAL).into_val(&t.env)
                    )),
                    sub_invocations: std::vec![],
                }],
            }
        )]
    );
    let b = t.vault.buckets();
    assert_eq!((b.common, b.fee, b.reserve_fund), (PARCELA, PARCELA / 10, RESERVA));
}

#[test]
fn only_the_member_pays_and_once_per_assembly() {
    let t = setup();
    t.start();
    let golpe = Address::generate(&t.env);
    t.env.mock_auths(&[MockAuth {
        address: &golpe,
        invoke: &MockAuthInvoke { contract: &t.group.address, fn_name: "pay", args: (&t.m[0],).into_val(&t.env), sub_invokes: &[] },
    }]);
    assert!(t.group.try_pay(&t.m[0]).is_err(), "ninguém paga com o dinheiro da Ana");
    assert_eq!(t.info(0).paid, 0);
    t.pay(&[0]);
    t.as_people();
    assert_eq!(t.group.try_pay(&t.m[0]), Err(Ok(GroupError::AlreadyPaid)));
    assert_eq!(t.group.try_pay(&golpe), Err(Ok(GroupError::NotMember)));
}

// ------------------------------------------------------------------ assembleias

#[test]
fn close_assembly_only_after_the_deadline_and_fixes_a_future_round() {
    let t = setup();
    t.start();
    t.env.ledger().set_timestamp(START + PERIOD - 1);
    assert_eq!(t.group.try_close_assembly(), Err(Ok(GroupError::TooEarly)));
    t.env.ledger().set_timestamp(CLOSE_1);
    // Sem assinatura nenhuma: qualquer um fecha.
    assert_eq!(t.group.close_assembly(), ROUND_A);
    assert_eq!(t.group.state().phase, Phase::Drawing(ROUND_A, t.beacon.clone()));
    // A rodada fixada só sai DRAW_DELAY_ROUNDS * 3 segundos depois do fechamento.
    assert_eq!(GENESIS + 3 * (ROUND_A - 1), CLOSE_1 + 3 * DRAW_DELAY_ROUNDS);
    assert_eq!(t.group.try_close_assembly(), Err(Ok(GroupError::WrongPhase)));
}

#[test]
fn assembly_contemplates_one_by_draw_and_one_by_bid_without_any_mocked_signature() {
    let t = setup();
    t.start();
    t.pay(&[0, 1, 2, 3]);
    let before = [t.brl.balance(&t.m[1]), t.brl.balance(&t.m[2])];
    t.bid(1, 300 * 10_000_000);
    t.bid(2, 200 * 10_000_000);
    // close_assembly e assemble rodam sem nenhuma assinatura simulada: a reserva no cofre
    // passa porque o grupo a autoriza de verdade (authorize_as_current_contract).
    let winners = t.hold(CLOSE_1, &point_a(&t.env));
    assert_eq!(winners.len(), 2);
    let won = t.contemplated();
    assert_eq!(won.len(), 2);
    // O lance vencedor é o maior entre quem não saiu no sorteio; o outro lance (de quem perdeu
    // ou de quem saiu antes no sorteio) fica no cofre, em nome de quem o deu, até a retirada.
    let by_bid = if won.contains(&1) && t.info(1).prepaid > 0 { 1 } else { 2 };
    let other = if by_bid == 1 { 2 } else { 1 };
    assert!(won.contains(&by_bid));
    let left = t.vault.bid_of(&t.m[other]);
    assert_eq!(t.vault.buckets().bids, left);
    if left > 0 {
        t.as_people();
        assert_eq!(t.group.withdraw_bid(&t.m[other]), left);
    }
    assert_eq!(t.brl.balance(&t.m[other]), before[other - 1], "lance perdedor devolvido");
    for &i in &won {
        let letter = t.credit.letter(&t.m[i]).unwrap();
        assert_eq!((letter.value, letter.spent, letter.frozen), (CARTA, 0, false));
    }
    let b = t.vault.buckets();
    assert_eq!(b.reserved, 2 * CARTA);
    assert_eq!(b.bids, 0);
    assert_eq!(t.group.state().assembly, 2);
    assert_eq!(t.group.state().phase, Phase::Collecting);
}

#[test]
fn unpaid_member_is_never_drawn_and_can_be_marked_in_default() {
    // Com a mesma rodada, o sorteio cai sempre na mesma posição da lista; deixando cada um
    // dos quatro sem pagar, uma vez cada, o sorteio passaria por quem não pagou se o
    // contrato o aceitasse.
    for unpaid in 0..4 {
        let t = setup();
        t.start();
        let payers: std::vec::Vec<usize> = (0..4).filter(|&i| i != unpaid).collect();
        t.pay(&payers);
        t.hold(CLOSE_1, &point_a(&t.env));
        // 3 parcelas pagas: o fundo comum (1.500) cobre uma carta só (art. 23).
        assert_eq!(t.contemplated().len(), 1);
        assert!(!t.contemplated().contains(&unpaid), "quem não pagou foi sorteado ({unpaid})");
        assert_eq!(t.group.try_mark_default(&t.m[payers[0]]), Err(Ok(GroupError::NotInDefault)));
        t.group.mark_default(&t.m[unpaid]);
        assert!(t.info(unpaid).defaulted);
        t.as_people();
        assert_eq!(t.group.try_bid(&t.m[unpaid], &1), Err(Ok(GroupError::Defaulted)));
    }
}

#[test]
fn bid_rules() {
    let t = setup();
    t.start();
    t.as_people();
    assert_eq!(t.group.try_bid(&t.m[0], &1), Err(Ok(GroupError::NotPaid)), "lance só de quem está em dia");
    t.group.pay(&t.m[0]);
    // Saldo devedor depois da 1ª parcela: uma parcela do fundo comum.
    assert_eq!(t.group.try_bid(&t.m[0], &(PARCELA + 1)), Err(Ok(GroupError::BidTooHigh)));
    assert_eq!(t.group.try_bid(&t.m[0], &0), Err(Ok(GroupError::InvalidAmount)));
    t.group.bid(&t.m[0], &PARCELA);
    assert_eq!(t.group.try_bid(&t.m[0], &1), Err(Ok(GroupError::BidExists)));
    assert_eq!(t.vault.bid_of(&t.m[0]), PARCELA);
    assert_eq!(t.group.bidders(), soroban_sdk::vec![&t.env, t.m[0].clone()]);
    // O lance da assembleia em andamento fica até ela; sem lance, nada a retirar.
    assert_eq!(t.group.try_withdraw_bid(&t.m[0]), Err(Ok(GroupError::BidExists)));
    assert_eq!(t.group.try_withdraw_bid(&t.m[1]), Err(Ok(GroupError::NoBidToWithdraw)));
}

#[test]
fn losing_bid_is_withdrawn_only_by_its_owner_or_returned_on_the_next_bid() {
    // 4 assembleias de 1 vaga, os quatro dão o mesmo lance: um sai no sorteio, outro vence
    // pelo lance, e dois lances perdem e ficam no cofre (o de quem saiu no sorteio também).
    let t = setup_with(|env, args| env.register(Group, args), 4);
    t.start();
    t.pay(&[0, 1, 2, 3]);
    let lance = 100 * 10_000_000;
    let before: std::vec::Vec<i128> = (0..4).map(|i| t.brl.balance(&t.m[i])).collect();
    for i in 0..4 {
        t.bid(i, lance);
    }
    t.hold(CLOSE_1, &point_a(&t.env));
    let losers: std::vec::Vec<usize> = (0..4).filter(|&i| !t.info(i).contemplated).collect();
    assert_eq!(losers.len(), 2);
    assert!(t.group.bidders().is_empty());
    assert_eq!(t.vault.buckets().bids, 3 * lance);
    let (a, b) = (losers[0], losers[1]);
    assert_eq!(t.vault.bid_of(&t.m[a]), lance);
    // Só quem deu o lance o retira.
    let golpe = Address::generate(&t.env);
    t.env.mock_auths(&[MockAuth {
        address: &golpe,
        invoke: &MockAuthInvoke { contract: &t.group.address, fn_name: "withdraw_bid", args: (&t.m[a],).into_val(&t.env), sub_invokes: &[] },
    }]);
    assert!(t.group.try_withdraw_bid(&t.m[a]).is_err());
    t.as_people();
    assert_eq!(t.group.withdraw_bid(&t.m[a]), lance);
    assert_eq!(t.brl.balance(&t.m[a]), before[a]);
    assert_eq!(t.group.try_withdraw_bid(&t.m[a]), Err(Ok(GroupError::NoBidToWithdraw)));
    // O outro perdedor não retira: na assembleia 2, o lance antigo volta antes do novo.
    t.pay(&[0, 1, 2, 3]);
    t.bid(b, 2 * lance);
    assert_eq!(t.vault.bid_of(&t.m[b]), 2 * lance, "o lance antigo não se soma ao novo");
    assert_eq!(t.vault.buckets().bids, lance + 2 * lance, "o do sorteado e o novo");
}

#[test]
fn winning_bid_prepays_the_next_installment() {
    let t = setup();
    t.start();
    t.pay(&[0, 1, 2, 3]);
    // Os quatro dão lance de uma parcela inteira: quem vence pelo lance antecipa a 2ª.
    for i in 0..4 {
        t.bid(i, PARCELA);
    }
    t.hold(CLOSE_1, &point_a(&t.env));
    let by_bid: std::vec::Vec<usize> = (0..4).filter(|&i| t.info(i).prepaid == PARCELA).collect();
    assert_eq!(by_bid.len(), 1);
    let w = by_bid[0];
    let before = t.brl.balance(&t.m[w]);
    t.pay(&[w]);
    // Na 2ª parcela ele paga só a taxa e o fundo de reserva.
    assert_eq!(before - t.brl.balance(&t.m[w]), TOTAL - PARCELA);
    assert_eq!(t.info(w).prepaid, 0);
    // Os três lances perdedores continuam no cofre até cada um retirar o seu.
    assert_eq!(t.vault.buckets().bids, 3 * PARCELA);
    t.as_people();
    for i in (0..4).filter(|&i| i != w) {
        assert_eq!(t.group.withdraw_bid(&t.m[i]), PARCELA);
    }
    assert_eq!(t.vault.buckets().bids, 0);
}

#[test]
fn no_contemplation_without_funds() {
    // Lei 11.795/2008, art. 23: só contempla se houver recursos. Com 2 das 4 parcelas pagas,
    // o fundo comum cobre uma carta só: o sorteio contempla e o lance, não (fica para quem
    // deu retirar).
    let t = setup();
    t.start();
    t.pay(&[0, 1]);
    t.bid(0, 100 * 10_000_000);
    t.bid(1, 100 * 10_000_000);
    t.hold(CLOSE_1, &point_a(&t.env));
    assert_eq!(t.contemplated().len(), 1);
    assert_eq!(t.vault.available(), 0);
    let loser = if t.info(0).contemplated { 1 } else { 0 };
    assert_eq!(t.vault.buckets().bids, 2 * 100 * 10_000_000, "nenhum lance entrou no fundo comum");
    t.as_people();
    t.group.withdraw_bid(&t.m[loser]);
    assert_eq!(t.brl.balance(&t.m[loser]), 5 * TOTAL - TOTAL, "lance devolvido");
}

#[test]
fn wrong_or_repeated_round_is_refused() {
    let t = setup();
    t.start();
    t.pay(&[0, 1, 2, 3]);
    t.env.ledger().set_timestamp(CLOSE_1);
    t.group.close_assembly();
    // Assinatura válida, mas de outra rodada: o sorteador recusa e nada muda.
    assert!(t.group.try_assemble(&point_b(&t.env)).is_err());
    assert_eq!(t.group.state().phase, Phase::Drawing(ROUND_A, t.beacon.clone()));
    assert!(t.contemplated().is_empty());
    t.group.assemble(&point_a(&t.env));
    // Assembleia feita: repetir não sorteia de novo.
    assert_eq!(t.group.try_assemble(&point_a(&t.env)), Err(Ok(GroupError::WrongPhase)));
}

#[test]
fn a_new_round_needs_the_timeout_and_another_approved_beacon() {
    // Se a rodada não sai (o drand parou), o grupo não trava: depois de 1 hora, os membros
    // aprovam outro sorteador (com votos dados depois do fechamento), e com ele qualquer um
    // fixa uma rodada nova. Com o mesmo sorteador, não.
    let t = setup();
    t.start();
    t.pay(&[0, 1, 2, 3]);
    let new_beacon = t.env.register(beacon_v2::WASM, ());
    let h = wasm_hash(&t.env, beacon_v2::WASM);
    t.env.ledger().set_timestamp(CLOSE_1);
    t.group.close_assembly();
    vote(&t, &[0, 1, 2], PURPOSE_BEACON, &h);
    t.env.ledger().set_timestamp(CLOSE_1 + DRAW_TIMEOUT_SECS - 1);
    assert_eq!(t.group.try_retry_draw(), Err(Ok(GroupError::TooEarly)));
    t.as_people();
    assert_eq!(t.group.try_set_beacon(&new_beacon), Err(Ok(GroupError::WrongPhase)), "antes do limite, o sorteador não muda");
    // O mesmo sorteador de novo não muda nada, em qualquer fase: o `ctg wire` roda a qualquer
    // hora.
    t.group.set_beacon(&t.beacon);
    t.env.set_auths(&[]);
    let later = CLOSE_1 + DRAW_TIMEOUT_SECS;
    t.env.ledger().set_timestamp(later);
    assert_eq!(t.group.try_retry_draw(), Err(Ok(GroupError::SameBeacon)));
    t.group.set_beacon(&new_beacon);
    let round = t.group.retry_draw();
    assert_eq!(round, (later - GENESIS) / 3 + 1 + DRAW_DELAY_ROUNDS);
    assert_eq!(t.group.state().phase, Phase::Drawing(round, new_beacon.clone()));
    assert_eq!(t.group.state().closed_at, later);
}

#[test]
fn default_freezes_even_a_partly_used_letter_keeps_its_balance_and_cancels_it_at_the_end() {
    let t = setup();
    t.start();
    t.pay(&[0, 1, 2, 3]);
    t.hold(CLOSE_1, &point_a(&t.env));
    let won = t.contemplated();
    let (quits, keeps) = (won[0], won[1]);
    // O que vai parar de pagar gasta 100 da carta antes; o outro também usa um pouco e paga.
    t.as_people();
    t.credit.redeem(&t.m[quits], &t.loja, &(100 * 10_000_000));
    t.credit.redeem(&t.m[keeps], &t.loja, &(100 * 10_000_000));
    let payers: std::vec::Vec<usize> = (0..4).filter(|&i| i != quits).collect();
    t.pay(&payers);
    t.env.ledger().set_timestamp(CLOSE_2);
    t.group.close_assembly();
    let reserved_before = t.vault.buckets().reserved;
    t.group.mark_default(&t.m[quits]);
    assert!(t.credit.letter(&t.m[quits]).unwrap().frozen);
    // Os 900 que restavam continuam reservados para ele, até ele pagar ou o grupo acabar.
    assert_eq!(t.vault.buckets().reserved, reserved_before);
    t.as_people();
    assert!(t.credit.try_redeem(&t.m[quits], &t.loja, &1).is_err());
    assert_eq!(t.group.try_mark_default(&t.m[keeps]), Err(Ok(GroupError::NotInDefault)));
    t.env.set_auths(&[]);
    t.env.ledger().set_timestamp(CLOSE_2 + 40);
    t.group.assemble(&point_b(&t.env));
    // Na carência ele ainda pode pagar: a carta não é cancelada.
    assert_eq!(t.group.try_cancel_letter(&t.m[quits]), Err(Ok(GroupError::TooEarly)));
    // Acabada a carência, qualquer um cancela a carta dele, e os 900 voltam ao fundo livre.
    t.env.ledger().set_timestamp(t.group.state().deadline);
    let free_before = t.vault.available();
    let balance_before = t.brl.balance(&t.m[quits]);
    // Os 900 vão inteiros para o fundo livre; ele passa a ter, na faixa 2 do acerto, o que pôs
    // no fundo comum (500) menos o que gastou (100).
    assert_eq!(t.group.cancel_letter(&t.m[quits]), CARTA - 100 * 10_000_000);
    assert_eq!(t.brl.balance(&t.m[quits]), balance_before);
    assert_eq!(t.vault.available(), free_before + CARTA - 100 * 10_000_000);
    assert_eq!(t.group.try_cancel_letter(&t.m[quits]), Err(Ok(GroupError::NothingToCancel)));
    assert_eq!(t.group.try_cancel_letter(&t.m[keeps]), Err(Ok(GroupError::NothingToCancel)), "só a de quem continuou inadimplente");
}

#[test]
fn late_payment_regularizes_and_unfreezes_the_letter() {
    // 4 assembleias de 1 vaga: o contemplado da 1ª deixa de pagar a 2ª, é marcado como
    // inadimplente (carta congelada, com o saldo ainda reservado), paga a parcela atrasada na
    // 3ª e sai da inadimplência, com a carta descongelada.
    let t = setup_with(|env, args| env.register(Group, args), 4);
    t.start();
    t.pay(&[0, 1, 2, 3]);
    t.hold(CLOSE_1, &point_a(&t.env));
    let w = t.contemplated()[0];
    let others: std::vec::Vec<usize> = (0..4).filter(|&i| i != w).collect();
    t.pay(&others);
    t.env.ledger().set_timestamp(CLOSE_2);
    t.group.close_assembly();
    t.group.mark_default(&t.m[w]);
    assert!(t.credit.letter(&t.m[w]).unwrap().frozen);
    t.env.ledger().set_timestamp(CLOSE_2 + 40);
    t.group.assemble(&point_b(&t.env));
    assert_eq!(t.group.state().assembly, 3);
    // Na 3ª assembleia, ele paga a parcela atrasada (a 2ª): em dia de novo.
    let reserved_before = t.vault.buckets().reserved;
    t.pay(&[w]);
    let info = t.info(w);
    assert_eq!((info.paid, info.defaulted), (2, false));
    let letter = t.credit.letter(&t.m[w]).unwrap();
    assert!(!letter.frozen);
    assert_eq!(t.vault.buckets().reserved, reserved_before, "o saldo nunca saiu da reserva");
    t.as_people();
    t.credit.redeem(&t.m[w], &t.loja, &CARTA);
    // E paga a da 3ª, como todos.
    t.pay(&[w]);
    assert_eq!(t.info(w).paid, 3);
}

#[test]
fn full_group_ends_with_every_member_contemplated_and_the_money_conserved() {
    let t = setup();
    t.start();
    t.pay(&[0, 1, 2, 3]);
    t.bid(0, PARCELA);
    t.hold(CLOSE_1, &point_a(&t.env));
    t.pay(&[0, 1, 2, 3]);
    let winners = t.hold(CLOSE_2, &point_b(&t.env));
    assert_eq!(winners.len(), 2);
    assert_eq!(t.contemplated().len(), 4);
    assert_eq!(t.group.state().phase, Phase::Finished);
    // Todos compram na loja credenciada; o fundo comum vai inteiro para a loja. Se a Ana saiu
    // no sorteio antes do lance dela contar, o lance fica no cofre até ela retirar.
    t.as_people();
    if t.vault.bid_of(&t.m[0]) > 0 {
        t.group.withdraw_bid(&t.m[0]);
    }
    for i in 0..4 {
        t.credit.redeem(&t.m[i], &t.loja, &CARTA);
    }
    assert_eq!(t.brl.balance(&t.loja), 4 * CARTA);
    let b = t.vault.buckets();
    assert_eq!((b.common, b.reserved, b.bids), (0, 0, 0));
    assert_eq!(b.fee + b.reserve_fund, t.brl.balance(&t.vault.address));
}


#[test]
fn regularizing_in_the_grace_period_unfreezes_even_with_no_free_fund() {
    // O caso da segunda revisão: quem venceu pelo lance (e antecipou a parte do fundo comum da
    // 2ª parcela) deixa de pagar, a carta é congelada, o fundo livre é todo usado na última
    // assembleia, e ele paga na carência. A parcela dele não põe nada no fundo comum, que
    // fica em zero; mesmo assim a carta volta, porque o saldo dela nunca saiu da reserva.
    let t = setup();
    t.start();
    t.pay(&[0, 1, 2, 3]);
    for i in 0..4 {
        t.bid(i, PARCELA);
    }
    t.hold(CLOSE_1, &point_a(&t.env));
    let b = (0..4).find(|&i| t.info(i).prepaid == PARCELA).unwrap();
    let others: std::vec::Vec<usize> = (0..4).filter(|&i| i != b).collect();
    t.pay(&others);
    t.env.ledger().set_timestamp(CLOSE_2);
    t.group.close_assembly();
    t.group.mark_default(&t.m[b]);
    t.env.ledger().set_timestamp(CLOSE_2 + 40);
    t.group.assemble(&point_b(&t.env));
    assert_eq!(t.group.state().phase, Phase::Finished);
    assert_eq!(t.vault.available(), 0);
    t.pay(&[b]);
    assert_eq!(t.vault.available(), 0);
    let info = t.info(b);
    assert_eq!((info.paid, info.defaulted), (2, false));
    assert!(!t.credit.letter(&t.m[b]).unwrap().frozen);
    t.as_people();
    t.credit.redeem(&t.m[b], &t.loja, &CARTA);
}

#[test]
fn last_installment_can_be_paid_in_the_grace_period_and_settle_waits_for_it() {
    let t = setup();
    t.start();
    t.pay(&[0, 1, 2, 3]);
    t.hold(CLOSE_1, &point_a(&t.env));
    t.pay(&[0, 1]);
    t.hold(CLOSE_2, &point_b(&t.env));
    let st = t.group.state();
    assert_eq!(st.phase, Phase::Finished);
    assert_eq!(st.deadline, CLOSE_2 + 40 + PERIOD, "um período de carência");
    assert_eq!(t.group.try_settle(), Err(Ok(GroupError::TooEarly)));
    // Carla paga a última parcela na carência; Davi, não.
    t.pay(&[2]);
    assert_eq!(t.info(2).paid, 2);
    t.as_people();
    assert_eq!(t.group.try_pay(&t.m[2]), Err(Ok(GroupError::AlreadyPaid)));
    t.env.set_auths(&[]);
    t.env.ledger().set_timestamp(st.deadline);
    t.as_people();
    assert_eq!(t.group.try_pay(&t.m[3]), Err(Ok(GroupError::WrongPhase)), "acabou a carência");
    t.env.set_auths(&[]);
    let settlement = t.group.settle();
    assert_eq!(settlement.paid_up, 3);
    assert!(t.group.claimable(&t.m[2]) > 0);
    // Davi não pagou a última: fica fora da divisão entre quem pagou tudo. Se nunca foi
    // contemplado, recebe de volta o que pôs no fundo comum (art. 30); se tem carta, nada.
    assert_eq!(t.group.claimable(&t.m[3]) > 0, !t.info(3).contemplated);
}

#[test]
fn settle_follows_money_that_arrives_later_and_each_part_is_paid_once() {
    // Um contemplado da 1ª assembleia (q) não paga a 2ª e fica inadimplente. Dos três que
    // pagaram tudo, um ficou sem carta (faltou dinheiro na 2ª assembleia): ele recebe
    // primeiro, até o valor da carta. Quando a carta de q é cancelada depois do acerto, o
    // saldo inteiro entra na sobra, q passa a ter na faixa 2 o que pôs, e cada um resgata a
    // diferença.
    let t = setup();
    t.start();
    t.pay(&[0, 1, 2, 3]);
    t.hold(CLOSE_1, &point_a(&t.env));
    let q = t.contemplated()[0];
    let rest: std::vec::Vec<usize> = (0..4).filter(|&i| i != q).collect();
    t.pay(&rest);
    t.hold(CLOSE_2, &point_b(&t.env));
    t.group.mark_default(&t.m[q]);
    t.env.ledger().set_timestamp(t.group.state().deadline);
    assert_eq!(t.group.try_claim_share(&t.m[rest[0]]), Err(Ok(GroupError::WrongPhase)), "antes do acerto");
    let waiting: std::vec::Vec<usize> = rest.iter().copied().filter(|&i| !t.info(i).contemplated).collect();
    assert_eq!(waiting.len(), 1, "faltou dinheiro para uma carta na 2ª assembleia");
    let w = waiting[0];
    let pool = t.vault.settleable();
    assert!(pool < CARTA);
    let s = t.group.settle();
    assert_eq!((s.pending, s.refund, s.restitution, s.paid_up), (1, CARTA, 0, 3));
    assert_eq!(t.vault.settleable(), pool, "o acerto só fixa a divisão");
    assert_eq!(t.group.try_settle(), Err(Ok(GroupError::WrongPhase)));
    let before: std::vec::Vec<i128> = (0..4).map(|i| t.brl.balance(&t.m[i])).collect();
    // A sobra não chega ao valor da carta: vai toda para quem ficou sem carta. Qualquer um pede
    // o resgate por ele, sem assinatura; o dinheiro vai para o membro.
    assert_eq!(t.group.claim_share(&t.m[w]), pool);
    for &i in rest.iter().filter(|&&i| i != w) {
        assert_eq!(t.group.try_claim_share(&t.m[i]), Err(Ok(GroupError::AlreadyClaimed)), "nada a resgatar ainda");
    }
    assert_eq!(t.group.try_claim_share(&t.m[q]), Err(Ok(GroupError::NotPaid)), "antes do cancelamento, nada");
    assert_eq!(t.group.try_claim_share(&Address::generate(&t.env)), Err(Ok(GroupError::NotMember)));
    // A carta de q, cancelada depois do acerto: o saldo inteiro (1.000) entra na sobra, e q
    // passa a ter, na faixa 2, o que pôs (500), depois de quem ficou sem carta.
    assert_eq!(t.group.cancel_letter(&t.m[q]), CARTA);
    let total = pool + CARTA;
    let rest3 = (total - CARTA - PARCELA).max(0) / 3;
    let expected = |i: usize| if i == w { CARTA + rest3 } else if i == q { PARCELA } else { rest3 };
    for i in 0..4 {
        if t.group.claimable(&t.m[i]) > 0 {
            t.group.claim_share(&t.m[i]);
        }
        assert_eq!(t.group.claimed(&t.m[i]), expected(i), "membro {i}");
        assert_eq!(t.brl.balance(&t.m[i]), before[i] + expected(i));
    }
    assert!(t.vault.settleable() < 9, "sobra de arredondamento: alguns stroops");
    let b = t.vault.buckets();
    assert!(b.reserved <= b.common);
    assert_eq!(b.reserve_fund, 0);
}

#[test]
fn whoever_paid_everything_without_a_letter_comes_before_a_contemplated_defaulter() {
    // O cenário da revisão: os dois contemplados da 1ª param de pagar; um gasta a carta
    // inteira, o outro não gasta nada. Na 2ª, um dos pontuais é contemplado e o outro fica sem
    // carta. Cancelada a carta intacta, o saldo vai inteiro para a sobra: primeiro quem pagou
    // tudo e ficou sem carta (até 1.000), depois o contemplado inadimplente, até o que pôs.
    let t = setup();
    t.start();
    t.pay(&[0, 1, 2, 3]);
    t.hold(CLOSE_1, &point_a(&t.env));
    let won = t.contemplated();
    let (spender, keeper) = (won[0], won[1]);
    t.as_people();
    t.credit.redeem(&t.m[spender], &t.loja, &CARTA);
    let punctual: std::vec::Vec<usize> = (0..4).filter(|&i| !won.contains(&i)).collect();
    t.pay(&punctual);
    t.hold(CLOSE_2, &point_b(&t.env));
    let d = *punctual.iter().find(|&&i| !t.info(i).contemplated).unwrap();
    t.env.ledger().set_timestamp(t.group.state().deadline);
    assert_eq!(t.group.cancel_letter(&t.m[keeper]), CARTA);
    assert_eq!(t.group.try_cancel_letter(&t.m[spender]), Err(Ok(GroupError::NothingToCancel)), "carta gasta: nada a cancelar");
    let pool = t.vault.settleable();
    assert_eq!(pool, CARTA + 6 * RESERVA);
    t.group.settle();
    assert_eq!(t.group.claimable(&t.m[d]), CARTA);
    assert_eq!(t.group.claimable(&t.m[keeper]), 6 * RESERVA, "o que sobra depois de quem pagou tudo");
    assert_eq!(t.group.claimable(&t.m[spender]), 0);
}

#[test]
fn a_late_payer_does_not_take_the_place_of_who_paid_everything() {
    // Um contemplado da 1ª assembleia paga a última parcela só na carência. Na última
    // assembleia faltou dinheiro para uma carta, e quem pagou tudo em dia ficou sem. No
    // acerto, ele recebe primeiro o valor da carta em dinheiro (art. 31), e o resto é
    // dividido entre os quatro: 20 tBRL para cada, o mesmo que num grupo sem atraso. O atraso
    // não dá vantagem a ninguém.
    let t = setup();
    t.start();
    t.pay(&[0, 1, 2, 3]);
    t.hold(CLOSE_1, &point_a(&t.env));
    let late = t.contemplated()[0];
    let others: std::vec::Vec<usize> = (0..4).filter(|&i| i != late).collect();
    t.pay(&others);
    t.hold(CLOSE_2, &point_b(&t.env));
    let waiting: std::vec::Vec<usize> = (0..4).filter(|&i| !t.info(i).contemplated).collect();
    assert_eq!(waiting.len(), 1);
    let w = waiting[0];
    t.pay(&[late]);
    t.env.ledger().set_timestamp(t.group.state().deadline);
    let pool = t.vault.settleable();
    assert_eq!(pool, CARTA + 8 * RESERVA);
    assert_eq!(t.group.settle(), Settlement { pending: 1, refund: CARTA, restitution: 0, paid_up: 4, installments: 2, contemplated_share: false });
    let share = (pool - CARTA) / 4;
    assert_eq!(share, 2 * RESERVA);
    assert_eq!(t.group.claimable(&t.m[w]), CARTA + share);
    for i in (0..4).filter(|&i| i != w) {
        assert_eq!(t.group.claimable(&t.m[i]), share);
    }
}

#[test]
fn a_defaulter_never_contemplated_gets_back_what_they_put_in_the_common_fund() {
    // Quem não foi contemplado e deixou de pagar não perde o que pôs no fundo comum: recebe
    // de volta antes da divisão entre quem pagou tudo (art. 30). Não há multa nesta versão.
    let t = setup();
    t.start();
    t.pay(&[0, 1, 2, 3]);
    t.hold(CLOSE_1, &point_a(&t.env));
    let d = (0..4).find(|&i| !t.info(i).contemplated).unwrap();
    let rest: std::vec::Vec<usize> = (0..4).filter(|&i| i != d).collect();
    t.pay(&rest);
    t.hold(CLOSE_2, &point_b(&t.env));
    t.group.mark_default(&t.m[d]);
    t.env.ledger().set_timestamp(t.group.state().deadline);
    let pool = t.vault.settleable();
    assert_eq!(pool, CARTA / 2 + 7 * RESERVA);
    assert_eq!(t.group.settle(), Settlement { pending: 0, refund: CARTA, restitution: PARCELA, paid_up: 3, installments: 1, contemplated_share: false });
    assert_eq!(t.group.claimable(&t.m[d]), PARCELA);
    for &i in &rest {
        assert_eq!(t.group.claimable(&t.m[i]), (pool - PARCELA) / 3);
    }
    let before = t.brl.balance(&t.m[d]);
    t.group.claim_share(&t.m[d]);
    assert_eq!(t.brl.balance(&t.m[d]), before + PARCELA);
}

#[test]
fn highest_bid_wins_among_those_not_drawn() {
    // Quatro lances diferentes: depois do sorteio, a vaga do lance vai para o maior entre quem
    // não foi sorteado.
    let t = setup();
    t.start();
    t.pay(&[0, 1, 2, 3]);
    let amounts = [100, 400, 300, 200].map(|v: i128| v * 10_000_000);
    for i in 0..4 {
        t.bid(i, amounts[i]);
    }
    t.hold(CLOSE_1, &point_a(&t.env));
    let won = t.contemplated();
    assert_eq!(won.len(), 2);
    let drawn = *won.iter().find(|&&i| t.info(i).prepaid == 0).unwrap();
    let by_bid = *won.iter().find(|&&i| t.info(i).prepaid > 0).unwrap();
    let best = (0..4).filter(|&i| i != drawn).max_by_key(|&i| amounts[i]).unwrap();
    assert_eq!(by_bid, best);
    assert_eq!(t.info(by_bid).prepaid, amounts[best]);
}

#[test]
fn with_one_slot_per_assembly_a_bid_still_can_win() {
    // 4 cotas em 4 assembleias: uma vaga por assembleia, que vai para o sorteio. O lance tem
    // a sua vaga logo depois, se houver dinheiro: senão, nenhum lance venceria nunca.
    let t = setup_with(|env, args| env.register(Group, args), 4);
    t.start();
    t.pay(&[0, 1, 2, 3]);
    let amounts = [100, 400, 300, 200].map(|v: i128| v * 10_000_000);
    for i in 0..4 {
        t.bid(i, amounts[i]);
    }
    t.hold(CLOSE_1, &point_a(&t.env));
    let won = t.contemplated();
    assert_eq!(won.len(), 2);
    let drawn = *won.iter().find(|&&i| t.info(i).prepaid == 0).unwrap();
    let best = (0..4).filter(|&i| i != drawn).max_by_key(|&i| amounts[i]).unwrap();
    assert!(won.contains(&best));
}

#[test]
fn a_lost_slot_comes_back_in_the_next_assembly() {
    // Na 1ª assembleia a Ana atrasa e só uma carta cabe no fundo. Na 2ª, ela paga as duas
    // parcelas e todos pagam: as vagas são o que falta contemplar (3) pelas assembleias que
    // faltam (1), e ninguém que pagou fica sem carta.
    let t = setup();
    t.start();
    t.pay(&[1, 2, 3]);
    t.hold(CLOSE_1, &point_a(&t.env));
    assert_eq!(t.contemplated().len(), 1);
    t.pay(&[0, 0, 1, 2, 3]);
    let winners = t.hold(CLOSE_2, &point_b(&t.env));
    assert_eq!(winners.len(), 3);
    assert_eq!(t.contemplated().len(), 4);
}

#[test]
fn defaulted_members_can_vote_to_unblock_a_stuck_draw() {
    // Metade das cotas não paga e é marcada durante um sorteio que nunca sai. Sem os votos
    // delas, o grupo nunca teria maioria para sair: com o sorteio preso além do limite,
    // todas as cotas votam.
    let t = setup();
    t.start();
    t.pay(&[0, 1]);
    t.env.ledger().set_timestamp(CLOSE_1);
    t.group.close_assembly();
    t.group.mark_default(&t.m[2]);
    t.group.mark_default(&t.m[3]);
    let v2 = wasm_hash(&t.env, group_v2::WASM);
    t.as_people();
    assert_eq!(t.group.try_approve_code(&t.m[2], &PURPOSE_UPGRADE, &v2), Err(Ok(GroupError::Defaulted)));
    t.env.set_auths(&[]);
    vote(&t, &[0, 1], PURPOSE_UPGRADE, &v2);
    t.env.ledger().set_timestamp(CLOSE_1 + DRAW_TIMEOUT_SECS);
    assert!(!t.group.is_approved(&PURPOSE_UPGRADE, &v2));
    vote(&t, &[2], PURPOSE_UPGRADE, &v2);
    assert!(t.group.is_approved(&PURPOSE_UPGRADE, &v2));
    t.group.upgrade(&v2);
    assert_eq!(t.group.version(), 2);
}

#[test]
fn votes_last_only_for_the_assembly_where_they_were_given() {
    let t = setup();
    t.start();
    let v2 = wasm_hash(&t.env, group_v2::WASM);
    vote(&t, &[0, 1, 2], PURPOSE_UPGRADE, &v2);
    assert!(t.group.is_approved(&PURPOSE_UPGRADE, &v2));
    t.pay(&[0, 1, 2, 3]);
    t.hold(CLOSE_1, &point_a(&t.env));
    assert_eq!(t.group.votes(&PURPOSE_UPGRADE, &v2), 0);
    assert!(!t.group.is_approved(&PURPOSE_UPGRADE, &v2));
    // Votos dados durante o sorteio (só servem para um sorteio preso) também não passam para
    // a assembleia seguinte.
    t.pay(&[0, 1, 2, 3]);
    t.env.ledger().set_timestamp(CLOSE_2);
    t.group.close_assembly();
    vote(&t, &[0, 1, 2], PURPOSE_UPGRADE, &v2);
    assert_eq!(t.group.votes(&PURPOSE_UPGRADE, &v2), 3);
    t.env.ledger().set_timestamp(CLOSE_2 + 40);
    t.group.assemble(&point_b(&t.env));
    assert_eq!(t.group.votes(&PURPOSE_UPGRADE, &v2), 0);
}

#[test]
fn in_the_pro_rata_split_whoever_already_got_a_letter_stays_out() {
    // Ninguém paga a 2ª parcela. As cartas dos dois contemplados (intactas) são canceladas:
    // o saldo vai para a sobra, e eles passam a ter, na faixa 2, o que puseram. Os dois nunca
    // contemplados também recebem, na faixa 2, o que puseram; o que sobra (o fundo de
    // reserva) vai, na proporção das parcelas, só para os nunca contemplados.
    let t = setup();
    t.start();
    t.pay(&[0, 1, 2, 3]);
    t.hold(CLOSE_1, &point_a(&t.env));
    let won = t.contemplated();
    t.hold(CLOSE_2, &point_b(&t.env));
    t.env.ledger().set_timestamp(t.group.state().deadline);
    for &i in &won {
        assert_eq!(t.group.cancel_letter(&t.m[i]), CARTA);
    }
    let pool = t.vault.settleable();
    assert_eq!(pool, 2 * CARTA + 4 * RESERVA);
    let s = t.group.settle();
    assert_eq!((s.paid_up, s.restitution, s.installments, s.contemplated_share), (0, 2 * PARCELA, 2, false));
    for i in 0..4 {
        let expected = if won.contains(&i) { PARCELA } else { PARCELA + 2 * RESERVA };
        assert_eq!(t.group.claimable(&t.m[i]), expected, "membro {i}");
    }
}

#[test]
fn nobody_joins_before_the_beacon_is_wired() {
    let t = setup();
    let args: Args = (t.admin.clone(), t.brl.address.clone(), t.vault.address.clone(), t.credit.address.clone(), CARTA, PARCELA, FEE_BPS, RESERVE_BPS, 4, 2, PERIOD);
    let fresh = GroupClient::new(&t.env, &t.env.register(Group, args));
    let ana = Address::generate(&t.env);
    t.as_people();
    fresh.invite(&ana);
    assert_eq!(fresh.try_join(&ana), Err(Ok(GroupError::NoBeacon)));
}

#[test]
fn a_letter_not_used_becomes_money_at_the_end_for_who_paid_everything() {
    // Art. 31: depois da carência, quem tem carta e pagou tudo pode receber em dinheiro o
    // saldo que não usou, sem mexer na sobra dos outros. Quem não pagou tudo, não.
    let t = setup();
    t.start();
    t.pay(&[0, 1, 2, 3]);
    t.hold(CLOSE_1, &point_a(&t.env));
    let won = t.contemplated();
    let (a, q) = (won[0], won[1]);
    let rest: std::vec::Vec<usize> = (0..4).filter(|&i| i != q).collect();
    t.pay(&rest);
    t.hold(CLOSE_2, &point_b(&t.env));
    t.as_people();
    t.credit.redeem(&t.m[a], &t.loja, &(300 * 10_000_000));
    assert_eq!(t.group.try_cash_out_letter(&t.m[a]), Err(Ok(GroupError::TooEarly)), "na carência, não");
    t.env.set_auths(&[]);
    t.env.ledger().set_timestamp(t.group.state().deadline);
    // Só o titular pede.
    let golpe = Address::generate(&t.env);
    t.env.mock_auths(&[MockAuth {
        address: &golpe,
        invoke: &MockAuthInvoke { contract: &t.group.address, fn_name: "cash_out_letter", args: (&t.m[a],).into_val(&t.env), sub_invokes: &[] },
    }]);
    assert!(t.group.try_cash_out_letter(&t.m[a]).is_err());
    t.as_people();
    let settleable = t.vault.settleable();
    let before = t.brl.balance(&t.m[a]);
    assert_eq!(t.group.cash_out_letter(&t.m[a]), CARTA - 300 * 10_000_000);
    assert_eq!(t.brl.balance(&t.m[a]), before + CARTA - 300 * 10_000_000);
    assert_eq!(t.vault.settleable(), settleable, "a sobra dos outros não muda");
    assert_eq!(t.group.try_cash_out_letter(&t.m[a]), Err(Ok(GroupError::NothingToCancel)));
    assert_eq!(t.group.try_cash_out_letter(&t.m[q]), Err(Ok(GroupError::NotPaid)), "quem não pagou tudo, não");
}

#[test]
fn a_contemplated_defaulter_gets_back_what_they_put_in_minus_what_they_spent() {
    // Quem venceu pelo lance antecipou a parte do fundo comum da 2ª parcela: já pôs os 1.000
    // da carta. Se ele não pagar a 2ª (faltariam só a taxa e o fundo de reserva) e a carta
    // for cancelada, o saldo vai para a sobra e ele recebe, na faixa 2 do acerto, o que pôs:
    // não perde o dinheiro.
    let t = setup();
    t.start();
    t.pay(&[0, 1, 2, 3]);
    for i in 0..4 {
        t.bid(i, PARCELA);
    }
    t.hold(CLOSE_1, &point_a(&t.env));
    let b = (0..4).find(|&i| t.info(i).prepaid == PARCELA).unwrap();
    assert_eq!(t.info(b).contributed, CARTA);
    let others: std::vec::Vec<usize> = (0..4).filter(|&i| i != b).collect();
    t.pay(&others);
    t.hold(CLOSE_2, &point_b(&t.env));
    t.group.mark_default(&t.m[b]);
    t.env.ledger().set_timestamp(t.group.state().deadline);
    assert_eq!(t.group.cancel_letter(&t.m[b]), CARTA);
    let s = t.group.settle();
    assert_eq!(s.pending, 0);
    assert!(t.vault.settleable() >= CARTA);
    assert_eq!(t.group.claimable(&t.m[b]), CARTA);
    let before = t.brl.balance(&t.m[b]);
    t.group.claim_share(&t.m[b]);
    assert_eq!(t.brl.balance(&t.m[b]), before + CARTA);
}

#[test]
fn after_the_grace_period_an_unmarked_defaulter_letter_can_be_cancelled() {
    // Um contemplado que não pagou tudo e que ninguém marcou como inadimplente: depois da
    // carência, o cancelamento marca e congela na mesma chamada, antes que ele gaste a carta.
    let t = setup();
    t.start();
    t.pay(&[0, 1, 2, 3]);
    t.hold(CLOSE_1, &point_a(&t.env));
    let won = t.contemplated();
    let (q, r) = (won[0], won[1]);
    let rest: std::vec::Vec<usize> = (0..4).filter(|&i| i != q).collect();
    t.pay(&rest);
    t.hold(CLOSE_2, &point_b(&t.env));
    t.env.ledger().set_timestamp(t.group.state().deadline);
    assert!(!t.info(q).defaulted);
    assert_eq!(t.group.cancel_letter(&t.m[q]), CARTA);
    assert!(t.info(q).defaulted);
    let letter = t.credit.letter(&t.m[q]).unwrap();
    assert!(letter.frozen);
    assert_eq!(letter.value, letter.spent);
    assert_eq!(t.group.try_cancel_letter(&t.m[r]), Err(Ok(GroupError::NothingToCancel)), "quem pagou tudo fica com a carta");
}

#[test]
fn nobody_paid_everything_splits_by_installments_paid() {
    // 3 assembleias, sorteador de teste (aceita qualquer ponto). Ninguém paga as três: a
    // sobra volta na proporção das parcelas pagas (Ana 2, Bruno e Carla 1, Davi 0).
    let env = Env::default();
    env.ledger().set_timestamp(START);
    env.cost_estimate().budget().reset_unlimited();
    env.mock_all_auths();
    let admin = Address::generate(&env);
    let brl_id = env.register(brl::WASM, (admin.clone(),));
    let registry_id = env.register(registry::WASM, (admin.clone(),));
    let beacon_id = env.register(AnyBeacon, ());
    let vault_id = env.register(vault::WASM, (admin.clone(), brl_id.clone(), CARTA));
    let credit_id = env.register(credit::WASM, (admin.clone(), vault_id.clone(), registry_id.clone()));
    let group_id = env.register(
        Group,
        (admin.clone(), brl_id.clone(), vault_id.clone(), credit_id.clone(), CARTA, PARCELA, FEE_BPS, RESERVE_BPS, 4u32, 3u32, PERIOD),
    );
    let brl = brl::Client::new(&env, &brl_id);
    let vault = vault::Client::new(&env, &vault_id);
    let group = GroupClient::new(&env, &group_id);
    vault.set_authorities(&group_id, &credit_id);
    credit::Client::new(&env, &credit_id).set_group(&group_id);
    group.set_beacon(&beacon_id);
    let m: std::vec::Vec<Address> = (0..4).map(|_| Address::generate(&env)).collect();
    for who in &m {
        brl.mint(who, &(5 * TOTAL));
        group.invite(who);
        group.join(who);
    }
    group.start();
    let hold = |group: &GroupClient| {
        env.ledger().set_timestamp(group.state().deadline);
        group.close_assembly();
        env.ledger().set_timestamp(env.ledger().timestamp() + 40);
        group.assemble(&point_a(&env));
    };
    for who in &m[0..3] {
        group.pay(who);
    }
    hold(&group);
    group.pay(&m[0]);
    hold(&group);
    hold(&group);
    env.ledger().set_timestamp(group.state().deadline);
    let s = group.settle();
    assert_eq!((s.pending, s.paid_up), (0, 0));
    // Quem nunca foi contemplado recebe primeiro o que pôs no fundo comum (art. 30); o resto,
    // na proporção das parcelas pagas pelos nunca contemplados: quem já levou carta não entra.
    let infos: std::vec::Vec<MemberInfo> = m.iter().map(|w| group.member(w).unwrap()).collect();
    let r: std::vec::Vec<i128> = infos.iter().map(|i| if i.contemplated { 0 } else { i.contributed }).collect();
    let w3: std::vec::Vec<i128> = infos.iter().map(|i| if i.contemplated { 0 } else { i.paid as i128 }).collect();
    let rt: i128 = r.iter().sum();
    let wt: i128 = w3.iter().sum();
    assert_eq!((s.restitution, s.installments as i128, s.contemplated_share), (rt, wt, false));
    assert!(rt > 0 && infos.iter().any(|i| i.contemplated));
    let pool = vault.settleable();
    for k in 0..3 {
        let expected = pool.min(rt) * r[k] / rt + (pool - rt).max(0) * w3[k] / wt;
        assert_eq!(group.claimable(&m[k]), expected);
    }
    assert_eq!(group.try_claim_share(&m[3]), Err(Ok(GroupError::NotPaid)), "Davi não pagou nada");
    for who in &m[0..3] {
        if group.claimable(who) > 0 {
            group.claim_share(who);
        }
    }
    assert!(vault.settleable() < 4, "sobra de arredondamento");
}

#[test]
fn settle_only_after_the_last_assembly() {
    let t = setup();
    t.start();
    assert_eq!(t.group.try_settle(), Err(Ok(GroupError::WrongPhase)));
    assert_eq!(t.group.try_cancel_letter(&t.m[0]), Err(Ok(GroupError::TooEarly)));
}

// ------------------------------------------------------------------ assembleia que aprova código

#[test]
fn beacon_votes_do_not_upgrade_the_group() {
    // O ataque da revisão: os membros aprovam um código como sorteador; o admin tenta usar
    // esse voto para trocar o código do grupo. Cada voto vale só para a finalidade dele.
    let t = setup();
    t.start();
    let beacon_code = wasm_hash(&t.env, beacon::WASM);
    vote(&t, &[0, 1, 2], PURPOSE_BEACON, &beacon_code);
    assert!(t.group.is_approved(&PURPOSE_BEACON, &beacon_code));
    assert!(!t.group.is_approved(&PURPOSE_UPGRADE, &beacon_code));
    t.as_people();
    assert_eq!(t.group.try_upgrade(&beacon_code), Err(Ok(GroupError::NotApproved)));
    assert_eq!(t.group.version(), 1);
    assert_eq!(t.group.try_approve_code(&t.m[0], &7, &beacon_code), Err(Ok(GroupError::UnknownPurpose)));
}

#[test]
fn upgrade_needs_the_majority_and_keeps_the_state() {
    let t = setup_with(|env, args| env.register(group_v1::WASM, args), 2);
    t.start();
    t.pay(&[0, 1]);
    let v2 = wasm_hash(&t.env, group_v2::WASM);
    t.as_people();
    assert_eq!(t.group.try_upgrade(&v2), Err(Ok(GroupError::NotApproved)), "sem assembleia, não troca");
    vote(&t, &[0, 1], PURPOSE_UPGRADE, &v2);
    t.as_people();
    assert_eq!(t.group.try_upgrade(&v2), Err(Ok(GroupError::NotApproved)), "2 de 4 não é maioria");
    vote(&t, &[2], PURPOSE_UPGRADE, &v2);
    assert!(t.group.is_approved(&PURPOSE_UPGRADE, &v2));
    assert_eq!(t.group.version(), 1);
    t.as_people();
    t.group.upgrade(&v2);
    assert_eq!(t.group.version(), 2);
    // Mesmo endereço, mesmo estado.
    assert_eq!(t.group.members().len(), 4);
    assert_eq!(t.info(0).paid, 1);
    assert_eq!(t.group.state().assembly, 1);
    // Os votos foram consumidos: voltar para a v1 (e depois ir de novo para a v2) pede votos novos.
    assert_eq!(t.group.votes(&PURPOSE_UPGRADE, &v2), 0);
    let v1 = wasm_hash(&t.env, group_v1::WASM);
    t.as_people();
    assert_eq!(t.group.try_upgrade(&v1), Err(Ok(GroupError::NotApproved)));
    vote(&t, &[0, 1, 2], PURPOSE_UPGRADE, &v1);
    t.as_people();
    t.group.upgrade(&v1);
    assert_eq!(t.group.version(), 1);
    assert_eq!(t.group.try_upgrade(&v2), Err(Ok(GroupError::NotApproved)));
}

#[test]
fn upgrade_consumes_the_votes_in_this_code() {
    // O grupo compilado deste código (não um WASM pronto) aprova e atualiza; os votos usados
    // somem, e a mesma atualização, de novo, pediria votos novos.
    let t = setup();
    t.start();
    let v2 = wasm_hash(&t.env, group_v2::WASM);
    vote(&t, &[0, 1, 2], PURPOSE_UPGRADE, &v2);
    t.as_people();
    t.group.upgrade(&v2);
    assert_eq!(t.group.version(), 2);
    assert_eq!(t.group.votes(&PURPOSE_UPGRADE, &v2), 0);
    assert!(!t.group.is_approved(&PURPOSE_UPGRADE, &v2));
}

#[test]
fn upgrade_to_unapproved_code_is_refused_by_the_contract() {
    // No contrato compilado deste código (o teste anterior usa os WASM das duas versões).
    let t = setup();
    t.start();
    let v2 = wasm_hash(&t.env, group_v2::WASM);
    vote(&t, &[0, 1], PURPOSE_UPGRADE, &v2);
    t.as_people();
    assert_eq!(t.group.try_upgrade(&v2), Err(Ok(GroupError::NotApproved)));
    assert_eq!(t.group.version(), 1);
}

#[test]
fn approvals_do_not_count_before_the_group_starts() {
    // Antes do início, com cotas abertas, ninguém aprova nada: nem um membro sozinho, nem a
    // maioria dos que já entraram.
    let t = setup();
    let v2 = wasm_hash(&t.env, group_v2::WASM);
    vote(&t, &[0, 1, 2, 3], PURPOSE_UPGRADE, &v2);
    assert!(!t.group.is_approved(&PURPOSE_UPGRADE, &v2));
    t.as_people();
    assert_eq!(t.group.try_upgrade(&v2), Err(Ok(GroupError::NotApproved)));
    let new_beacon = t.env.register(beacon_v2::WASM, ());
    vote(&t, &[0, 1, 2, 3], PURPOSE_BEACON, &wasm_hash(&t.env, beacon_v2::WASM));
    t.as_people();
    assert_eq!(t.group.try_set_beacon(&new_beacon), Err(Ok(GroupError::NotApproved)));
}

#[test]
fn only_the_admin_requests_upgrades_and_beacon_swaps_even_when_approved() {
    let t = setup();
    t.start();
    let v2 = wasm_hash(&t.env, group_v2::WASM);
    vote(&t, &[0, 1, 2, 3], PURPOSE_UPGRADE, &v2);
    t.env.mock_auths(&[MockAuth {
        address: &t.m[0],
        invoke: &MockAuthInvoke { contract: &t.group.address, fn_name: "upgrade", args: (&v2,).into_val(&t.env), sub_invokes: &[] },
    }]);
    assert!(t.group.try_upgrade(&v2).is_err());
    let new_beacon = t.env.register(beacon_v2::WASM, ());
    vote(&t, &[0, 1, 2], PURPOSE_BEACON, &wasm_hash(&t.env, beacon_v2::WASM));
    t.env.mock_auths(&[MockAuth {
        address: &t.m[0],
        invoke: &MockAuthInvoke { contract: &t.group.address, fn_name: "set_beacon", args: (&new_beacon,).into_val(&t.env), sub_invokes: &[] },
    }]);
    assert!(t.group.try_set_beacon(&new_beacon).is_err());
    assert!(t.group.is_beacon(&t.beacon));
}

#[test]
fn non_member_repeated_and_revoked_votes_do_not_count() {
    let t = setup();
    t.start();
    let h = wasm_hash(&t.env, group_v2::WASM);
    t.as_people();
    let golpe = Address::generate(&t.env);
    assert_eq!(t.group.try_approve_code(&golpe, &PURPOSE_UPGRADE, &h), Err(Ok(GroupError::NotMember)));
    t.group.approve_code(&t.m[0], &PURPOSE_UPGRADE, &h);
    assert_eq!(t.group.try_approve_code(&t.m[0], &PURPOSE_UPGRADE, &h), Err(Ok(GroupError::AlreadyVoted)));
    t.group.approve_code(&t.m[1], &PURPOSE_UPGRADE, &h);
    t.group.approve_code(&t.m[2], &PURPOSE_UPGRADE, &h);
    assert!(t.group.is_approved(&PURPOSE_UPGRADE, &h));
    // Ninguém retira o voto de outro: a Ana não desfaz o voto do Bruno.
    t.env.mock_auths(&[MockAuth {
        address: &t.m[0],
        invoke: &MockAuthInvoke { contract: &t.group.address, fn_name: "revoke_code", args: (&t.m[1], PURPOSE_UPGRADE, &h).into_val(&t.env), sub_invokes: &[] },
    }]);
    assert!(t.group.try_revoke_code(&t.m[1], &PURPOSE_UPGRADE, &h).is_err());
    assert!(t.group.is_approved(&PURPOSE_UPGRADE, &h));
    t.as_people();
    t.group.revoke_code(&t.m[2], &PURPOSE_UPGRADE, &h);
    assert!(!t.group.is_approved(&PURPOSE_UPGRADE, &h));
    assert_eq!(t.group.try_revoke_code(&t.m[2], &PURPOSE_UPGRADE, &h), Err(Ok(GroupError::NotVoted)));
    // Voto de membro em outra conta não vale: a Ana não vota pelo Bruno.
    t.env.mock_auths(&[MockAuth {
        address: &t.m[0],
        invoke: &MockAuthInvoke { contract: &t.group.address, fn_name: "approve_code", args: (&t.m[3], PURPOSE_UPGRADE, &h).into_val(&t.env), sub_invokes: &[] },
    }]);
    assert!(t.group.try_approve_code(&t.m[3], &PURPOSE_UPGRADE, &h).is_err());
}

#[test]
fn defaulted_members_do_not_vote_and_the_majority_is_of_all_quotas() {
    let t = setup();
    t.start();
    let h = wasm_hash(&t.env, group_v2::WASM);
    t.pay(&[0, 1, 2]);
    t.hold(CLOSE_1, &point_a(&t.env));
    // Davi, atrasado mas ainda não marcado, vota; marcado como inadimplente, o voto dele deixa
    // de contar.
    vote(&t, &[3], PURPOSE_UPGRADE, &h);
    t.group.mark_default(&t.m[3]);
    t.as_people();
    assert_eq!(t.group.try_approve_code(&t.m[0], &PURPOSE_UPGRADE, &h), Ok(Ok(())));
    assert_eq!(t.group.try_approve_code(&t.m[3], &PURPOSE_UPGRADE, &h), Err(Ok(GroupError::Defaulted)));
    let other = wasm_hash(&t.env, beacon_v2::WASM);
    assert_eq!(t.group.try_approve_code(&t.m[3], &PURPOSE_UPGRADE, &other), Err(Ok(GroupError::Defaulted)));
    // Ana e Davi: 2 votos guardados, mas o do Davi não conta. 1 (ou 2) de 4 cotas não é
    // maioria, mesmo com só 3 membros em dia: marcar inadimplentes não baixa o número de
    // votos necessários.
    assert_eq!(t.group.votes(&PURPOSE_UPGRADE, &h), 2);
    vote(&t, &[1], PURPOSE_UPGRADE, &h);
    assert!(!t.group.is_approved(&PURPOSE_UPGRADE, &h), "Ana e Bruno, 2 de 4 cotas, mais o voto do inadimplente");
    vote(&t, &[2], PURPOSE_UPGRADE, &h);
    assert!(t.group.is_approved(&PURPOSE_UPGRADE, &h));
}

#[test]
fn votes_expire_when_any_code_changes() {
    // Votos guardados não ficam valendo para sempre: qualquer mudança de código (aqui, a
    // troca do sorteador) invalida os votos dados antes, para qualquer código.
    let t = setup();
    t.start();
    let v2 = wasm_hash(&t.env, group_v2::WASM);
    vote(&t, &[0, 1, 2], PURPOSE_UPGRADE, &v2);
    let new_beacon = t.env.register(beacon_v2::WASM, ());
    vote(&t, &[0, 1, 2], PURPOSE_BEACON, &wasm_hash(&t.env, beacon_v2::WASM));
    assert!(t.group.is_approved(&PURPOSE_UPGRADE, &v2));
    let before = t.group.epoch();
    t.as_people();
    t.group.set_beacon(&new_beacon);
    assert_eq!(t.group.epoch(), before + 1);
    assert_eq!(t.group.votes(&PURPOSE_UPGRADE, &v2), 0);
    assert!(!t.group.is_approved(&PURPOSE_UPGRADE, &v2));
    assert_eq!(t.group.try_upgrade(&v2), Err(Ok(GroupError::NotApproved)));
    // Com votos novos, passa.
    vote(&t, &[0, 1, 2], PURPOSE_UPGRADE, &v2);
    t.as_people();
    t.group.upgrade(&v2);
    assert_eq!(t.group.version(), 2);
}

#[test]
fn set_beacon_needs_an_approved_code_and_the_votes_are_consumed() {
    let t = setup();
    t.start();
    let new_beacon = t.env.register(beacon_v2::WASM, ());
    t.as_people();
    assert_eq!(t.group.try_set_beacon(&new_beacon), Err(Ok(GroupError::NotApproved)));
    assert!(t.group.is_beacon(&t.beacon));
    // O grupo lê o código do outro contrato e confere com o que a maioria aprovou.
    let h = wasm_hash(&t.env, beacon_v2::WASM);
    vote(&t, &[0, 1, 2], PURPOSE_BEACON, &h);
    t.as_people();
    t.group.set_beacon(&new_beacon);
    assert!(t.group.is_beacon(&new_beacon));
    // Repetir é inofensivo (o wire roda de novo).
    t.group.set_beacon(&new_beacon);
    // Os votos foram usados: outro contrato com o mesmo código precisa de votos novos, e
    // voltar ao sorteador anterior também.
    assert_eq!(t.group.votes(&PURPOSE_BEACON, &h), 0);
    let twin = t.env.register(beacon_v2::WASM, ());
    assert_eq!(t.group.try_set_beacon(&twin), Err(Ok(GroupError::NotApproved)));
    assert_eq!(t.group.try_set_beacon(&t.beacon), Err(Ok(GroupError::NotApproved)));
}

#[test]
fn no_code_changes_while_a_draw_is_pending() {
    // Fechada a assembleia, ninguém troca o código do grupo nem o sorteador antes do sorteio,
    // mesmo com os votos: senão o admin escolheria qual código sorteia depois de ver o número.
    let t = setup();
    t.start();
    t.pay(&[0, 1, 2, 3]);
    let v2 = wasm_hash(&t.env, group_v2::WASM);
    let new_beacon = t.env.register(beacon_v2::WASM, ());
    // Votos dados antes do fechamento perdem a validade nele.
    vote(&t, &[0, 1, 2], PURPOSE_UPGRADE, &v2);
    t.env.ledger().set_timestamp(CLOSE_1);
    t.group.close_assembly();
    assert_eq!(t.group.votes(&PURPOSE_UPGRADE, &v2), 0);
    vote(&t, &[0, 1, 2], PURPOSE_UPGRADE, &v2);
    vote(&t, &[0, 1, 2], PURPOSE_BEACON, &wasm_hash(&t.env, beacon_v2::WASM));
    t.as_people();
    assert_eq!(t.group.try_upgrade(&v2), Err(Ok(GroupError::WrongPhase)));
    assert_eq!(t.group.try_set_beacon(&new_beacon), Err(Ok(GroupError::WrongPhase)));
    // Se o sorteio ficar preso além do limite de espera (falha sempre, por exemplo), qualquer
    // um executa a atualização aprovada depois do fechamento, sem o admin, e ela fixa uma
    // rodada nova, futura: a antiga, que já pode ser pública, não vale mais.
    let later = CLOSE_1 + DRAW_TIMEOUT_SECS;
    t.env.ledger().set_timestamp(later);
    t.env.set_auths(&[]);
    t.group.upgrade(&v2);
    assert_eq!(t.group.version(), 2);
    let round = (later - GENESIS) / 3 + 1 + DRAW_DELAY_ROUNDS;
    assert_eq!(t.group.state().phase, Phase::Drawing(round, t.beacon.clone()));
    assert_eq!(t.group.state().closed_at, later);
    assert!(t.group.try_assemble(&point_a(&t.env)).is_err(), "a rodada antiga não vale mais");
}

#[test]
fn votes_given_before_the_close_do_not_redo_a_stuck_draw() {
    // Uma aprovação que ficou pendente desde a coleta não serve para mexer no sorteio: no
    // sorteio preso, só votos dados depois do fechamento, pela maioria das cotas.
    let t = setup();
    t.start();
    t.pay(&[0, 1, 2, 3]);
    let v2 = wasm_hash(&t.env, group_v2::WASM);
    vote(&t, &[0, 1, 2], PURPOSE_UPGRADE, &v2);
    assert!(t.group.is_approved(&PURPOSE_UPGRADE, &v2));
    t.env.ledger().set_timestamp(CLOSE_1);
    t.group.close_assembly();
    t.env.ledger().set_timestamp(CLOSE_1 + DRAW_TIMEOUT_SECS);
    assert_eq!(t.group.try_upgrade(&v2), Err(Ok(GroupError::NotApproved)));
    assert_eq!(t.group.version(), 1);
}

#[test]
fn payments_and_bids_wait_while_a_draw_is_pending() {
    // Fechada a assembleia, ninguém entra na lista de quem pode ser sorteado: nem quem paga
    // depois, nem quem dá lance depois. E quem já foi contemplado não dá lance.
    let t = setup();
    t.start();
    t.pay(&[0, 1, 2]);
    t.env.ledger().set_timestamp(CLOSE_1);
    t.group.close_assembly();
    t.as_people();
    assert_eq!(t.group.try_pay(&t.m[3]), Err(Ok(GroupError::WrongPhase)));
    assert_eq!(t.group.try_bid(&t.m[0], &1), Err(Ok(GroupError::WrongPhase)));
    t.env.set_auths(&[]);
    t.env.ledger().set_timestamp(CLOSE_1 + 40);
    t.group.assemble(&point_a(&t.env));
    let w = t.contemplated()[0];
    t.pay(&[w]);
    t.as_people();
    assert_eq!(t.group.try_bid(&t.m[w], &1), Err(Ok(GroupError::AlreadyContemplated)));
}

#[test]
fn emptying_the_group_before_the_start_does_not_bring_back_changes_without_votes() {
    // Antes do primeiro membro, o admin muda o código sozinho. Depois que alguém entrou, não
    // mais, nem se o admin tirar todo mundo antes do início. E votos dados antes do início não
    // valem depois dele (as cotas ainda estavam mudando).
    let t = setup();
    let v2 = wasm_hash(&t.env, group_v2::WASM);
    vote(&t, &[0, 1, 2], PURPOSE_UPGRADE, &v2);
    t.as_people();
    for i in 0..4 {
        t.group.remove(&t.m[i]);
    }
    assert!(t.group.members().is_empty());
    assert_eq!(t.group.try_upgrade(&v2), Err(Ok(GroupError::NotApproved)));
    let new_beacon = t.env.register(beacon_v2::WASM, ());
    assert_eq!(t.group.try_set_beacon(&new_beacon), Err(Ok(GroupError::NotApproved)));
    for i in 0..4 {
        t.group.invite(&t.m[i]);
        t.group.join(&t.m[i]);
    }
    t.env.set_auths(&[]);
    t.start();
    assert_eq!(t.group.votes(&PURPOSE_UPGRADE, &v2), 0);
    assert!(!t.group.is_approved(&PURPOSE_UPGRADE, &v2));
}

#[test]
fn a_twin_of_the_same_beacon_does_not_redo_the_draw() {
    // Outro endereço com o mesmo código do sorteador não serve para fixar rodada nova: seria
    // o mesmo sorteador, e o sorteio seria refeito. A rodada fixada continua valendo.
    let t = setup();
    t.start();
    t.pay(&[0, 1, 2, 3]);
    let twin = t.env.register(beacon::WASM, ());
    t.env.ledger().set_timestamp(CLOSE_1);
    t.group.close_assembly();
    vote(&t, &[0, 1, 2], PURPOSE_BEACON, &wasm_hash(&t.env, beacon::WASM));
    t.env.ledger().set_timestamp(CLOSE_1 + DRAW_TIMEOUT_SECS);
    // Depois do limite, qualquer um executa a troca aprovada.
    t.group.set_beacon(&twin);
    assert!(t.group.is_beacon(&twin));
    assert_eq!(t.group.try_retry_draw(), Err(Ok(GroupError::SameBeacon)));
    t.group.assemble(&point_a(&t.env));
    assert_eq!(t.group.state().assembly, 2);
}

#[test]
fn beacon_swap_applies_to_the_next_assemblies() {
    let t = setup();
    t.start();
    t.pay(&[0, 1, 2, 3]);
    t.hold(CLOSE_1, &point_a(&t.env));
    let new_beacon = t.env.register(beacon_v2::WASM, ());
    vote(&t, &[0, 1, 2], PURPOSE_BEACON, &wasm_hash(&t.env, beacon_v2::WASM));
    t.as_people();
    t.group.set_beacon(&new_beacon);
    t.env.set_auths(&[]);
    t.pay(&[0, 1, 2, 3]);
    t.env.ledger().set_timestamp(CLOSE_2);
    t.group.close_assembly();
    assert_eq!(t.group.state().phase, Phase::Drawing(ROUND_B, new_beacon.clone()));
    t.env.ledger().set_timestamp(CLOSE_2 + 40);
    t.group.assemble(&point_b(&t.env));
    assert_eq!(t.group.state().phase, Phase::Finished);
}

// ------------------------------------------------------------------ reentrância

/// Moeda maliciosa: na transferência, tenta pagar de novo a parcela, reentrando no grupo.
#[contract]
struct ReentrantToken;

#[contractimpl]
impl ReentrantToken {
    pub fn set_group(env: Env, group: Address) {
        env.storage().instance().set(&symbol_short!("group"), &group);
    }
    pub fn transfer(env: Env, from: Address, _to: Address, _amount: i128) {
        let group: Address = env.storage().instance().get(&symbol_short!("group")).unwrap();
        GroupClient::new(&env, &group).pay(&from);
    }
}

#[test]
fn reentrancy_is_blocked_by_the_host() {
    // group.pay -> vault.deposit -> token.transfer -> group.pay: o host da Soroban não deixa
    // um contrato ser chamado de novo enquanto está na pilha, e a parcela inteira é desfeita.
    let env = Env::default();
    env.ledger().set_timestamp(START);
    env.mock_all_auths();
    let admin = Address::generate(&env);
    let token = env.register(ReentrantToken, ());
    let vault_id = env.register(vault::WASM, (admin.clone(), token.clone(), CARTA));
    let credit_id = Address::generate(&env);
    let group_id = env.register(Group, (admin.clone(), token.clone(), vault_id.clone(), credit_id.clone(), CARTA, PARCELA, FEE_BPS, RESERVE_BPS, 1u32, 1u32, PERIOD));
    let group = GroupClient::new(&env, &group_id);
    ReentrantTokenClient::new(&env, &token).set_group(&group_id);
    vault::Client::new(&env, &vault_id).set_authorities(&group_id, &credit_id);
    let beacon_id = env.register(beacon::WASM, ());
    group.set_beacon(&beacon_id);
    let ana = Address::generate(&env);
    group.invite(&ana);
    group.join(&ana);
    group.start();
    let r = group.try_pay(&ana);
    assert!(r.is_err(), "{r:?}");
    // A recusa vem da regra de reentrada do host, e não de outro erro.
    let diagnostics: std::vec::Vec<std::string::String> =
        env.host().get_diagnostic_events().unwrap().0.iter().map(|d| std::format!("{d}")).collect();
    assert!(diagnostics.iter().any(|d| d.contains("Contract re-entry is not allowed")), "{diagnostics:?}");
    assert_eq!(group.member(&ana).unwrap().paid, 0);
    assert_eq!(vault::Client::new(&env, &vault_id).buckets().common, 0);
}

// ------------------------------------------------------------------ escala

/// Sorteador de teste que aceita qualquer ponto, só para o teste de escala realizar todas as
/// assembleias de um grupo grande (há só duas rodadas reais nos testes). O custo da
/// conferência BLS de verdade é medido à parte, com o sorteador real, e somado ao do sorteio.
#[contract]
struct AnyBeacon;

#[contractimpl]
impl AnyBeacon {
    pub fn round_at(_env: Env, timestamp: u64) -> u64 {
        (timestamp - GENESIS) / 3 + 1
    }
    pub fn verify(env: Env, round: u64, _point: BytesN<96>) -> BytesN<32> {
        env.crypto().sha256(&soroban_sdk::Bytes::from_array(&env, &round.to_be_bytes())).to_bytes()
    }
}

/// Limites de uma transação na testnet e na mainnet (`stellar network settings`, dezembro de
/// 2026): 400 milhões de instruções, 40 MiB de memória, 400 entradas no footprint, 200
/// gravadas, 16 KiB de eventos. O Env dos testes já recusa uma chamada acima deles; o teste
/// abaixo confere de novo, com o custo do sorteador real somado ao sorteio.
const TX_INSTRUCTIONS: i64 = 400_000_000;
const TX_MEMORY: i64 = 41_943_040;
const TX_ENTRIES: u32 = 400;
const TX_WRITES: u32 = 200;
const TX_EVENTS: u32 = 16_384;

/// O mais pesado de uma operação, entre todas as vezes que ela rodou.
#[derive(Default, Debug, Clone, Copy)]
struct Peak {
    instructions: i64,
    memory: i64,
    entries: u32,
    writes: u32,
    events: u32,
}

impl Peak {
    fn take(&mut self, env: &Env) {
        let r = env.cost_estimate().resources();
        self.instructions = self.instructions.max(r.instructions);
        self.memory = self.memory.max(r.mem_bytes);
        self.entries = self.entries.max(r.disk_read_entries + r.memory_read_entries + r.write_entries);
        self.writes = self.writes.max(r.write_entries);
        self.events = self.events.max(r.contract_events_size_bytes);
    }
}

/// Um grupo inteiro com `n` cotas e `assemblies` assembleias, com o group em WASM: a maioria
/// aprova e faz um upgrade logo depois do início (a contagem de votos com o grupo cheio), todos
/// pagam todas as parcelas, todos os elegíveis dão lance em cada assembleia (o lance antigo
/// volta no novo), os perdedores da penúltima retiram o lance, e no fim cada um resgata a
/// sua parte da sobra. Devolve o pico de cada operação.
fn run_scale(n: u32, assemblies: u32) -> std::collections::BTreeMap<&'static str, Peak> {
    let env = Env::default();
    env.ledger().set_timestamp(START);
    env.cost_estimate().budget().reset_unlimited();
    env.mock_all_auths();
    let admin = Address::generate(&env);
    let brl_id = env.register(brl::WASM, (admin.clone(),));
    let registry_id = env.register(registry::WASM, (admin.clone(),));
    let beacon_id = env.register(AnyBeacon, ());
    let vault_id = env.register(vault::WASM, (admin.clone(), brl_id.clone(), CARTA));
    let credit_id = env.register(credit::WASM, (admin.clone(), vault_id.clone(), registry_id.clone()));
    let group_id = env.register(
        group_v1::WASM,
        (admin.clone(), brl_id.clone(), vault_id.clone(), credit_id.clone(), CARTA, PARCELA, FEE_BPS, RESERVE_BPS, n, assemblies, PERIOD),
    );
    let brl = brl::Client::new(&env, &brl_id);
    let vault = vault::Client::new(&env, &vault_id);
    let group = group_v1::Client::new(&env, &group_id);
    vault.set_authorities(&group_id, &credit_id);
    credit::Client::new(&env, &credit_id).set_group(&group_id);
    group.set_beacon(&beacon_id);
    let people: std::vec::Vec<Address> = (0..n).map(|_| Address::generate(&env)).collect();
    for who in &people {
        brl.mint(who, &(TOTAL * (assemblies as i128 + 2)));
        group.invite(who);
        group.join(who);
    }
    group.start();
    let mut peaks = std::collections::BTreeMap::new();
    let mut take = |op: &'static str, env: &Env| peaks.entry(op).or_insert_with(Peak::default).take(env);
    // Contagem de votos com o grupo cheio: a maioria aprova a v2 para atualizar o grupo, e o
    // upgrade lê a entrada de cada membro para contar os ativos.
    let v2 = env.deployer().upload_contract_wasm(group_v2::WASM);
    for who in people.iter().take(n as usize / 2 + 1) {
        group.approve_code(who, &PURPOSE_UPGRADE, &v2);
        take("approve_code", &env);
    }
    group.upgrade(&v2);
    take("upgrade", &env);
    assert_eq!(group.version(), 2);
    for a in 1..=assemblies {
        for who in &people {
            group.pay(who);
            take("pay", &env);
        }
        if a < assemblies {
            for who in &people {
                if !group.member(who).unwrap().contemplated {
                    group.bid(who, &PARCELA);
                    take("bid", &env);
                }
            }
        }
        env.ledger().set_timestamp(group.state().deadline);
        group.close_assembly();
        take("close_assembly", &env);
        env.ledger().set_timestamp(env.ledger().timestamp() + 40);
        let winners = group.assemble(&point_a(&env));
        take("assemble", &env);
        assert_eq!(winners.len(), n.div_ceil(assemblies).min(n - (a - 1) * n.div_ceil(assemblies)));
    }
    for who in &people {
        if vault.bid_of(who) > 0 {
            group.withdraw_bid(who);
            take("withdraw_bid", &env);
        }
    }
    assert_eq!(vault.buckets().bids, 0);
    env.ledger().set_timestamp(group.state().deadline);
    group.settle();
    take("settle", &env);
    for who in &people {
        group.claim_share(who);
        take("claim_share", &env);
    }
    peaks
}

#[test]
fn largest_allowed_group_fits_the_network_limits() {
    // O sorteador real, medido sozinho com uma rodada real do drand.
    let env = Env::default();
    env.cost_estimate().budget().reset_unlimited();
    let beacon_id = env.register(beacon::WASM, ());
    beacon::Client::new(&env, &beacon_id).verify(&ROUND_A, &point_a(&env));
    let bls = env.cost_estimate().resources();

    let assemblies = MAX_MEMBERS / MAX_SLOTS;
    let peaks = run_scale(MAX_MEMBERS, assemblies);
    for (op, p) in &peaks {
        // `cargo test -- --nocapture` mostra a tabela (registrada em docs/evidencias/escala).
        std::println!("{MAX_MEMBERS} cotas, {assemblies} assembleias, {op}: {p:?}");
    }
    let a = peaks["assemble"];
    std::println!("sorteio com o sorteador real: {} instruções, {} bytes", a.instructions + bls.instructions, a.memory + bls.mem_bytes);
    assert!(a.instructions + bls.instructions <= TX_INSTRUCTIONS);
    assert!(a.memory + bls.mem_bytes <= TX_MEMORY);
    for (op, p) in &peaks {
        assert!(p.instructions <= TX_INSTRUCTIONS && p.memory <= TX_MEMORY, "{op}: {p:?}");
        assert!(p.entries <= TX_ENTRIES && p.writes <= TX_WRITES && p.events <= TX_EVENTS, "{op}: {p:?}");
    }
}
