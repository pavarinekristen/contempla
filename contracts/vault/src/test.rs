extern crate std;

use crate::{Buckets, Vault, VaultClient, VaultError};
use soroban_sdk::testutils::{Address as _, MockAuth, MockAuthInvoke};
use soroban_sdk::{Address, Env, IntoVal, Val, Vec};

mod brl {
    soroban_sdk::contractimport!(file = "../../target/wasm32v1-none/release/brl.wasm");
}

const CARTA: i128 = 1_000;

struct Ctx {
    env: Env,
    admin: Address,
    group: Address,
    credit: Address,
    vault: VaultClient<'static>,
    brl: brl::Client<'static>,
}

/// Cofre ligado a um "grupo" e a uma "carta" que aqui são contas comuns: os testes de
/// ponta a ponta, com os contratos de verdade, ficam no crate do grupo.
fn setup() -> Ctx {
    let env = Env::default();
    let admin = Address::generate(&env);
    let group = Address::generate(&env);
    let credit = Address::generate(&env);
    let brl_id = env.register(brl::WASM, (admin.clone(),));
    let id = env.register(Vault, (admin.clone(), brl_id.clone(), CARTA));
    let vault = VaultClient::new(&env, &id);
    let brl = brl::Client::new(&env, &brl_id);
    env.mock_all_auths();
    vault.set_authorities(&group, &credit);
    Ctx { env, admin, group, credit, vault, brl }
}

impl Ctx {
    /// Só `who` assina a chamada `fn_name(args)` no cofre.
    fn only(&self, who: &Address, fn_name: &str, args: Vec<Val>) {
        self.env.mock_auths(&[MockAuth {
            address: who,
            invoke: &MockAuthInvoke { contract: &self.vault.address, fn_name, args, sub_invokes: &[] },
        }]);
    }
    /// Membro com saldo que deposita `common` no fundo comum (preparação, sem conferir assinaturas).
    fn member_deposits(&self, common: i128) -> Address {
        let m = Address::generate(&self.env);
        self.env.mock_all_auths_allowing_non_root_auth();
        self.brl.mint(&m, &(common + 100));
        self.vault.deposit(&m, &common, &20, &10);
        m
    }
    fn bid(&self, amount: i128) -> Address {
        let m = Address::generate(&self.env);
        self.env.mock_all_auths_allowing_non_root_auth();
        self.brl.mint(&m, &amount);
        self.vault.escrow_bid(&m, &amount);
        m
    }
}

#[test]
fn impostor_cannot_deposit_escrow_or_move_bids() {
    let t = setup();
    let golpe = Address::generate(&t.env);
    let m = t.bid(50);
    // O impostor tem saldo e assina a própria transferência: só a checagem do grupo o barra.
    t.env.mock_all_auths();
    t.brl.mint(&golpe, &100);
    for f in ["deposit", "escrow_bid"] {
        // A assinatura do impostor cobre a transferência do tBRL dele para o cofre (uma
        // autorização para a chamada interna), mas não a do grupo, que o cofre exige.
        t.env.mock_auths(&[MockAuth {
            address: &golpe,
            invoke: &MockAuthInvoke { contract: &t.brl.address, fn_name: "transfer", args: (&golpe, &t.vault.address, 1_i128).into_val(&t.env), sub_invokes: &[] },
        }]);
        let failed = if f == "deposit" { t.vault.try_deposit(&golpe, &1, &0, &0).is_err() } else { t.vault.try_escrow_bid(&golpe, &1).is_err() };
        assert!(failed, "{f}");
    }
    assert_eq!(t.brl.balance(&golpe), 100);
    t.only(&golpe, "refund_bid", (&m,).into_val(&t.env));
    assert!(t.vault.try_refund_bid(&m).is_err());
    t.only(&golpe, "commit_bid", (&m,).into_val(&t.env));
    assert!(t.vault.try_commit_bid(&m).is_err());
    assert_eq!(t.vault.bid_of(&m), 50);
    assert_eq!(t.vault.buckets().bids, 50);
}

#[test]
fn set_authorities_is_idempotent_and_set_once() {
    let t = setup();
    // Mesmos endereços de novo: nada muda (o `ctg wire` roda os passos a cada execução).
    t.vault.set_authorities(&t.group, &t.credit);
    assert!(t.vault.is_wired(&t.group, &t.credit));
    let other = Address::generate(&t.env);
    assert_eq!(t.vault.try_set_authorities(&other, &t.credit), Err(Ok(VaultError::AlreadySet)));
    assert_eq!(t.vault.try_set_authorities(&t.group, &other), Err(Ok(VaultError::AlreadySet)));
    // Só o admin liga.
    let fresh = Address::generate(&t.env);
    let id = t.env.register(Vault, (t.admin.clone(), t.brl.address.clone(), CARTA));
    let v2 = VaultClient::new(&t.env, &id);
    t.env.mock_auths(&[MockAuth {
        address: &fresh,
        invoke: &MockAuthInvoke { contract: &id, fn_name: "set_authorities", args: (&t.group, &t.credit).into_val(&t.env), sub_invokes: &[] },
    }]);
    assert!(v2.try_set_authorities(&t.group, &t.credit).is_err());
    assert!(!v2.is_wired(&t.group, &t.credit));
}

#[test]
fn unwired_vault_refuses_everything() {
    let t = setup();
    let id = t.env.register(Vault, (t.admin.clone(), t.brl.address.clone(), CARTA));
    let v = VaultClient::new(&t.env, &id);
    t.env.mock_all_auths_allowing_non_root_auth();
    let m = Address::generate(&t.env);
    assert_eq!(v.try_deposit(&m, &1, &0, &0), Err(Ok(VaultError::NotWired)));
    assert_eq!(v.try_reserve(&m, &CARTA), Err(Ok(VaultError::NotWired)));
}

#[test]
fn reserve_needs_both_credit_and_group() {
    let t = setup();
    t.member_deposits(CARTA);
    let holder = Address::generate(&t.env);
    let inv = MockAuthInvoke {
        contract: &t.vault.address,
        fn_name: "reserve",
        args: (&holder, CARTA).into_val(&t.env),
        sub_invokes: &[],
    };
    t.env.mock_auths(&[MockAuth { address: &t.credit, invoke: &inv }]);
    assert!(t.vault.try_reserve(&holder, &CARTA).is_err(), "só a carta não basta");
    t.env.mock_auths(&[MockAuth { address: &t.group, invoke: &inv }]);
    assert!(t.vault.try_reserve(&holder, &CARTA).is_err(), "só o grupo não basta");
    assert_eq!(t.vault.buckets().reserved, 0);
    t.env.mock_auths(&[MockAuth { address: &t.credit, invoke: &inv }, MockAuth { address: &t.group, invoke: &inv }]);
    t.vault.reserve(&holder, &CARTA);
    assert_eq!(t.vault.buckets().reserved, CARTA);
}

#[test]
fn reserve_is_exactly_the_credit_value_and_fits_the_common_fund() {
    let t = setup();
    t.member_deposits(CARTA + 500);
    t.env.mock_all_auths();
    let h = Address::generate(&t.env);
    assert_eq!(t.vault.try_reserve(&h, &(CARTA + 1)), Err(Ok(VaultError::WrongValue)));
    assert_eq!(t.vault.try_reserve(&h, &(CARTA - 1)), Err(Ok(VaultError::WrongValue)));
    assert_eq!(t.vault.try_reserve(&h, &0), Err(Ok(VaultError::WrongValue)));
    t.vault.reserve(&h, &CARTA);
    // Sobram 500 livres: uma segunda carta não cabe (Lei 11.795/2008, art. 23).
    assert_eq!(t.vault.available(), 500);
    assert_eq!(t.vault.try_reserve(&h, &CARTA), Err(Ok(VaultError::InsufficientCommon)));
    // Lances em custódia não contam como fundo comum.
    t.bid(600);
    t.env.mock_all_auths();
    assert_eq!(t.vault.try_reserve(&h, &CARTA), Err(Ok(VaultError::InsufficientCommon)));
    assert_eq!(t.vault.available(), 500);
}

#[test]
fn release_only_by_credit_and_up_to_reserved() {
    let t = setup();
    t.member_deposits(CARTA);
    t.env.mock_all_auths();
    let h = Address::generate(&t.env);
    t.vault.reserve(&h, &CARTA);
    t.only(&t.group, "release", (&h, 400_i128).into_val(&t.env));
    assert!(t.vault.try_release(&h, &400).is_err(), "o grupo não libera reserva");
    t.only(&t.credit, "release", (&h, CARTA + 1).into_val(&t.env));
    assert_eq!(t.vault.try_release(&h, &(CARTA + 1)), Err(Ok(VaultError::OverReserved)));
    t.only(&t.credit, "release", (&h, 400_i128).into_val(&t.env));
    t.vault.release(&h, &400);
    let b = t.vault.buckets();
    assert_eq!((b.common, b.reserved), (CARTA, CARTA - 400));
    assert_eq!(t.vault.available(), 400);
}

#[test]
fn settle_to_only_by_group_reserve_fund_first_never_the_reserved_or_the_fee() {
    let t = setup();
    t.member_deposits(CARTA + 400); // 1.400 de fundo comum, 20 de reserva, 10 de taxa
    t.env.mock_all_auths();
    let h = Address::generate(&t.env);
    t.vault.reserve(&h, &CARTA);
    assert_eq!(t.vault.settleable(), 20 + 400);
    let m = Address::generate(&t.env);
    t.only(&t.credit, "settle_to", (&m, 10_i128).into_val(&t.env));
    assert!(t.vault.try_settle_to(&m, &10).is_err(), "a carta não faz o acerto");
    t.only(&t.group, "settle_to", (&m, 421_i128).into_val(&t.env));
    assert_eq!(t.vault.try_settle_to(&m, &421), Err(Ok(VaultError::InsufficientCommon)));
    t.only(&t.group, "settle_to", (&m, 50_i128).into_val(&t.env));
    t.vault.settle_to(&m, &50);
    assert_eq!(t.brl.balance(&m), 50);
    let b = t.vault.buckets();
    // 20 do fundo de reserva primeiro, 30 do fundo comum livre; reservado e taxa intactos.
    assert_eq!((b.reserve_fund, b.common, b.reserved, b.fee), (0, CARTA + 400 - 30, CARTA, 10));
}

#[test]
fn pay_seller_only_by_credit_and_up_to_reserved() {
    let t = setup();
    t.member_deposits(CARTA);
    t.env.mock_all_auths();
    t.vault.reserve(&Address::generate(&t.env), &CARTA);
    let loja = Address::generate(&t.env);
    t.only(&t.group, "pay_seller", (&loja, 100_i128).into_val(&t.env));
    assert!(t.vault.try_pay_seller(&loja, &100).is_err(), "o grupo não paga loja");
    t.only(&t.credit, "pay_seller", (&loja, CARTA + 1).into_val(&t.env));
    assert_eq!(t.vault.try_pay_seller(&loja, &(CARTA + 1)), Err(Ok(VaultError::OverReserved)));
    t.only(&t.credit, "pay_seller", (&loja, 600_i128).into_val(&t.env));
    t.vault.pay_seller(&loja, &600);
    assert_eq!(t.brl.balance(&loja), 600);
    let b = t.vault.buckets();
    assert_eq!((b.common, b.reserved), (400, 400));
}

#[test]
fn bids_go_back_only_to_the_bidder_or_into_the_common_fund() {
    let t = setup();
    let ana = t.bid(300);
    let bruno = t.bid(200);
    t.env.mock_all_auths();
    assert_eq!(t.vault.refund_bid(&ana), 300);
    assert_eq!(t.brl.balance(&ana), 300);
    assert_eq!(t.vault.try_refund_bid(&ana), Err(Ok(VaultError::NoBid)));
    assert_eq!(t.vault.commit_bid(&bruno), 200);
    assert_eq!(t.brl.balance(&bruno), 0);
    let b = t.vault.buckets();
    assert_eq!((b.bids, b.common), (0, 200));
}

#[test]
fn fees_only_by_admin_and_only_the_fee_bucket() {
    let t = setup();
    t.member_deposits(CARTA); // 1.000 de fundo comum, 20 de reserva, 10 de taxa
    let to = Address::generate(&t.env);
    t.only(&t.group, "withdraw_fees", (&to,).into_val(&t.env));
    assert!(t.vault.try_withdraw_fees(&to).is_err());
    t.only(&t.admin, "withdraw_fees", (&to,).into_val(&t.env));
    assert_eq!(t.vault.withdraw_fees(&to), 10);
    assert_eq!(t.brl.balance(&to), 10);
    let b = t.vault.buckets();
    assert_eq!((b.common, b.reserve_fund, b.fee), (CARTA, 20, 0));
}

#[test]
fn negative_or_zero_amounts_are_refused() {
    let t = setup();
    t.env.mock_all_auths_allowing_non_root_auth();
    let m = Address::generate(&t.env);
    assert_eq!(t.vault.try_deposit(&m, &-1, &0, &0), Err(Ok(VaultError::InvalidAmount)));
    assert_eq!(t.vault.try_escrow_bid(&m, &0), Err(Ok(VaultError::InvalidAmount)));
    assert_eq!(t.vault.try_pay_seller(&m, &0), Err(Ok(VaultError::InvalidAmount)));
}

#[test]
fn buckets_always_match_the_balance_and_donations_stay_out() {
    let t = setup();
    let check = |donated: i128| {
        let b: Buckets = t.vault.buckets();
        // `reserved` é parte do fundo comum, não dinheiro a mais.
        assert_eq!(b.common + b.reserve_fund + b.fee + b.bids, t.brl.balance(&t.vault.address) - donated);
        assert!(b.reserved <= b.common);
    };
    t.member_deposits(CARTA);
    check(0);
    let ana = t.bid(300);
    check(0);
    // Alguém manda tBRL direto para o endereço do cofre: nenhum balde muda.
    let doador = Address::generate(&t.env);
    t.env.mock_all_auths();
    t.brl.mint(&doador, &77);
    t.brl.transfer(&doador, &t.vault.address, &77);
    check(77);
    t.vault.commit_bid(&ana);
    t.vault.reserve(&ana, &CARTA);
    check(77);
    t.vault.pay_seller(&Address::generate(&t.env), &CARTA);
    check(77);
    t.vault.withdraw_fees(&t.admin);
    check(77);
}
