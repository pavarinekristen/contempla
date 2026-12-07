#![no_std]
//! O grupo de consórcio: adesão, parcelas, assembleias com sorteio e lance, e a assembleia
//! que aprova código novo.

use soroban_sdk::{contract, contracterror, contractimpl, contracttype, Address, Env};

const DAY: u32 = 17_280;
const BUMP: u32 = 120 * DAY;
const THRESHOLD: u32 = BUMP - DAY;

#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq, PartialOrd, Ord)]
#[repr(u32)]
pub enum GroupError {
    AlreadySet = 1,
    NotApproved = 2,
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

#[contract]
pub struct Group;

fn get<V: soroban_sdk::TryFromVal<Env, soroban_sdk::Val>>(env: &Env, key: &DataKey) -> Option<V> {
    env.storage().instance().get(key)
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
        let s = env.storage().instance();
        s.set(&DataKey::Admin, &admin);
        s.set(&DataKey::Token, &token);
        s.set(&DataKey::Vault, &vault);
        s.set(&DataKey::Credit, &credit);
        s.set(&DataKey::Params, &Params { credit_value, installment, fee_bps, reserve_bps, max_members, assemblies, period_secs });
        s.extend_ttl(THRESHOLD, BUMP);
    }

    /// Escolhe o sorteador. Mesmo endereço de novo: nada muda.
    pub fn set_beacon(env: Env, beacon: Address) -> Result<(), GroupError> {
        get::<Address>(&env, &DataKey::Admin).unwrap().require_auth();
        env.storage().instance().extend_ttl(THRESHOLD, BUMP);
        if get::<Address>(&env, &DataKey::Beacon) == Some(beacon.clone()) {
            return Ok(());
        }
        env.storage().instance().set(&DataKey::Beacon, &beacon);
        Ok(())
    }

    /// O grupo está usando exatamente este sorteador?
    pub fn is_beacon(env: Env, beacon: Address) -> bool {
        get::<Address>(&env, &DataKey::Beacon) == Some(beacon)
    }

    pub fn params(env: Env) -> Params {
        get(&env, &DataKey::Params).unwrap()
    }

    pub fn version() -> u32 {
        if cfg!(feature = "v2") {
            2
        } else {
            1
        }
    }
}
