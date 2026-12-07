#![cfg(test)]
extern crate std;

use crate::{Token, TokenClient};
use soroban_sdk::testutils::{Address as _, MockAuth, MockAuthInvoke};
use soroban_sdk::{Address, Env, IntoVal, String};

fn setup() -> (Env, Address, TokenClient<'static>) {
    let env = Env::default();
    let admin = Address::generate(&env);
    let id = env.register(Token, (admin.clone(),));
    let client = TokenClient::new(&env, &id);
    (env, admin, client)
}

#[test]
fn name_symbol_and_decimals_are_fixed() {
    let (env, _, token) = setup();
    assert_eq!(token.name(), String::from_str(&env, "Real de Teste"));
    assert_eq!(token.symbol(), String::from_str(&env, "tBRL"));
    assert_eq!(token.decimals(), 7);
}

#[test]
fn only_admin_mints() {
    let (env, admin, token) = setup();
    let user = Address::generate(&env);
    let intruder = Address::generate(&env);
    // Assinado por outra conta: o host recusa.
    env.mock_auths(&[MockAuth {
        address: &intruder,
        invoke: &MockAuthInvoke { contract: &token.address, fn_name: "mint", args: (&user, 10_i128).into_val(&env), sub_invokes: &[] },
    }]);
    assert!(token.try_mint(&user, &10).is_err());
    assert_eq!(token.balance(&user), 0);
    // Assinado pelo admin: passa.
    env.mock_auths(&[MockAuth {
        address: &admin,
        invoke: &MockAuthInvoke { contract: &token.address, fn_name: "mint", args: (&user, 10_i128).into_val(&env), sub_invokes: &[] },
    }]);
    token.mint(&user, &10);
    assert_eq!(token.balance(&user), 10);
}

#[test]
fn transfer_needs_the_sender_signature() {
    let (env, _, token) = setup();
    let from = Address::generate(&env);
    let to = Address::generate(&env);
    env.mock_all_auths();
    token.mint(&from, &100);
    // Só o destinatário assina: recusado.
    env.mock_auths(&[MockAuth {
        address: &to,
        invoke: &MockAuthInvoke { contract: &token.address, fn_name: "transfer", args: (&from, &to, 40_i128).into_val(&env), sub_invokes: &[] },
    }]);
    assert!(token.try_transfer(&from, &to, &40).is_err());
    env.mock_auths(&[MockAuth {
        address: &from,
        invoke: &MockAuthInvoke { contract: &token.address, fn_name: "transfer", args: (&from, &to, 40_i128).into_val(&env), sub_invokes: &[] },
    }]);
    token.transfer(&from, &to, &40);
    assert_eq!((token.balance(&from), token.balance(&to)), (60, 40));
}

#[test]
#[should_panic(expected = "insufficient balance")]
fn cannot_spend_more_than_the_balance() {
    let (env, _, token) = setup();
    let from = Address::generate(&env);
    let to = Address::generate(&env);
    env.mock_all_auths();
    token.mint(&from, &5);
    token.transfer(&from, &to, &6);
}
