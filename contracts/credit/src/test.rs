extern crate std;

use crate::{Credit, CreditClient, CreditError, Letter};
use soroban_sdk::testutils::{Address as _, MockAuth, MockAuthInvoke};
use soroban_sdk::{symbol_short, Address, Env, IntoVal};

mod brl {
    soroban_sdk::contractimport!(file = "../../target/wasm32v1-none/release/brl.wasm");
}
mod vault {
    soroban_sdk::contractimport!(file = "../../target/wasm32v1-none/release/vault.wasm");
}
mod registry {
    soroban_sdk::contractimport!(file = "../../target/wasm32v1-none/release/registry.wasm");
}

const CARTA: i128 = 1_000;

struct Ctx {
    env: Env,
    group: Address,
    loja: Address,
    credit: CreditClient<'static>,
    vault: vault::Client<'static>,
    brl: brl::Client<'static>,
}

/// Moeda, cofre, cadastro e carta de verdade (WASM). O "grupo" aqui é uma conta comum; o
/// grupo de verdade, que assina com `authorize_as_current_contract`, é testado no crate dele.
fn setup() -> Ctx {
    let env = Env::default();
    let admin = Address::generate(&env);
    let group = Address::generate(&env);
    let loja = Address::generate(&env);
    let brl_id = env.register(brl::WASM, (admin.clone(),));
    let vault_id = env.register(vault::WASM, (admin.clone(), brl_id.clone(), CARTA));
    let registry_id = env.register(registry::WASM, (admin.clone(),));
    let credit_id = env.register(Credit, (admin.clone(), vault_id.clone(), registry_id.clone()));
    let ctx = Ctx {
        credit: CreditClient::new(&env, &credit_id),
        vault: vault::Client::new(&env, &vault_id),
        brl: brl::Client::new(&env, &brl_id),
        env,
        group,
        loja,
    };
    ctx.env.mock_all_auths_allowing_non_root_auth();
    ctx.vault.set_authorities(&ctx.group, &credit_id);
    ctx.credit.set_group(&ctx.group);
    registry::Client::new(&ctx.env, &registry_id).accredit(&ctx.loja, &symbol_short!("veiculo"));
    // Duas parcelas no fundo comum: 2 cartas cabem.
    for _ in 0..2 {
        let m = Address::generate(&ctx.env);
        ctx.brl.mint(&m, &CARTA);
        ctx.vault.deposit(&m, &CARTA, &0, &0);
    }
    ctx
}

impl Ctx {
    /// Emite a carta do jeito certo: o grupo assina o issue e, dentro dele, o reserve do cofre.
    fn issue(&self, holder: &Address) {
        let reserve = MockAuthInvoke {
            contract: &self.vault.address,
            fn_name: "reserve",
            args: (holder, CARTA).into_val(&self.env),
            sub_invokes: &[],
        };
        self.env.mock_auths(&[MockAuth {
            address: &self.group,
            invoke: &MockAuthInvoke {
                contract: &self.credit.address,
                fn_name: "issue",
                args: (holder, CARTA).into_val(&self.env),
                sub_invokes: &[reserve],
            },
        }]);
        self.credit.issue(holder, &CARTA);
    }
    /// Só `signer` assina o redeem. O pay_seller do cofre não precisa de entrada: quem o
    /// chama é a carta, invocadora direta.
    fn redeem_signed_by(&self, signer: &Address, holder: &Address, store: &Address, amount: i128) -> bool {
        self.env.mock_auths(&[MockAuth {
            address: signer,
            invoke: &MockAuthInvoke { contract: &self.credit.address, fn_name: "redeem", args: (holder, store, amount).into_val(&self.env), sub_invokes: &[] },
        }]);
        self.credit.try_redeem(holder, store, &amount).is_ok()
    }
}

#[test]
fn only_group_issues_freezes_unfreezes_and_cancels() {
    let t = setup();
    let golpe = Address::generate(&t.env);
    let ana = Address::generate(&t.env);
    t.env.mock_auths(&[MockAuth {
        address: &golpe,
        invoke: &MockAuthInvoke { contract: &t.credit.address, fn_name: "issue", args: (&ana, CARTA).into_val(&t.env), sub_invokes: &[] },
    }]);
    assert!(t.credit.try_issue(&ana, &CARTA).is_err());
    assert_eq!(t.credit.letter(&ana), None);
    t.issue(&ana);
    for f in ["freeze", "unfreeze", "cancel"] {
        t.env.mock_auths(&[MockAuth {
            address: &golpe,
            invoke: &MockAuthInvoke { contract: &t.credit.address, fn_name: f, args: (&ana,).into_val(&t.env), sub_invokes: &[] },
        }]);
        let failed = match f {
            "freeze" => t.credit.try_freeze(&ana).is_err(),
            "unfreeze" => t.credit.try_unfreeze(&ana).is_err(),
            _ => t.credit.try_cancel(&ana, &0).is_err(),
        };
        assert!(failed, "{f}");
    }
    assert_eq!(t.credit.letter(&ana).unwrap(), Letter { value: CARTA, spent: 0, frozen: false });
    // Com a carta congelada pelo grupo, o impostor também não a cancela.
    t.env.mock_all_auths();
    t.credit.freeze(&ana);
    t.env.mock_auths(&[MockAuth {
        address: &golpe,
        invoke: &MockAuthInvoke { contract: &t.credit.address, fn_name: "cancel", args: (&ana, 0_i128).into_val(&t.env), sub_invokes: &[] },
    }]);
    assert!(t.credit.try_cancel(&ana, &0).is_err());
    assert_eq!(t.credit.letter(&ana).unwrap(), Letter { value: CARTA, spent: 0, frozen: true });
    assert_eq!(t.vault.buckets().reserved, CARTA);
}

#[test]
fn issue_reserves_only_with_the_group_signature_on_the_reserve() {
    let t = setup();
    let ana = Address::generate(&t.env);
    // O grupo assina só o issue, sem autorizar o reserve que a carta faz no cofre: recusado.
    t.env.mock_auths(&[MockAuth {
        address: &t.group,
        invoke: &MockAuthInvoke { contract: &t.credit.address, fn_name: "issue", args: (&ana, CARTA).into_val(&t.env), sub_invokes: &[] },
    }]);
    assert!(t.credit.try_issue(&ana, &CARTA).is_err());
    assert_eq!(t.vault.buckets().reserved, 0);
    assert_eq!(t.credit.letter(&ana), None);
    // Com o reserve autorizado dentro do issue: emitida e reservada.
    t.issue(&ana);
    assert_eq!(t.credit.letter(&ana), Some(Letter { value: CARTA, spent: 0, frozen: false }));
    assert_eq!(t.vault.buckets().reserved, CARTA);
}

#[test]
fn one_letter_per_member() {
    let t = setup();
    let ana = Address::generate(&t.env);
    t.issue(&ana);
    t.env.mock_all_auths_allowing_non_root_auth();
    assert_eq!(t.credit.try_issue(&ana, &CARTA), Err(Ok(CreditError::AlreadyHasLetter)));
}

#[test]
fn redeem_needs_the_holder_and_an_accredited_store() {
    let t = setup();
    let ana = Address::generate(&t.env);
    let golpe = Address::generate(&t.env);
    t.issue(&ana);
    // Na loja credenciada, para a recusa vir só da assinatura: outro não usa a carta da Ana.
    assert!(!t.redeem_signed_by(&golpe, &ana, &t.loja, 100), "outro não usa a carta da Ana");
    assert_eq!(t.brl.balance(&t.loja), 0);
    t.env.mock_all_auths();
    assert_eq!(t.credit.try_redeem(&ana, &golpe, &100), Err(Ok(CreditError::NotAccredited)));
    assert!(t.redeem_signed_by(&ana, &ana, &t.loja, 100));
    assert_eq!(t.brl.balance(&t.loja), 100);
    assert_eq!(t.credit.letter(&ana).unwrap().spent, 100);
}

#[test]
fn redeem_up_to_the_letter_value() {
    let t = setup();
    let ana = Address::generate(&t.env);
    t.issue(&ana);
    t.env.mock_all_auths();
    t.credit.redeem(&ana, &t.loja, &600);
    assert_eq!(t.credit.try_redeem(&ana, &t.loja, &401), Err(Ok(CreditError::OverLimit)));
    t.credit.redeem(&ana, &t.loja, &400);
    assert_eq!(t.brl.balance(&t.loja), CARTA);
    assert_eq!(t.vault.buckets().reserved, 0);
    assert_eq!(t.credit.try_redeem(&ana, &t.loja, &0), Err(Ok(CreditError::InvalidAmount)));
}

#[test]
fn freezing_keeps_the_reservation_unfreezing_restores_use_and_cancel_releases_the_rest() {
    let t = setup();
    let ana = Address::generate(&t.env);
    t.issue(&ana);
    t.env.mock_all_auths();
    t.credit.redeem(&ana, &t.loja, &300);
    assert_eq!(t.vault.buckets().reserved, CARTA - 300);
    // Usada em parte, a carta ainda congela; os 700 continuam reservados para a Ana.
    t.credit.freeze(&ana);
    assert!(t.credit.letter(&ana).unwrap().frozen);
    assert_eq!(t.vault.buckets().reserved, CARTA - 300);
    assert_eq!(t.credit.try_redeem(&ana, &t.loja, &1), Err(Ok(CreditError::Frozen)));
    t.credit.freeze(&ana); // de novo: nada muda
    // Descongelada, volta a valer sem depender do fundo: o saldo nunca saiu da reserva.
    t.credit.unfreeze(&ana);
    assert!(!t.credit.letter(&ana).unwrap().frozen);
    assert_eq!(t.credit.try_cancel(&ana, &0), Err(Ok(CreditError::NotFrozen)), "só se cancela carta congelada");
    t.credit.redeem(&ana, &t.loja, &200);
    // Congelada de novo e cancelada: dos 500 que restavam, 200 vão para a Ana (o grupo
    // calcula o que ela pôs menos o que gastou) e 300 voltam ao fundo livre. A carta fica sem
    // saldo.
    t.credit.freeze(&ana);
    let free_before = t.vault.available();
    assert_eq!(t.credit.try_cancel(&ana, &-1), Err(Ok(CreditError::InvalidAmount)));
    assert_eq!(t.credit.cancel(&ana, &200), 300);
    assert_eq!(t.brl.balance(&ana), 200);
    assert_eq!(t.vault.available(), free_before + 300);
    assert_eq!(t.vault.buckets().reserved, 0);
    assert_eq!(t.credit.letter(&ana).unwrap(), Letter { value: 700, spent: 700, frozen: true });
    assert_eq!(t.credit.cancel(&ana, &0), 0, "cancelar de novo não libera nada");
    assert_eq!(t.brl.balance(&t.loja), 500);
    // A devolução nunca passa do saldo da carta.
    let bia = Address::generate(&t.env);
    t.issue(&bia);
    t.env.mock_all_auths();
    t.credit.redeem(&bia, &t.loja, &600);
    t.credit.freeze(&bia);
    assert_eq!(t.credit.cancel(&bia, &(10 * CARTA)), 0);
    assert_eq!(t.brl.balance(&bia), CARTA - 600);
    assert_eq!(t.credit.try_freeze(&Address::generate(&t.env)), Err(Ok(CreditError::NoLetter)));
}

#[test]
fn cash_out_pays_the_holder_what_is_left_only_by_the_group() {
    let t = setup();
    let ana = Address::generate(&t.env);
    t.issue(&ana);
    let golpe = Address::generate(&t.env);
    t.env.mock_auths(&[MockAuth {
        address: &golpe,
        invoke: &MockAuthInvoke { contract: &t.credit.address, fn_name: "cash_out", args: (&ana,).into_val(&t.env), sub_invokes: &[] },
    }]);
    assert!(t.credit.try_cash_out(&ana).is_err(), "só o grupo");
    t.env.mock_all_auths();
    t.credit.redeem(&ana, &t.loja, &400);
    assert_eq!(t.credit.cash_out(&ana), CARTA - 400);
    assert_eq!(t.brl.balance(&ana), CARTA - 400);
    assert_eq!(t.vault.buckets().reserved, 0);
    assert_eq!(t.credit.letter(&ana).unwrap(), Letter { value: CARTA, spent: CARTA, frozen: false });
    assert_eq!(t.credit.try_cash_out(&ana), Err(Ok(CreditError::OverLimit)));
    let bia = Address::generate(&t.env);
    t.issue(&bia);
    t.env.mock_all_auths();
    t.credit.freeze(&bia);
    assert_eq!(t.credit.try_cash_out(&bia), Err(Ok(CreditError::Frozen)), "carta congelada não vira dinheiro");
}

#[test]
fn set_group_is_idempotent_set_once_and_only_by_the_admin() {
    let t = setup();
    t.env.mock_all_auths();
    t.credit.set_group(&t.group);
    assert!(t.credit.is_wired(&t.group));
    assert_eq!(t.credit.try_set_group(&Address::generate(&t.env)), Err(Ok(CreditError::AlreadySet)));
    // Numa carta nova, sem ligação: quem não é o admin não liga.
    let golpe = Address::generate(&t.env);
    let fresh = t.env.register(Credit, (Address::generate(&t.env), t.vault.address.clone(), t.vault.address.clone()));
    let c = CreditClient::new(&t.env, &fresh);
    t.env.mock_auths(&[MockAuth {
        address: &golpe,
        invoke: &MockAuthInvoke { contract: &fresh, fn_name: "set_group", args: (&golpe,).into_val(&t.env), sub_invokes: &[] },
    }]);
    assert!(c.try_set_group(&golpe).is_err());
    assert!(!c.is_wired(&golpe));
}
