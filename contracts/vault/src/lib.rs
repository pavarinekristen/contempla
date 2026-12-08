#![no_std]
//! Cofre do grupo. Guarda o tBRL do consórcio em baldes, com contabilidade própria:
//!
//! - fundo comum: as parcelas que pagam as cartas de crédito (e os lances vencedores);
//! - reservado: a parte do fundo comum já prometida a cartas emitidas e ainda não gasta;
//! - fundo de reserva e taxa de administração, separados do fundo comum (Lei 11.795/2008,
//!   art. 27);
//! - lances: o dinheiro dos lances em custódia, até a assembleia ou até quem perdeu retirar.
//!
//! Só o grupo deposita, mexe nos lances e faz o acerto final; só a carta de crédito, com a
//! assinatura do grupo, reserva o valor de uma carta, e só ela paga a loja (até o reservado)
//! ou devolve a reserva de uma carta cancelada. tBRL mandado direto para o endereço do cofre não entra em
//! balde nenhum. O cofre não tem função de atualização: o código que guarda o dinheiro não
//! muda depois do deploy.

use soroban_sdk::{contract, contracterror, contractevent, contractimpl, contracttype, token, Address, Env};

const DAY: u32 = 17_280;
const BUMP: u32 = 120 * DAY;
const THRESHOLD: u32 = BUMP - DAY;

#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq, PartialOrd, Ord)]
#[repr(u32)]
pub enum VaultError {
    /// O cofre já está ligado a outro grupo ou outra carta.
    AlreadySet = 1,
    /// O cofre ainda não foi ligado (falta o `ctg wire`).
    NotWired = 2,
    /// A reserva tem de ser exatamente o valor da carta.
    WrongValue = 3,
    /// O fundo comum livre não cobre a carta (Lei 11.795/2008, art. 23).
    InsufficientCommon = 4,
    /// Pagamento maior do que o valor reservado às cartas.
    OverReserved = 5,
    /// Não há lance desse membro.
    NoBid = 6,
    /// Valor negativo, ou zero onde ele não faz sentido.
    InvalidAmount = 7,
}

/// Os baldes do cofre, em unidades de tBRL (7 casas).
#[contracttype]
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Buckets {
    pub common: i128,
    pub reserved: i128,
    pub reserve_fund: i128,
    pub fee: i128,
    pub bids: i128,
}

#[contracttype]
#[derive(Clone)]
enum DataKey {
    Admin,
    Token,
    CreditValue,
    Group,
    Credit,
    Buckets,
    Bid(Address),
}

#[contractevent]
pub struct Deposited {
    #[topic]
    pub member: Address,
    pub common: i128,
    pub reserve_fund: i128,
    pub fee: i128,
}

#[contractevent]
pub struct Reserved {
    #[topic]
    pub holder: Address,
    pub amount: i128,
}

#[contractevent]
pub struct Released {
    #[topic]
    pub holder: Address,
    pub amount: i128,
}

#[contractevent]
pub struct Settled {
    #[topic]
    pub member: Address,
    pub amount: i128,
}

#[contractevent]
pub struct PaidSeller {
    #[topic]
    pub store: Address,
    pub amount: i128,
}

#[contract]
pub struct Vault;

fn get<V: soroban_sdk::TryFromVal<Env, soroban_sdk::Val>>(env: &Env, key: &DataKey) -> Option<V> {
    env.storage().instance().extend_ttl(THRESHOLD, BUMP);
    env.storage().instance().get(key)
}

fn group(env: &Env) -> Result<Address, VaultError> {
    get(env, &DataKey::Group).ok_or(VaultError::NotWired)
}

fn credit(env: &Env) -> Result<Address, VaultError> {
    get(env, &DataKey::Credit).ok_or(VaultError::NotWired)
}

fn buckets(env: &Env) -> Buckets {
    get(env, &DataKey::Buckets).unwrap_or_default()
}

fn save(env: &Env, b: &Buckets) {
    env.storage().instance().set(&DataKey::Buckets, b);
}

fn token(env: &Env) -> token::Client<'_> {
    token::Client::new(env, &get::<Address>(env, &DataKey::Token).unwrap())
}

fn positive(amount: i128) -> Result<(), VaultError> {
    if amount > 0 {
        Ok(())
    } else {
        Err(VaultError::InvalidAmount)
    }
}

fn bid_of(env: &Env, member: &Address) -> i128 {
    env.storage().persistent().get(&DataKey::Bid(member.clone())).unwrap_or(0)
}

#[contractimpl]
impl Vault {
    pub fn __constructor(env: Env, admin: Address, token: Address, credit_value: i128) {
        let s = env.storage().instance();
        s.set(&DataKey::Admin, &admin);
        s.set(&DataKey::Token, &token);
        s.set(&DataKey::CreditValue, &credit_value);
        s.set(&DataKey::Buckets, &Buckets::default());
        s.extend_ttl(THRESHOLD, BUMP);
    }

    /// Liga o cofre ao grupo e à carta. Uma vez só: repetir com os mesmos endereços não
    /// muda nada (o `ctg wire` chama de novo a cada execução); outros endereços, AlreadySet.
    pub fn set_authorities(env: Env, group: Address, credit: Address) -> Result<(), VaultError> {
        get::<Address>(&env, &DataKey::Admin).unwrap().require_auth();
        match (get::<Address>(&env, &DataKey::Group), get::<Address>(&env, &DataKey::Credit)) {
            (Some(g), Some(c)) if g == group && c == credit => Ok(()),
            (None, None) => {
                env.storage().instance().set(&DataKey::Group, &group);
                env.storage().instance().set(&DataKey::Credit, &credit);
                Ok(())
            }
            _ => Err(VaultError::AlreadySet),
        }
    }

    /// Parcela de um membro: só o grupo chama, e o tBRL sai da conta do membro, que assinou
    /// a parcela no grupo.
    pub fn deposit(env: Env, member: Address, common: i128, reserve_fund: i128, fee: i128) -> Result<(), VaultError> {
        group(&env)?.require_auth();
        if common < 0 || reserve_fund < 0 || fee < 0 {
            return Err(VaultError::InvalidAmount);
        }
        let mut b = buckets(&env);
        b.common += common;
        b.reserve_fund += reserve_fund;
        b.fee += fee;
        save(&env, &b);
        let total = common + reserve_fund + fee;
        if total > 0 {
            token(&env).transfer(&member, &env.current_contract_address(), &total);
        }
        Deposited { member, common, reserve_fund, fee }.publish(&env);
        Ok(())
    }

    /// Guarda o lance de um membro até a assembleia. Só o grupo chama.
    pub fn escrow_bid(env: Env, member: Address, amount: i128) -> Result<(), VaultError> {
        group(&env)?.require_auth();
        positive(amount)?;
        let key = DataKey::Bid(member.clone());
        env.storage().persistent().set(&key, &(bid_of(&env, &member) + amount));
        env.storage().persistent().extend_ttl(&key, THRESHOLD, BUMP);
        let mut b = buckets(&env);
        b.bids += amount;
        save(&env, &b);
        token(&env).transfer(&member, &env.current_contract_address(), &amount);
        Ok(())
    }

    /// Devolve o lance a quem o fez (só a ele). Só o grupo chama.
    pub fn refund_bid(env: Env, member: Address) -> Result<i128, VaultError> {
        group(&env)?.require_auth();
        let amount = bid_of(&env, &member);
        if amount == 0 {
            return Err(VaultError::NoBid);
        }
        env.storage().persistent().remove(&DataKey::Bid(member.clone()));
        let mut b = buckets(&env);
        b.bids -= amount;
        save(&env, &b);
        token(&env).transfer(&env.current_contract_address(), &member, &amount);
        Ok(amount)
    }

    /// O lance vencedor entra no fundo comum (antecipa parcelas de quem o deu). Só o grupo.
    pub fn commit_bid(env: Env, member: Address) -> Result<i128, VaultError> {
        group(&env)?.require_auth();
        let amount = bid_of(&env, &member);
        if amount == 0 {
            return Err(VaultError::NoBid);
        }
        env.storage().persistent().remove(&DataKey::Bid(member));
        let mut b = buckets(&env);
        b.bids -= amount;
        b.common += amount;
        save(&env, &b);
        Ok(amount)
    }

    /// Reserva no fundo comum o valor de uma carta, na emissão. Exige duas assinaturas: a da
    /// carta, que chama, e a do grupo, que autorizou antes (`authorize_as_current_contract`).
    /// Só exatamente o valor da carta, e só se o fundo comum livre cobrir.
    pub fn reserve(env: Env, holder: Address, amount: i128) -> Result<(), VaultError> {
        credit(&env)?.require_auth();
        group(&env)?.require_auth();
        let value: i128 = get(&env, &DataKey::CreditValue).unwrap();
        if amount != value {
            return Err(VaultError::WrongValue);
        }
        let mut b = buckets(&env);
        if b.common - b.reserved < amount {
            return Err(VaultError::InsufficientCommon);
        }
        b.reserved += amount;
        save(&env, &b);
        Reserved { holder, amount }.publish(&env);
        Ok(())
    }

    /// Paga em nome de uma carta: a loja, na compra, ou o titular, quando o saldo não usado
    /// vira dinheiro no fim do grupo. Só a carta chama, e só até o valor reservado.
    pub fn pay_seller(env: Env, store: Address, amount: i128) -> Result<(), VaultError> {
        credit(&env)?.require_auth();
        positive(amount)?;
        let mut b = buckets(&env);
        if amount > b.reserved {
            return Err(VaultError::OverReserved);
        }
        b.reserved -= amount;
        b.common -= amount;
        save(&env, &b);
        token(&env).transfer(&env.current_contract_address(), &store, &amount);
        PaidSeller { store, amount }.publish(&env);
        Ok(())
    }

    /// Devolve ao fundo comum livre o que estava reservado para uma carta cancelada. Só a
    /// carta chama (no cancelamento, que só o grupo pede), e só até o reservado.
    pub fn release(env: Env, holder: Address, amount: i128) -> Result<(), VaultError> {
        credit(&env)?.require_auth();
        positive(amount)?;
        let mut b = buckets(&env);
        if amount > b.reserved {
            return Err(VaultError::OverReserved);
        }
        b.reserved -= amount;
        save(&env, &b);
        Released { holder, amount }.publish(&env);
        Ok(())
    }

    /// Acerto final do grupo encerrado (Lei 11.795/2008, art. 32): paga a um membro a parte
    /// dele da sobra, primeiro do fundo de reserva e depois do fundo comum livre. Só o grupo
    /// chama; o que já está reservado para cartas, e a taxa, ficam fora.
    pub fn settle_to(env: Env, member: Address, amount: i128) -> Result<(), VaultError> {
        group(&env)?.require_auth();
        positive(amount)?;
        let mut b = buckets(&env);
        if amount > b.reserve_fund + (b.common - b.reserved) {
            return Err(VaultError::InsufficientCommon);
        }
        let from_reserve = amount.min(b.reserve_fund);
        b.reserve_fund -= from_reserve;
        b.common -= amount - from_reserve;
        save(&env, &b);
        token(&env).transfer(&env.current_contract_address(), &member, &amount);
        Settled { member, amount }.publish(&env);
        Ok(())
    }

    /// O que o acerto final pode dividir: o fundo de reserva mais o fundo comum livre.
    pub fn settleable(env: Env) -> i128 {
        let b = buckets(&env);
        b.reserve_fund + (b.common - b.reserved)
    }

    /// Repassa a taxa de administração. Só o admin, e só o balde da taxa.
    pub fn withdraw_fees(env: Env, to: Address) -> Result<i128, VaultError> {
        get::<Address>(&env, &DataKey::Admin).unwrap().require_auth();
        let mut b = buckets(&env);
        let amount = b.fee;
        if amount == 0 {
            return Ok(0);
        }
        b.fee = 0;
        save(&env, &b);
        token(&env).transfer(&env.current_contract_address(), &to, &amount);
        Ok(amount)
    }

    pub fn buckets(env: Env) -> Buckets {
        buckets(&env)
    }

    /// Fundo comum ainda livre para novas cartas.
    pub fn available(env: Env) -> i128 {
        let b = buckets(&env);
        b.common - b.reserved
    }

    pub fn bid_of(env: Env, member: Address) -> i128 {
        bid_of(&env, &member)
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

#[cfg(test)]
mod test;
