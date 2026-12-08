#![no_std]
//! Carta de crédito do consórcio. O grupo emite uma carta para cada membro contemplado; o
//! valor fica reservado no cofre no mesmo instante. A carta não se transfere (não há função
//! para isso), só o titular a usa, e só numa loja credenciada no cadastro: aí o cofre paga a
//! loja direto. Se o titular ficar inadimplente, o grupo congela a carta, mesmo que já tenha
//! sido usada em parte, e o que restava reservado volta ao fundo comum livre; se ele
//! regularizar, o grupo a descongela e o saldo é reservado de novo.

use soroban_sdk::{contract, contractclient, contracterror, contractevent, contractimpl, contracttype, Address, Env};

const DAY: u32 = 17_280;
const BUMP: u32 = 120 * DAY;
const THRESHOLD: u32 = BUMP - DAY;

#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq, PartialOrd, Ord)]
#[repr(u32)]
pub enum CreditError {
    /// A carta já está ligada a outro grupo.
    AlreadySet = 1,
    /// Falta ligar a carta ao grupo (o `ctg wire`).
    NotWired = 2,
    /// Cada membro recebe uma carta só.
    AlreadyHasLetter = 3,
    NoLetter = 4,
    Frozen = 5,
    /// A loja não está no cadastro de lojas credenciadas.
    NotAccredited = 6,
    /// Mais do que resta na carta.
    OverLimit = 7,
    InvalidAmount = 9,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Letter {
    pub value: i128,
    pub spent: i128,
    pub frozen: bool,
}

#[contracttype]
#[derive(Clone)]
enum DataKey {
    Admin,
    Vault,
    Registry,
    Group,
    Letter(Address),
}

/// O que a carta usa do cofre.
#[contractclient(name = "VaultClient")]
pub trait VaultInterface {
    fn reserve(env: Env, holder: Address, amount: i128);
    fn release(env: Env, holder: Address, amount: i128);
    fn pay_seller(env: Env, store: Address, amount: i128);
}

/// O que a carta usa do cadastro de lojas.
#[contractclient(name = "RegistryClient")]
pub trait RegistryInterface {
    fn is_accredited(env: Env, store: Address) -> bool;
}

#[contractevent]
pub struct Issued {
    #[topic]
    pub holder: Address,
    pub value: i128,
}

#[contractevent]
pub struct Redeemed {
    #[topic]
    pub holder: Address,
    #[topic]
    pub store: Address,
    pub amount: i128,
}

#[contractevent]
pub struct FrozenChanged {
    #[topic]
    pub holder: Address,
    pub frozen: bool,
}

#[contract]
pub struct Credit;

fn get<V: soroban_sdk::TryFromVal<Env, soroban_sdk::Val>>(env: &Env, key: &DataKey) -> Option<V> {
    env.storage().instance().extend_ttl(THRESHOLD, BUMP);
    env.storage().instance().get(key)
}

fn group(env: &Env) -> Result<Address, CreditError> {
    get(env, &DataKey::Group).ok_or(CreditError::NotWired)
}

fn letter(env: &Env, holder: &Address) -> Option<Letter> {
    env.storage().persistent().get(&DataKey::Letter(holder.clone()))
}

fn save(env: &Env, holder: &Address, l: &Letter) {
    let key = DataKey::Letter(holder.clone());
    env.storage().persistent().set(&key, l);
    env.storage().persistent().extend_ttl(&key, THRESHOLD, BUMP);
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
        match get::<Address>(&env, &DataKey::Group) {
            Some(g) if g == group => Ok(()),
            None => {
                env.storage().instance().set(&DataKey::Group, &group);
                Ok(())
            }
            Some(_) => Err(CreditError::AlreadySet),
        }
    }

    /// Emite a carta do contemplado e reserva o valor no cofre. Só o grupo chama, e o
    /// cofre também exige a assinatura do grupo para reservar: o grupo a dá antes de chamar
    /// esta função (`authorize_as_current_contract`).
    pub fn issue(env: Env, holder: Address, value: i128) -> Result<(), CreditError> {
        group(&env)?.require_auth();
        if value <= 0 {
            return Err(CreditError::InvalidAmount);
        }
        if letter(&env, &holder).is_some() {
            return Err(CreditError::AlreadyHasLetter);
        }
        save(&env, &holder, &Letter { value, spent: 0, frozen: false });
        VaultClient::new(&env, &get(&env, &DataKey::Vault).unwrap()).reserve(&holder, &value);
        Issued { holder, value }.publish(&env);
        Ok(())
    }

    /// Congela a carta (titular inadimplente), mesmo usada em parte. O que restava reservado
    /// volta ao fundo comum livre do cofre. Só o grupo. Congelar de novo não muda nada.
    pub fn freeze(env: Env, holder: Address) -> Result<(), CreditError> {
        group(&env)?.require_auth();
        let mut l = letter(&env, &holder).ok_or(CreditError::NoLetter)?;
        if l.frozen {
            return Ok(());
        }
        l.frozen = true;
        save(&env, &holder, &l);
        let remaining = l.value - l.spent;
        if remaining > 0 {
            VaultClient::new(&env, &get(&env, &DataKey::Vault).unwrap()).release(&holder, &remaining);
        }
        FrozenChanged { holder, frozen: true }.publish(&env);
        Ok(())
    }

    /// Descongela a carta (titular regularizado) e reserva de novo o que resta dela no cofre,
    /// o que exige a assinatura do grupo também na reserva (`authorize_as_current_contract`).
    /// Se o fundo comum livre não cobrir o saldo, o cofre recusa e a carta continua congelada.
    pub fn unfreeze(env: Env, holder: Address) -> Result<(), CreditError> {
        group(&env)?.require_auth();
        let mut l = letter(&env, &holder).ok_or(CreditError::NoLetter)?;
        if !l.frozen {
            return Ok(());
        }
        l.frozen = false;
        save(&env, &holder, &l);
        let remaining = l.value - l.spent;
        if remaining > 0 {
            VaultClient::new(&env, &get(&env, &DataKey::Vault).unwrap()).reserve(&holder, &remaining);
        }
        FrozenChanged { holder, frozen: false }.publish(&env);
        Ok(())
    }

    /// O titular compra numa loja credenciada; o cofre paga a loja. Pode usar a carta em
    /// partes, até o valor dela.
    pub fn redeem(env: Env, holder: Address, store: Address, amount: i128) -> Result<(), CreditError> {
        holder.require_auth();
        if amount <= 0 {
            return Err(CreditError::InvalidAmount);
        }
        let mut l = letter(&env, &holder).ok_or(CreditError::NoLetter)?;
        if l.frozen {
            return Err(CreditError::Frozen);
        }
        let registry: Address = get(&env, &DataKey::Registry).unwrap();
        if !RegistryClient::new(&env, &registry).is_accredited(&store) {
            return Err(CreditError::NotAccredited);
        }
        if amount > l.value - l.spent {
            return Err(CreditError::OverLimit);
        }
        l.spent += amount;
        save(&env, &holder, &l);
        VaultClient::new(&env, &get(&env, &DataKey::Vault).unwrap()).pay_seller(&store, &amount);
        Redeemed { holder, store, amount }.publish(&env);
        Ok(())
    }

    pub fn letter(env: Env, holder: Address) -> Option<Letter> {
        letter(&env, &holder)
    }

    pub fn is_wired(env: Env, group: Address) -> bool {
        get::<Address>(&env, &DataKey::Group) == Some(group)
    }

    /// A carta usa exatamente este cofre e este cadastro (as ligações feitas no construtor)?
    pub fn is_linked(env: Env, vault: Address, registry: Address) -> bool {
        get::<Address>(&env, &DataKey::Vault) == Some(vault) && get::<Address>(&env, &DataKey::Registry) == Some(registry)
    }

    pub fn version() -> u32 {
        1
    }
}

#[cfg(test)]
mod test;
