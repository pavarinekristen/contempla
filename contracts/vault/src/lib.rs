#![no_std]
//! Cofre do grupo. Guarda o tBRL em baldes (fundo comum, reserva, taxa e lances) e só
//! move dinheiro por ordem do grupo ou da carta de crédito ligados a ele.

use soroban_sdk::{contract, contracterror, contractimpl, contracttype, Address, Env};

const DAY: u32 = 17_280;
const BUMP: u32 = 120 * DAY;
const THRESHOLD: u32 = BUMP - DAY;

#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq, PartialOrd, Ord)]
#[repr(u32)]
pub enum VaultError {
    AlreadySet = 1,
    NotWired = 2,
    WrongValue = 3,
    InsufficientCommon = 4,
    OverReserved = 5,
    NoBid = 6,
    NegativeAmount = 7,
}

#[contracttype]
#[derive(Clone)]
enum DataKey {
    Admin,
    Token,
    CreditValue,
    Group,
    Credit,
}

#[contract]
pub struct Vault;

fn get<V: soroban_sdk::TryFromVal<Env, soroban_sdk::Val>>(env: &Env, key: &DataKey) -> Option<V> {
    env.storage().instance().get(key)
}

fn admin(env: &Env) -> Address {
    get(env, &DataKey::Admin).unwrap()
}

#[contractimpl]
impl Vault {
    pub fn __constructor(env: Env, admin: Address, token: Address, credit_value: i128) {
        let s = env.storage().instance();
        s.set(&DataKey::Admin, &admin);
        s.set(&DataKey::Token, &token);
        s.set(&DataKey::CreditValue, &credit_value);
        s.extend_ttl(THRESHOLD, BUMP);
    }

    /// Liga o cofre ao grupo e à carta. Uma vez só: repetir com os mesmos endereços não
    /// muda nada (o `ctg wire` chama de novo a cada execução); outros endereços, AlreadySet.
    pub fn set_authorities(env: Env, group: Address, credit: Address) -> Result<(), VaultError> {
        admin(&env).require_auth();
        let s = env.storage().instance();
        s.extend_ttl(THRESHOLD, BUMP);
        match (get::<Address>(&env, &DataKey::Group), get::<Address>(&env, &DataKey::Credit)) {
            (Some(g), Some(c)) if g == group && c == credit => Ok(()),
            (None, None) => {
                s.set(&DataKey::Group, &group);
                s.set(&DataKey::Credit, &credit);
                Ok(())
            }
            _ => Err(VaultError::AlreadySet),
        }
    }

    /// O cofre está ligado exatamente a este grupo e a esta carta?
    pub fn is_wired(env: Env, group: Address, credit: Address) -> bool {
        get::<Address>(&env, &DataKey::Group) == Some(group) && get::<Address>(&env, &DataKey::Credit) == Some(credit)
    }

    pub fn token(env: Env) -> Address {
        get(&env, &DataKey::Token).unwrap()
    }

    pub fn credit_value(env: Env) -> i128 {
        get(&env, &DataKey::CreditValue).unwrap()
    }

    pub fn version() -> u32 {
        1
    }
}
