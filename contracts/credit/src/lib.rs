#![no_std]
//! Carta de crédito do consórcio. O grupo emite uma carta para cada membro contemplado; o
//! valor fica reservado no cofre no mesmo instante. A carta não se transfere (não há função
//! para isso), só o titular a usa, e só numa loja credenciada no cadastro: aí o cofre paga a
//! loja direto. Se o titular ficar inadimplente, o grupo congela a carta, mesmo que já tenha
//! sido usada em parte, e o saldo continua reservado para ele; se ele regularizar, o grupo a
//! descongela. Se ele terminar o grupo inadimplente, o grupo cancela a carta e o saldo volta
//! ao fundo comum livre. No fim do grupo, o saldo não usado de quem pagou tudo pode ser pago
//! em dinheiro ao titular (art. 31 da Lei 11.795/2008), sempre a pedido do grupo.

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
    /// Só uma carta congelada pode ser cancelada.
    NotFrozen = 10,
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

#[contractevent]
pub struct CashedOut {
    #[topic]
    pub holder: Address,
    pub amount: i128,
}

#[contractevent]
pub struct Cancelled {
    #[topic]
    pub holder: Address,
    pub released: i128,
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

    /// Congela a carta (titular inadimplente), mesmo usada em parte. O saldo continua
    /// reservado no cofre, para o titular, até ele regularizar ou a carta ser cancelada. Só o
    /// grupo. Congelar de novo não muda nada.
    pub fn freeze(env: Env, holder: Address) -> Result<(), CreditError> {
        group(&env)?.require_auth();
        let mut l = letter(&env, &holder).ok_or(CreditError::NoLetter)?;
        if l.frozen {
            return Ok(());
        }
        l.frozen = true;
        save(&env, &holder, &l);
        FrozenChanged { holder, frozen: true }.publish(&env);
        Ok(())
    }

    /// Descongela a carta (titular regularizado). O saldo nunca saiu da reserva, então não
    /// depende do fundo. Só o grupo. Descongelar uma carta que não está congelada não muda nada.
    pub fn unfreeze(env: Env, holder: Address) -> Result<(), CreditError> {
        group(&env)?.require_auth();
        let mut l = letter(&env, &holder).ok_or(CreditError::NoLetter)?;
        if !l.frozen {
            return Ok(());
        }
        l.frozen = false;
        save(&env, &holder, &l);
        FrozenChanged { holder, frozen: false }.publish(&env);
        Ok(())
    }

    /// Cancela uma carta congelada (o titular terminou o grupo inadimplente). Do saldo, até
    /// `refund` é pago ao titular (o grupo calcula: o que ele pôs no fundo comum menos o que
    /// gastou); o resto sai da reserva e volta ao fundo comum livre. A carta fica sem saldo,
    /// congelada. Só o grupo. Devolve o valor que voltou ao fundo (0 se já não havia saldo).
    pub fn cancel(env: Env, holder: Address, refund: i128) -> Result<i128, CreditError> {
        group(&env)?.require_auth();
        if refund < 0 {
            return Err(CreditError::InvalidAmount);
        }
        let mut l = letter(&env, &holder).ok_or(CreditError::NoLetter)?;
        if !l.frozen {
            return Err(CreditError::NotFrozen);
        }
        let remaining = l.value - l.spent;
        let refunded = refund.min(remaining);
        let released = remaining - refunded;
        l.spent += refunded;
        l.value = l.spent;
        save(&env, &holder, &l);
        let vault = VaultClient::new(&env, &get(&env, &DataKey::Vault).unwrap());
        if refunded > 0 {
            vault.pay_seller(&holder, &refunded);
        }
        if released > 0 {
            vault.release(&holder, &released);
        }
        Cancelled { holder, released }.publish(&env);
        Ok(released)
    }

    /// Paga ao titular, em dinheiro, o saldo que ele não usou (fim do grupo, art. 31): o cofre
    /// transfere da reserva desta carta, que fica sem saldo. Só o grupo (que confere o fim do
    /// grupo, o pedido do titular e que ele pagou tudo). Devolve o valor pago.
    pub fn cash_out(env: Env, holder: Address) -> Result<i128, CreditError> {
        group(&env)?.require_auth();
        let mut l = letter(&env, &holder).ok_or(CreditError::NoLetter)?;
        if l.frozen {
            return Err(CreditError::Frozen);
        }
        let amount = l.value - l.spent;
        if amount <= 0 {
            return Err(CreditError::OverLimit);
        }
        l.spent = l.value;
        save(&env, &holder, &l);
        VaultClient::new(&env, &get(&env, &DataKey::Vault).unwrap()).pay_seller(&holder, &amount);
        CashedOut { holder, amount }.publish(&env);
        Ok(amount)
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
