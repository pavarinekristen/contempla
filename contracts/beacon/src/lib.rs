#![no_std]
//! Sorteador do Contempla: confere rodadas do drand (rede quicknet). Esqueleto da base do
//! projeto; a verificação entra na tarefa do sorteador.

use soroban_sdk::{contract, contractimpl};

#[contract]
pub struct Beacon;

#[contractimpl]
impl Beacon {
    pub fn version() -> u32 {
        if cfg!(feature = "v2") {
            2
        } else {
            1
        }
    }
}
