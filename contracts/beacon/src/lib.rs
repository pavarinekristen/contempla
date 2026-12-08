#![no_std]
//! Sorteador do Contempla: confere uma rodada do drand quicknet dentro do contrato, com as
//! funções BLS12-381 do host (CAP-59), e devolve o número aleatório da rodada, o mesmo
//! `randomness` que o drand publica. Não há operador nem oráculo: depois que a rodada sai,
//! qualquer pessoa entrega a assinatura, e uma assinatura falsa é recusada.
//!
//! As constantes da quicknet, o hash para G1, o pareamento e a compressão foram adaptados
//! de nema1502/stellar-randomness-examples, contracts/drand-verify (commit 9b0bb3d,
//! Apache-2.0). Mudanças: sem commit e reveal (o grupo é quem fixa a rodada), ponto
//! malformado vira erro em vez de derrubar a chamada, `round_at` para o grupo escolher uma
//! rodada futura, e a versão 2 publica o evento `Verified`.

use soroban_sdk::{
    bytesn, contract, contracterror, contractimpl,
    crypto::bls12_381::{Bls12381G1Affine, Bls12381G2Affine},
    vec, Bytes, BytesN, Env,
};

// Quicknet (esquema `bls-unchained-g1-rfc9380`), do endpoint de informações:
// https://api.drand.sh/52db9ba70e0cc0f6eaf7803dd07447a1f5477735fd3f661792ba94600c84e971/info
pub const GENESIS_TIME: u64 = 1_692_803_367; // quando a rodada 1 saiu (Unix, segundos)
pub const PERIOD: u64 = 3; // segundos entre rodadas

/// Etiqueta de domínio do hash para G1 (RFC 9380).
const DST: &[u8] = b"BLS_SIG_BLS12381G1_XMD:SHA-256_SSWU_RO_NUL_";

/// p, o módulo do corpo base do BLS12-381, em big-endian: uma coordenada tem de ser menor.
const P: [u8; 48] = [
    0x1a, 0x01, 0x11, 0xea, 0x39, 0x7f, 0xe6, 0x9a, 0x4b, 0x1b, 0xa7, 0xb6, 0x43, 0x4b, 0xac, 0xd7,
    0x64, 0x77, 0x4b, 0x84, 0xf3, 0x85, 0x12, 0xbf, 0x67, 0x30, 0xd2, 0xa0, 0xf6, 0xb0, 0xf6, 0x24,
    0x1e, 0xab, 0xff, 0xfe, 0xb1, 0x53, 0xff, 0xff, 0xb9, 0xfe, 0xff, 0xff, 0xff, 0xff, 0xaa, 0xab,
];

/// (p - 1) / 2 em big-endian: acima disso, y é a maior das duas raízes.
const HALF_P: [u8; 48] = [
    0x0d, 0x00, 0x88, 0xf5, 0x1c, 0xbf, 0xf3, 0x4d, 0x25, 0x8d, 0xd3, 0xdb, 0x21, 0xa5, 0xd6, 0x6b,
    0xb2, 0x3b, 0xa5, 0xc2, 0x79, 0xc2, 0x89, 0x5f, 0xb3, 0x98, 0x69, 0x50, 0x7b, 0x58, 0x7b, 0x12,
    0x0f, 0x55, 0xff, 0xff, 0x58, 0xa9, 0xff, 0xff, 0xdc, 0xff, 0x7f, 0xff, 0xff, 0xff, 0xd5, 0x55,
];

/// Chave pública da quicknet, descomprimida para os 192 bytes de G2 que o host recebe.
fn public_key(env: &Env) -> Bls12381G2Affine {
    Bls12381G2Affine::from_bytes(bytesn!(
        env,
        0x03cf0f2896adee7eb8b5f01fcad3912212c437e0073e911fb90022d3e760183c8c4b450b6a0a6c3ac6a5776a2d1064510d1fec758c921cc22b0e17e63aaf4bcb5ed66304de9cf809bd274ca73bab4af5a6e9c76a4bc09e76eae8991ef5ece45a01a714f2edb74119a2f2b0d5a7c75ba902d163700a61bc224ededd8e63aef7be1aaf8e93d7a9718b047ccddb3eb5d68b0e5db2b6bfbb01c867749cadffca88b36c24f3012ba09fc4d3022c5c37dce0f977d3adb5d183c7477c442b1f04515273
    ))
}

/// O gerador de G2, negado, na mesma codificação.
fn neg_g2_generator(env: &Env) -> Bls12381G2Affine {
    Bls12381G2Affine::from_bytes(bytesn!(
        env,
        0x13e02b6052719f607dacd3a088274f65596bd0d09920b61ab5da61bbdc7f5049334cf11213945d57e5ac7d055d042b7e024aa2b2f08f0a91260805272dc51051c6e47ad4fa403b02b4510b647ae3d1770bac0326a805bbefd48056c8c121bdb813fa4d4a0ad8b1ce186ed5061789213d993923066dddaf1040bc3ff59f825c78df74f2d75467e25e0f55f8a00fa030ed0d1b3cc2c7027888be51d9ef691d77bcb679afda66c73f17f9ee3837a55024f78c71363275a75d75d86bab79f74782aa
    ))
}

#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq, PartialOrd, Ord)]
#[repr(u32)]
pub enum BeaconError {
    /// O ponto é válido, mas não é a assinatura da quicknet para essa rodada.
    InvalidSignature = 1,
    /// O ponto não é um ponto de G1 bem formado, na curva e no subgrupo certo.
    MalformedPoint = 2,
}

/// Versão 2: cada rodada conferida fica registrada num evento.
#[cfg(feature = "v2")]
#[soroban_sdk::contractevent(data_format = "single-value")]
pub struct Verified {
    #[topic]
    pub round: u64,
    pub randomness: BytesN<32>,
}

#[contract]
pub struct Beacon;

#[contractimpl]
impl Beacon {
    /// Confere a assinatura da quicknet para `round` e devolve o número aleatório da rodada.
    /// `point` é a assinatura descomprimida (x || y, 96 bytes); o drand a publica comprimida,
    /// em 48 bytes, e `scripts/drand-round.mjs` faz a conversão.
    pub fn verify(env: Env, round: u64, point: BytesN<96>) -> Result<BytesN<32>, BeaconError> {
        // Cada sorteio estende o prazo de vida do sorteador (instância e código), para ele não
        // ser arquivado entre assembleias.
        env.storage().instance().extend_ttl(TTL_THRESHOLD, TTL_BUMP);
        let raw = point.to_array();
        if !is_valid_g1(&env, &raw) {
            return Err(BeaconError::MalformedPoint);
        }
        // O drand assina sha256(rodada em 8 bytes big-endian).
        let message = env.crypto().sha256(&Bytes::from_array(&env, &round.to_be_bytes()));
        let bls = env.crypto().bls12_381();
        let hashed = bls.hash_to_g1(&message.into(), &Bytes::from_slice(&env, DST));
        // e(assinatura, -g2) * e(hash, chave) == 1 vale exatamente quando
        // e(assinatura, g2) == e(hash, chave).
        let valid = bls.pairing_check(
            vec![&env, Bls12381G1Affine::from_bytes(point), hashed],
            vec![&env, neg_g2_generator(&env), public_key(&env)],
        );
        if !valid {
            return Err(BeaconError::InvalidSignature);
        }
        // O número aleatório da rodada é sha256 da assinatura comprimida (48 bytes).
        let randomness: BytesN<32> = env.crypto().sha256(&Bytes::from_array(&env, &compress(&raw))).into();
        #[cfg(feature = "v2")]
        Verified { round, randomness: randomness.clone() }.publish(&env);
        Ok(randomness)
    }

    /// Horário Unix em que a quicknet publica `round`.
    pub fn publication_time(round: u64) -> u64 {
        publication_time(round)
    }

    /// A última rodada publicada até o instante `timestamp` (0 antes da gênese).
    pub fn round_at(timestamp: u64) -> u64 {
        if timestamp < GENESIS_TIME {
            0
        } else {
            (timestamp - GENESIS_TIME) / PERIOD + 1
        }
    }

    pub fn version() -> u32 {
        if cfg!(feature = "v2") {
            2
        } else {
            1
        }
    }
}

/// Prazo de vida estendido a cada sorteio: 120 dias, renovado quando faltar menos de 119.
const TTL_BUMP: u32 = 120 * 17_280;
const TTL_THRESHOLD: u32 = TTL_BUMP - 17_280;

pub fn publication_time(round: u64) -> u64 {
    GENESIS_TIME.saturating_add(round.saturating_sub(1).saturating_mul(PERIOD))
}

/// Comprime um ponto de G1 (x || y) nos 48 bytes que o drand publica: x, com o bit de
/// compressão (0x80) e, quando y é a maior raiz, o bit de sinal (0x20).
pub fn compress(raw: &[u8; 96]) -> [u8; 48] {
    let mut out = [0u8; 48];
    out.copy_from_slice(&raw[..48]);
    out[0] |= 0x80;
    if raw[48..] > HALF_P[..] {
        out[0] |= 0x20;
    }
    out
}

/// Confere o ponto antes de usá-lo, para um ponto ruim virar erro e não derrubar a chamada.
/// A ordem importa: `g1_is_in_subgroup` derruba a chamada se o ponto não estiver na curva,
/// e as duas funções derrubam com uma codificação malformada.
fn is_valid_g1(env: &Env, raw: &[u8; 96]) -> bool {
    if raw[0] & 0xe0 != 0 || raw[..48] >= P[..] || raw[48..] >= P[..] {
        return false;
    }
    let bls = env.crypto().bls12_381();
    let point = Bls12381G1Affine::from_bytes(BytesN::from_array(env, raw));
    bls.g1_is_on_curve(&point) && bls.g1_is_in_subgroup(&point)
}

#[cfg(test)]
mod test;
