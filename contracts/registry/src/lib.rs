#![no_std]
//! Cadastro de lojas credenciadas. A carta de crédito só paga loja que está aqui.

use soroban_sdk::{contract, contractevent, contractimpl, contracttype, Address, Env, Symbol};

const DAY: u32 = 17_280;
const BUMP: u32 = 120 * DAY;
const THRESHOLD: u32 = BUMP - DAY;

#[contracttype]
enum DataKey {
    Admin,
    Store(Address),
}

#[contractevent(data_format = "single-value")]
pub struct Accredited {
    #[topic]
    pub store: Address,
    pub category: Symbol,
}

#[contractevent]
pub struct Revoked {
    #[topic]
    pub store: Address,
}

#[contract]
pub struct Registry;

fn admin(env: &Env) -> Address {
    env.storage().instance().extend_ttl(THRESHOLD, BUMP);
    env.storage().instance().get(&DataKey::Admin).unwrap()
}

#[contractimpl]
impl Registry {
    pub fn __constructor(env: Env, admin: Address) {
        env.storage().instance().set(&DataKey::Admin, &admin);
        env.storage().instance().extend_ttl(THRESHOLD, BUMP);
    }

    /// Credencia a loja numa categoria (ou troca a categoria). Repetir não muda nada.
    pub fn accredit(env: Env, store: Address, category: Symbol) {
        admin(&env).require_auth();
        let key = DataKey::Store(store.clone());
        env.storage().persistent().set(&key, &category);
        env.storage().persistent().extend_ttl(&key, THRESHOLD, BUMP);
        Accredited { store, category }.publish(&env);
    }

    pub fn revoke(env: Env, store: Address) {
        admin(&env).require_auth();
        env.storage().persistent().remove(&DataKey::Store(store.clone()));
        Revoked { store }.publish(&env);
    }

    /// A loja está credenciada? Cada consulta (a carta consulta a cada compra) estende o prazo
    /// de vida do cadastro e da loja, para não serem arquivados enquanto estão em uso.
    pub fn is_accredited(env: Env, store: Address) -> bool {
        let key = DataKey::Store(store);
        let has = env.storage().persistent().has(&key);
        if has {
            env.storage().persistent().extend_ttl(&key, THRESHOLD, BUMP);
        }
        env.storage().instance().extend_ttl(THRESHOLD, BUMP);
        has
    }

    pub fn category_of(env: Env, store: Address) -> Option<Symbol> {
        env.storage().persistent().get(&DataKey::Store(store))
    }

    pub fn admin(env: Env) -> Address {
        admin(&env)
    }
}

#[cfg(test)]
mod test;
