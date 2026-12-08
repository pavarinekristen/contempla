#!/usr/bin/env node
// Busca uma rodada do drand quicknet e imprime o que o contrato beacon recebe.
//
//   node scripts/drand-round.mjs            # rodada mais recente
//   node scripts/drand-round.mjs 34620392   # uma rodada específica
//
// Saída em JSON: round, point (a assinatura descomprimida, x || y em 96 bytes, que é o
// argumento do beacon.verify e do group.assemble), signature (48 bytes comprimidos, como o
// drand publica), randomness (o campo do drand, que é sha256 da assinatura comprimida) e
// published_at (horário Unix da rodada).
//
// A descompressão segue a serialização ZCash do BLS12-381 que o drand usa: no primeiro byte,
// 0x80 indica ponto comprimido, 0x40 ponto no infinito e 0x20 que y é a maior das duas
// raízes. Como p = 3 (mod 4), uma raiz quadrada de a é a^((p + 1) / 4). Só biblioteca padrão.
import { createHash } from "node:crypto";
import { realpathSync } from "node:fs";
import { fileURLToPath } from "node:url";

const QUICKNET = "52db9ba70e0cc0f6eaf7803dd07447a1f5477735fd3f661792ba94600c84e971";
const API = `https://api.drand.sh/${QUICKNET}/public/`;
const GENESIS_TIME = 1692803367n;
const PERIOD = 3n;
const P = BigInt(
  "0x1a0111ea397fe69a4b1ba7b6434bacd764774b84f38512bf6730d2a0f6b0f6241eabfffeb153ffffb9feffffffffaaab",
);

const mod = (a) => ((a % P) + P) % P;
function pow(base, exp) {
  let result = 1n;
  let b = mod(base);
  let e = exp;
  while (e > 0n) {
    if (e & 1n) result = mod(result * b);
    b = mod(b * b);
    e >>= 1n;
  }
  return result;
}
const hex48 = (n) => n.toString(16).padStart(96, "0");

export function decompressG1(signatureHex) {
  const bytes = Buffer.from(signatureHex, "hex");
  if (bytes.length !== 48) throw new Error(`assinatura com ${bytes.length} bytes, esperado 48`);
  const flags = bytes[0];
  if (!(flags & 0x80)) throw new Error("assinatura não está comprimida");
  if (flags & 0x40) throw new Error("ponto no infinito não é assinatura");
  const xBytes = Buffer.from(bytes);
  xBytes[0] &= 0x1f;
  const x = BigInt("0x" + xBytes.toString("hex"));
  if (x >= P) throw new Error("x fora do corpo");
  const rhs = mod(x * x * x + 4n);
  let y = pow(rhs, (P + 1n) / 4n);
  if (mod(y * y) !== rhs) throw new Error("x não está na curva");
  const larger = y > (P - 1n) / 2n;
  if (larger !== Boolean(flags & 0x20)) y = P - y;
  return hex48(x) + hex48(y);
}

export async function fetchRound(round) {
  const url = API + (round === undefined ? "latest" : String(round));
  const res = await fetch(url);
  if (res.status === 425) throw new Error(`a rodada ${round} ainda não foi publicada`);
  if (!res.ok) throw new Error(`drand respondeu ${res.status} para ${url}`);
  const body = await res.json();
  const point = decompressG1(body.signature);
  const randomness = createHash("sha256").update(Buffer.from(body.signature, "hex")).digest("hex");
  if (randomness !== body.randomness) throw new Error("randomness do drand não é sha256 da assinatura");
  return {
    round: body.round,
    point,
    signature: body.signature,
    randomness,
    published_at: Number(GENESIS_TIME + (BigInt(body.round) - 1n) * PERIOD),
  };
}

// Rodado direto (e não importado): compara os caminhos de verdade, porque a URL do módulo
// codifica espaços e acentos (%20, %C3%81) e um link simbólico muda o caminho.
const isMain = () => {
  try {
    return realpathSync(fileURLToPath(import.meta.url)) === realpathSync(process.argv[1] ?? "");
  } catch {
    return false;
  }
};

if (isMain()) {
  const arg = process.argv[2];
  if (arg !== undefined && !/^\d+$/.test(arg)) {
    console.error("uso: node scripts/drand-round.mjs [rodada]");
    process.exit(2);
  }
  console.log(JSON.stringify(await fetchRound(arg), null, 2));
}
