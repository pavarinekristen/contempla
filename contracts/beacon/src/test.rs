extern crate std;

use crate::{compress, Beacon, BeaconClient, BeaconError, GENESIS_TIME, PERIOD};
use soroban_sdk::{bytesn, BytesN, Env};

// Três rodadas reais da quicknet. As duas primeiras são as fixtures de
// nema1502/stellar-randomness-examples (Apache-2.0); a terceira foi buscada em 7/12/2026 com
// `node scripts/drand-round.mjs 34620392`. Fonte de cada uma:
// https://api.drand.sh/52db9ba70e0cc0f6eaf7803dd07447a1f5477735fd3f661792ba94600c84e971/public/<rodada>
struct Round {
    round: u64,
    point: BytesN<96>,
    signature: BytesN<48>,
    randomness: BytesN<32>,
}

fn rounds(env: &Env) -> [Round; 3] {
    [
        Round {
            round: 33_162_096,
            point: bytesn!(env, 0x13bda2abe3b22747b2b5e8f948bcd25b49311430426e854ff4a9036efe82b284791e9c9fb0dcea097d3ddf2327747bbe083191070d044106ef5d9b408649784f1b8b2384566ba822b92a4b464204a306ac484f8641e04e9e05411487088ddd2a),
            signature: bytesn!(env, 0x93bda2abe3b22747b2b5e8f948bcd25b49311430426e854ff4a9036efe82b284791e9c9fb0dcea097d3ddf2327747bbe),
            randomness: bytesn!(env, 0x8875051d35cd0896688d5977e89ed4d1dd9bde6d47d4c93765d5e90454ef6943),
        },
        Round {
            round: 33_162_097,
            point: bytesn!(env, 0x1270c2a4d3072e909d7a2de3af4fa275d38e5f68cc361624eb5ef2e007c077d69f5f7104c1e01fa4880eca09e729e7751670a05ae1bbc0f7d96b499f87a65c40f37e53df6211fcb02c9733e370e59c572a828de52ffc5bdb31da1b1f7b356a24),
            signature: bytesn!(env, 0xb270c2a4d3072e909d7a2de3af4fa275d38e5f68cc361624eb5ef2e007c077d69f5f7104c1e01fa4880eca09e729e775),
            randomness: bytesn!(env, 0xb1dd87208c73781499ff3e6ee958953ae82693194e76ce4e7136042445984c87),
        },
        Round {
            round: 34_620_392,
            point: bytesn!(env, 0x17006f527451307e90541f52842329c3fce59e2164cbfa1de7a6212006447d14d599bd4b107c6a7e0ed8570ee1295a1d0a889bc8f6685c20074acc2cd19db6a3008cba28dd661700596e0c60762b302f8b36e3a3ca45a04822346eab77e1a552),
            signature: bytesn!(env, 0x97006f527451307e90541f52842329c3fce59e2164cbfa1de7a6212006447d14d599bd4b107c6a7e0ed8570ee1295a1d),
            randomness: bytesn!(env, 0x6c42480a4eaf7501e2fe2a76adc318c38baa69df25325a68cbe097bfec44cc01),
        },
    ]
}

fn setup() -> (Env, BeaconClient<'static>) {
    let env = Env::default();
    let client = BeaconClient::new(&env, &env.register(Beacon, ()));
    (env, client)
}

#[test]
fn verifies_three_real_quicknet_rounds() {
    let (env, beacon) = setup();
    for r in rounds(&env) {
        assert_eq!(beacon.verify(&r.round, &r.point), r.randomness, "rodada {}", r.round);
    }
}

#[test]
fn compress_gives_the_signature_drand_publishes() {
    let env = Env::default();
    // As rodadas cobrem os dois valores do bit de sinal (0x20).
    for r in rounds(&env) {
        assert_eq!(compress(&r.point.to_array()), r.signature.to_array());
    }
}

#[test]
fn rejects_the_signature_of_another_round() {
    let (env, beacon) = setup();
    let [a, b, _] = rounds(&env);
    assert_eq!(beacon.try_verify(&a.round, &b.point), Err(Ok(BeaconError::InvalidSignature)));
    assert_eq!(beacon.try_verify(&b.round, &a.point), Err(Ok(BeaconError::InvalidSignature)));
}

#[test]
fn rejects_a_valid_point_that_is_not_a_signature() {
    let (env, beacon) = setup();
    // O gerador de G1: ponto válido, assinatura de rodada nenhuma.
    let generator = bytesn!(&env, 0x17f1d3a73197d7942695638c4fa9ac0fc3688c4f9774b905a14e3a3f171bac586c55e83ff97a1aeffb3af00adb22c6bb08b3f481e3aaa0f1a09e30ed741d8ae4fcf5e095d5d00af600db18cb2c04b3edd03cc744a2888ae40caa232946c5e7e1);
    assert_eq!(beacon.try_verify(&33_162_096, &generator), Err(Ok(BeaconError::InvalidSignature)));
}

#[test]
fn malformed_points_are_an_error_not_a_trap() {
    let (env, beacon) = setup();
    let [a, _, _] = rounds(&env);
    // Um bit de x trocado: fora da curva.
    let mut off_curve = a.point.to_array();
    off_curve[47] ^= 0x01;
    // x = 4: na curva, fora do subgrupo de ordem r (ponto da referência).
    let off_subgroup = bytesn!(&env, 0x0000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000040a989badd40d6212b33cffc3f3763e9bc760f988c9926b26da9dd85e928483446346b8ed00e1de5d5ea93e354abe706c);
    // A forma comprimida (bit 0x80) não é aceita: o host recebe só a descomprimida.
    let mut flagged = a.point.to_array();
    flagged[0] |= 0x80;
    for bad in [BytesN::from_array(&env, &off_curve), off_subgroup, BytesN::from_array(&env, &flagged)] {
        assert_eq!(beacon.try_verify(&a.round, &bad), Err(Ok(BeaconError::MalformedPoint)));
    }
}

#[test]
fn round_at_and_publication_time_agree_with_drand() {
    let (_, beacon) = setup();
    // A rodada 34620392 foi publicada às 1796664540 (horário Unix), 3 s depois da anterior.
    assert_eq!(beacon.publication_time(&34_620_392), 1_796_664_540);
    assert_eq!(beacon.round_at(&1_796_664_540), 34_620_392);
    assert_eq!(beacon.round_at(&(1_796_664_540 + PERIOD - 1)), 34_620_392);
    assert_eq!(beacon.round_at(&(1_796_664_540 + PERIOD)), 34_620_393);
    assert_eq!(beacon.round_at(&GENESIS_TIME), 1);
    assert_eq!(beacon.round_at(&(GENESIS_TIME - 1)), 0);
}

#[test]
fn verify_fits_the_network_limit() {
    let (env, beacon) = setup();
    let [a, _, _] = rounds(&env);
    env.cost_estimate().budget().reset_default();
    beacon.verify(&a.round, &a.point);
    // Aqui o código do contrato roda nativo; o que pesa (pareamento, hash para G1 e as
    // conferências do ponto) são funções do host, medidas igual na rede. Limite por
    // transação na testnet: 400 milhões de instruções.
    let cpu = env.cost_estimate().budget().cpu_instruction_cost();
    std::println!("beacon.verify: {cpu} instruções");
    assert!(cpu < 60_000_000, "{cpu}");
}

#[test]
fn version_reports_the_build() {
    let (_, beacon) = setup();
    assert_eq!(beacon.version(), if cfg!(feature = "v2") { 2 } else { 1 });
}

#[cfg(feature = "v2")]
#[test]
fn v2_publishes_each_verified_round() {
    use soroban_sdk::{testutils::Events as _, Event as _};
    let (env, beacon) = setup();
    let [a, _, _] = rounds(&env);
    beacon.verify(&a.round, &a.point);
    let expected = crate::Verified { round: a.round, randomness: a.randomness.clone() }.to_xdr(&env, &beacon.address);
    assert!(env.events().all().events().contains(&expected));
}
