extern crate std;

use crate::{Registry, RegistryClient};
use soroban_sdk::testutils::{Address as _, MockAuth, MockAuthInvoke};
use soroban_sdk::{symbol_short, Address, Env, IntoVal};

#[test]
fn only_admin_accredits_and_revokes() {
    let env = Env::default();
    let admin = Address::generate(&env);
    let intruder = Address::generate(&env);
    let store = Address::generate(&env);
    let id = env.register(Registry, (admin.clone(),));
    let registry = RegistryClient::new(&env, &id);
    let cat = symbol_short!("veiculo");

    env.mock_auths(&[MockAuth {
        address: &intruder,
        invoke: &MockAuthInvoke { contract: &id, fn_name: "accredit", args: (&store, &cat).into_val(&env), sub_invokes: &[] },
    }]);
    assert!(registry.try_accredit(&store, &cat).is_err());
    assert!(!registry.is_accredited(&store));

    env.mock_auths(&[MockAuth {
        address: &admin,
        invoke: &MockAuthInvoke { contract: &id, fn_name: "accredit", args: (&store, &cat).into_val(&env), sub_invokes: &[] },
    }]);
    registry.accredit(&store, &cat);
    assert!(registry.is_accredited(&store));
    assert_eq!(registry.category_of(&store), Some(cat));

    env.mock_auths(&[MockAuth {
        address: &intruder,
        invoke: &MockAuthInvoke { contract: &id, fn_name: "revoke", args: (&store,).into_val(&env), sub_invokes: &[] },
    }]);
    assert!(registry.try_revoke(&store).is_err());
    assert!(registry.is_accredited(&store));
}

#[test]
fn revoked_store_is_not_accredited_and_accredit_is_repeatable() {
    let env = Env::default();
    env.mock_all_auths();
    let admin = Address::generate(&env);
    let store = Address::generate(&env);
    let registry = RegistryClient::new(&env, &env.register(Registry, (admin,)));
    registry.accredit(&store, &symbol_short!("veiculo"));
    registry.accredit(&store, &symbol_short!("veiculo"));
    assert!(registry.is_accredited(&store));
    registry.revoke(&store);
    assert!(!registry.is_accredited(&store));
    assert_eq!(registry.category_of(&store), None);
}

#[test]
fn a_revoked_store_does_not_come_back_by_a_repeated_accredit() {
    // O `ctg wire` credencia a loja da demonstração a cada execução; um descredenciamento não
    // pode ser desfeito sem querer por ele. Só `reinstate`, de propósito.
    let env = Env::default();
    env.mock_all_auths();
    let admin = Address::generate(&env);
    let id = env.register(crate::Registry, (admin.clone(),));
    let r = crate::RegistryClient::new(&env, &id);
    let loja = Address::generate(&env);
    r.accredit(&loja, &soroban_sdk::symbol_short!("veiculo"));
    r.accredit(&loja, &soroban_sdk::symbol_short!("veiculo"));
    assert!(r.is_accredited(&loja));
    r.revoke(&loja);
    assert!(!r.is_accredited(&loja));
    assert_eq!(r.try_accredit(&loja, &soroban_sdk::symbol_short!("veiculo")), Err(Ok(crate::RegistryError::Revoked)));
    assert!(!r.is_accredited(&loja));
    r.reinstate(&loja, &soroban_sdk::symbol_short!("veiculo"));
    assert!(r.is_accredited(&loja));
    r.accredit(&loja, &soroban_sdk::symbol_short!("veiculo"));
}
