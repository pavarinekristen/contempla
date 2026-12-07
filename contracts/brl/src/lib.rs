#![no_std]
//! tBRL, a moeda de teste do Contempla (padrão SEP-41). Adaptada do exemplo de token do
//! stellar/soroban-examples (Apache-2.0); ver THIRD_PARTY.md.

mod admin;
mod allowance;
mod balance;
mod contract;
mod metadata;
mod storage_types;
mod test;

pub use crate::contract::{Token, TokenClient, DECIMALS, NAME, SYMBOL};
