//! Testes do grupo com os outros cinco contratos de verdade (WASM) e duas rodadas reais do
//! drand quicknet. As autorizações entre contratos (o grupo assinando a reserva que a carta
//! pede ao cofre) rodam sem simulação de assinatura: só as assinaturas de pessoas (membros e
//! admin) são simuladas, e mesmo essas, nos testes de autorização, uma a uma.
extern crate std;

use crate::{Group, GroupClient, GroupError, MemberInfo, Phase, DRAW_DELAY_ROUNDS};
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
    m: [Address; 4], // ana, bruno, carla, davi
    loja: Address,
    brl: brl::Client<'static>,
    beacon: Address,
    vault: vault::Client<'static>,
    credit: credit::Client<'static>,
    group: GroupClient<'static>,
}

/// Grafo completo, ligado como o `ctg wire` liga, com os 4 membros já no grupo.
fn setup() -> Ctx {
    setup_with(|env, args| env.register(Group, args))
}

type Args = (Address, Address, Address, Address, i128, i128, u32, u32, u32, u32, u64);

fn setup_with(register_group: impl FnOnce(&Env, Args) -> Address) -> Ctx {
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
        (admin.clone(), brl_id.clone(), vault_id.clone(), credit_id.clone(), CARTA, PARCELA, FEE_BPS, RESERVE_BPS, 4, 2, PERIOD),
    );
    let t = Ctx {
        brl: brl::Client::new(&env, &brl_id),
        vault: vault::Client::new(&env, &vault_id),
        credit: credit::Client::new(&env, &credit_id),
        group: GroupClient::new(&env, &group_id),
        beacon: beacon_id,
        env,
        m,
        loja,
    };
    t.env.mock_all_auths();
    t.vault.set_authorities(&group_id, &credit_id);
    t.credit.set_group(&group_id);
    t.group.set_beacon(&t.beacon);
    registry::Client::new(&t.env, &registry_id).accredit(&t.loja, &symbol_short!("veiculo"));
    for who in t.m.iter() {
        t.brl.mint(who, &(3 * TOTAL));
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

// ------------------------------------------------------------------ adesão e início

#[test]
fn join_and_start_rules() {
    let t = setup();
    t.as_people();
    let extra = Address::generate(&t.env);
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
    assert_eq!((b.common, b.fee, b.reserve_fund), (PARCELA, PARCELA / 10, PARCELA / 50));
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
    t.bid(1, 300 * 10_000_000);
    t.bid(2, 200 * 10_000_000);
    let before = [t.brl.balance(&t.m[1]), t.brl.balance(&t.m[2])];
    // close_assembly e assemble rodam sem nenhuma assinatura simulada: a reserva no cofre
    // passa porque o grupo a autoriza de verdade (authorize_as_current_contract).
    let winners = t.hold(CLOSE_1, &point_a(&t.env));
    assert_eq!(winners.len(), 2);
    let won = t.contemplated();
    assert_eq!(won.len(), 2);
    // O lance vencedor é o maior entre quem não saiu no sorteio; o outro lance volta.
    let by_bid = if won.contains(&1) && t.info(1).prepaid > 0 { 1 } else { 2 };
    let other = if by_bid == 1 { 2 } else { 1 };
    assert!(won.contains(&by_bid));
    if !won.contains(&other) {
        assert_eq!(t.brl.balance(&t.m[other]), before[other - 1], "lance perdedor devolvido");
    }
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
        assert_eq!(t.group.try_pay(&t.m[unpaid]), Err(Ok(GroupError::Defaulted)));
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
    // Os três lances perdedores voltaram.
    assert_eq!(t.vault.buckets().bids, 0);
}

#[test]
fn no_contemplation_without_funds() {
    // Lei 11.795/2008, art. 23: só contempla se houver recursos. Com 2 das 4 parcelas pagas,
    // o fundo comum cobre uma carta só: o sorteio contempla e o lance, não (volta a quem deu).
    let t = setup();
    t.start();
    t.pay(&[0, 1]);
    t.bid(0, 100 * 10_000_000);
    t.bid(1, 100 * 10_000_000);
    t.hold(CLOSE_1, &point_a(&t.env));
    assert_eq!(t.contemplated().len(), 1);
    assert_eq!(t.vault.available(), 0);
    assert_eq!(t.vault.buckets().bids, 0);
    let loser = if t.info(0).contemplated { 1 } else { 0 };
    assert_eq!(t.brl.balance(&t.m[loser]), 3 * TOTAL - TOTAL, "lance devolvido");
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
fn default_freezes_an_unused_letter() {
    let t = setup();
    t.start();
    t.pay(&[0, 1, 2, 3]);
    t.hold(CLOSE_1, &point_a(&t.env));
    let won = t.contemplated();
    let (quits, keeps) = (won[0], won[1]);
    // Na 2ª assembleia, um contemplado não paga e o outro usa parte da carta e paga.
    t.as_people();
    t.credit.redeem(&t.m[keeps], &t.loja, &(100 * 10_000_000));
    let payers: std::vec::Vec<usize> = (0..4).filter(|&i| i != quits).collect();
    t.pay(&payers);
    t.env.ledger().set_timestamp(CLOSE_2);
    t.group.close_assembly();
    t.group.mark_default(&t.m[quits]);
    assert!(t.credit.letter(&t.m[quits]).unwrap().frozen);
    assert!(t.credit.try_redeem(&t.m[quits], &t.loja, &1).is_err());
    assert_eq!(t.group.try_mark_default(&t.m[keeps]), Err(Ok(GroupError::NotInDefault)));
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
    // Todos compram na loja credenciada; o fundo comum vai inteiro para a loja.
    t.as_people();
    for i in 0..4 {
        t.credit.redeem(&t.m[i], &t.loja, &CARTA);
    }
    assert_eq!(t.brl.balance(&t.loja), 4 * CARTA);
    let b = t.vault.buckets();
    assert_eq!((b.common, b.reserved, b.bids), (0, 0, 0));
    assert_eq!(b.fee + b.reserve_fund, t.brl.balance(&t.vault.address));
}

// ------------------------------------------------------------------ assembleia que aprova código

fn wasm_hash(env: &Env, wasm: &[u8]) -> BytesN<32> {
    env.deployer().upload_contract_wasm(wasm)
}

fn vote(t: &Ctx, who: &[usize], hash: &BytesN<32>) {
    t.as_people();
    for &i in who {
        t.group.approve_code(&t.m[i], hash);
    }
    t.env.set_auths(&[]);
}

#[test]
fn upgrade_needs_the_majority_and_keeps_the_state() {
    let t = setup_with(|env, args| env.register(group_v1::WASM, args));
    t.start();
    t.pay(&[0, 1]);
    let v2 = wasm_hash(&t.env, group_v2::WASM);
    t.as_people();
    assert_eq!(t.group.try_upgrade(&v2), Err(Ok(GroupError::NotApproved)), "sem assembleia, não troca");
    vote(&t, &[0, 1], &v2);
    t.as_people();
    assert_eq!(t.group.try_upgrade(&v2), Err(Ok(GroupError::NotApproved)), "2 de 4 não é maioria");
    vote(&t, &[2], &v2);
    assert!(t.group.is_approved(&v2));
    assert_eq!(t.group.version(), 1);
    t.as_people();
    t.group.upgrade(&v2);
    assert_eq!(t.group.version(), 2);
    // Mesmo endereço, mesmo estado.
    assert_eq!(t.group.members().len(), 4);
    assert_eq!(t.info(0).paid, 1);
    assert_eq!(t.group.state().assembly, 1);
    // Voltar para a v1 também precisa de aprovação.
    let v1 = wasm_hash(&t.env, group_v1::WASM);
    t.as_people();
    assert_eq!(t.group.try_upgrade(&v1), Err(Ok(GroupError::NotApproved)));
    vote(&t, &[0, 1, 2], &v1);
    t.as_people();
    t.group.upgrade(&v1);
    assert_eq!(t.group.version(), 1);
}

#[test]
fn upgrade_to_unapproved_code_is_refused_by_the_contract() {
    // No contrato compilado deste código (o teste seguinte usa os WASM das duas versões).
    let t = setup();
    let v2 = wasm_hash(&t.env, group_v2::WASM);
    vote(&t, &[0, 1], &v2);
    t.as_people();
    assert_eq!(t.group.try_upgrade(&v2), Err(Ok(GroupError::NotApproved)));
    assert_eq!(t.group.version(), 1);
}

#[test]
fn only_the_admin_requests_the_upgrade_even_when_approved() {
    let t = setup();
    let v2 = wasm_hash(&t.env, group_v2::WASM);
    vote(&t, &[0, 1, 2, 3], &v2);
    t.env.mock_auths(&[MockAuth {
        address: &t.m[0],
        invoke: &MockAuthInvoke { contract: &t.group.address, fn_name: "upgrade", args: (&v2,).into_val(&t.env), sub_invokes: &[] },
    }]);
    assert!(t.group.try_upgrade(&v2).is_err());
}

#[test]
fn non_member_repeated_and_revoked_votes_do_not_count() {
    let t = setup();
    let h = wasm_hash(&t.env, group_v2::WASM);
    t.as_people();
    let golpe = Address::generate(&t.env);
    assert_eq!(t.group.try_approve_code(&golpe, &h), Err(Ok(GroupError::NotMember)));
    t.group.approve_code(&t.m[0], &h);
    assert_eq!(t.group.try_approve_code(&t.m[0], &h), Err(Ok(GroupError::AlreadyVoted)));
    t.group.approve_code(&t.m[1], &h);
    t.group.approve_code(&t.m[2], &h);
    assert!(t.group.is_approved(&h));
    t.group.revoke_code(&t.m[2], &h);
    assert!(!t.group.is_approved(&h));
    assert_eq!(t.group.try_revoke_code(&t.m[2], &h), Err(Ok(GroupError::NotVoted)));
    // Voto de membro em outra conta não vale: a Ana não vota pelo Bruno.
    t.env.mock_auths(&[MockAuth {
        address: &t.m[0],
        invoke: &MockAuthInvoke { contract: &t.group.address, fn_name: "approve_code", args: (&t.m[3], &h).into_val(&t.env), sub_invokes: &[] },
    }]);
    assert!(t.group.try_approve_code(&t.m[3], &h).is_err());
}

#[test]
fn defaulted_members_do_not_vote_and_do_not_count() {
    let t = setup();
    t.start();
    t.pay(&[0, 1, 2]);
    t.hold(CLOSE_1, &point_a(&t.env));
    t.group.mark_default(&t.m[3]);
    let h = wasm_hash(&t.env, group_v2::WASM);
    t.as_people();
    assert_eq!(t.group.try_approve_code(&t.m[3], &h), Err(Ok(GroupError::Defaulted)));
    // 2 de 3 ativos: maioria.
    vote(&t, &[0, 1], &h);
    assert!(t.group.is_approved(&h));
}

#[test]
fn set_beacon_needs_an_approved_code_once_there_are_members() {
    let t = setup();
    let new_beacon = t.env.register(beacon_v2::WASM, ());
    t.as_people();
    assert_eq!(t.group.try_set_beacon(&new_beacon), Err(Ok(GroupError::NotApproved)));
    assert!(t.group.is_beacon(&t.beacon));
    // O grupo lê o código do outro contrato e confere com o que a maioria aprovou.
    let h = wasm_hash(&t.env, beacon_v2::WASM);
    vote(&t, &[0, 1, 2], &h);
    t.as_people();
    t.group.set_beacon(&new_beacon);
    assert!(t.group.is_beacon(&new_beacon));
    // Repetir é inofensivo (o wire roda de novo).
    t.group.set_beacon(&new_beacon);
}

#[test]
fn beacon_swap_applies_only_to_future_assemblies() {
    let t = setup();
    t.start();
    t.pay(&[0, 1, 2, 3]);
    t.env.ledger().set_timestamp(CLOSE_1);
    t.group.close_assembly();
    let new_beacon = t.env.register(beacon_v2::WASM, ());
    vote(&t, &[0, 1, 2], &wasm_hash(&t.env, beacon_v2::WASM));
    t.as_people();
    t.group.set_beacon(&new_beacon);
    t.env.set_auths(&[]);
    // A assembleia fechada continua com o sorteador do fechamento.
    assert_eq!(t.group.state().phase, Phase::Drawing(ROUND_A, t.beacon.clone()));
    t.group.assemble(&point_a(&t.env));
    t.pay(&[0, 1, 2, 3]);
    t.env.ledger().set_timestamp(CLOSE_2);
    t.group.close_assembly();
    assert_eq!(t.group.state().phase, Phase::Drawing(ROUND_B, new_beacon));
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
    group.join(&ana);
    group.start();
    let r = group.try_pay(&ana);
    assert!(r.is_err(), "{r:?}");
    assert_eq!(group.member(&ana).unwrap().paid, 0);
    assert_eq!(vault::Client::new(&env, &vault_id).buckets().common, 0);
}
