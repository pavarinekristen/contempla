#![no_std]
//! Carta de crédito do consórcio: não transferível, só vale em loja credenciada e é paga
//! pelo cofre do grupo.

use soroban_sdk::{contract, contracterror, contractimpl, contracttype, Address, Env};

const DAY: u32 = 17_280;
const BUMP: u32 = 120 * DAY;
const THRESHOLD: u32 = BUMP - DAY;

#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq, PartialOrd, Ord)]
#[repr(u32)]
pub enum CreditError {
    AlreadySet = 1,
    NotWired = 2,
    AlreadyHasLetter = 3,
    NoLetter = 4,
    Frozen = 5,
    NotAccredited = 6,
    OverLimit = 7,
    LetterInUse = 8,
    NegativeAmount = 9,
}

#[contracttype]
#[derive(Clone)]
enum DataKey {
    Admin,
    Vault,
    Registry,
    Group,
}

#[contract]
pub struct Credit;

fn get<V: soroban_sdk::TryFromVal<Env, soroban_sdk::Val>>(env: &Env, key: &DataKey) -> Option<V> {
    env.storage().instance().get(key)
}

#[contractimpl]
impl Credit {
    pub fn __constructor(env: Env, admin: Address, vault: Address, registry: Address) {
        let s = env.storage().instance();
        s.set(&DataKey::Admin, &admin);
        s.set(&DataKey::Vault, &vault);
        s.set(&DataKey::Registry, &registry);
        s.extend_ttl(THRESHOLD, BUMP);
    }

    /// Liga a carta ao grupo que pode emiti-la. Mesmo grupo de novo: nada muda.
    pub fn set_group(env: Env, group: Address) -> Result<(), CreditError> {
        get::<Address>(&env, &DataKey::Admin).unwrap().require_auth();
        env.storage().instance().extend_ttl(THRESHOLD, BUMP);
        match get::<Address>(&env, &DataKey::Group) {
            Some(g) if g == group => Ok(()),
            None => {
                env.storage().instance().set(&DataKey::Group, &group);
                Ok(())
            }
            Some(_) => Err(CreditError::AlreadySet),
        }
    }

    pub fn is_wired(env: Env, group: Address) -> bool {
        get::<Address>(&env, &DataKey::Group) == Some(group)
    }

    pub fn version() -> u32 {
        1
    }
}
