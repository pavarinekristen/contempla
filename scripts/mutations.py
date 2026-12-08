#!/usr/bin/env python3
"""Testes de mutação: quebra de propósito cada defesa importante, uma de cada vez, roda os
testes do contrato e confere que algum teste falha; depois restaura o código.

    python3 scripts/mutations.py   # depois de `npm run build`

Cada linha diz a defesa quebrada, o contrato e quais testes falharam. Uma mutação que não
derruba nenhum teste é um buraco nos testes, e o script sai com código 1.

O teste de escala do grupo (um grupo de 100 cotas inteiro, uns 3 minutos) fica de fora aqui:
nenhuma destas mutações depende dele, e ele roda no `cargo test` normal e no CI.
"""
import pathlib
import subprocess
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
SLOW = "largest_allowed_group_fits_the_network_limits"

# (descrição, contrato, trecho original, trecho mutado)
MUTATIONS = [
    ("grupo não autoriza a reserva no cofre (sem authorize_as_current_contract)", "group",
     "    authorize_reserve(env, winner, value);\n", ""),
    ("voto sem finalidade (voto para sorteador vale para atualizar o grupo)", "group",
     "DataKey::Votes(purpose, hash.clone())", "DataKey::Votes(0, hash.clone())"),
    ("voto não é consumido depois da atualização", "group",
     "            consume(&env, PURPOSE_UPGRADE, &new_wasm_hash);\n", ""),
    ("atualização permitida durante o sorteio", "group",
     "        admin(&env).require_auth();\n        no_pending_draw(&env)?;\n        if !members(&env).is_empty() {\n            if !approved",
     "        admin(&env).require_auth();\n        if !members(&env).is_empty() {\n            if !approved"),
    ("aprovação conta antes do início do grupo", "group",
     "    if state(env).phase == Phase::NotStarted {\n        return false;\n    }\n", ""),
    ("troca de sorteador sem aprovação", "group",
     "Some(Executable::Wasm(hash)) if approved(&env, PURPOSE_BEACON, &hash) => hash,",
     "Some(Executable::Wasm(hash)) => hash,"),
    ("entra no grupo quem não foi convidado", "group",
     "        if !env.storage().persistent().has(&DataKey::Invited(member.clone())) {\n            return Err(GroupError::NotInvited);\n        }\n", ""),
    ("sorteio aceita quem não pagou", "group",
     "if info.paid >= assembly && !info.contemplated && !info.defaulted {",
     "if !info.contemplated && !info.defaulted {"),
    ("contempla sem dinheiro no fundo (art. 23)", "group",
     "    if vault.available() < p.credit_value {\n        NotEnoughFunds", "    if false {\n        NotEnoughFunds"),
    ("acerto final inclui quem não pagou todas as parcelas", "group",
     "    info.paid >= p.assemblies && !info.defaulted\n}", "    let _ = (info, p);\n    true\n}"),
    ("parte da sobra paga duas vezes ao mesmo membro", "group",
     "        if env.storage().persistent().has(&key) {\n            return Err(GroupError::AlreadyClaimed);\n        }\n", ""),
    ("lance da assembleia em andamento pode ser retirado", "group",
     "        let bids: Map<Address, i128> = get(&env, &DataKey::Bidders).unwrap();\n        if bids.contains_key(member.clone()) {\n            return Err(GroupError::BidExists);\n        }\n", ""),
    ("lance antigo não retirado se soma ao novo", "group",
     "        if vault.bid_of(&member) > 0 {\n            let old = vault.refund_bid(&member);\n            BidWithdrawn { member: member.clone(), amount: old }.publish(&env);\n        }\n", ""),
    ("grupo nasce com mais cotas que o teto medido", "group",
     "            || max_members > MAX_MEMBERS\n", ""),
    ("grupo nasce com mais contemplações por assembleia que o teto medido", "group",
     "            || max_members.div_ceil(assemblies) > MAX_SLOTS\n", ""),
    ("parcela atrasada não tira da inadimplência", "group",
     "        if regularized {\n            info.defaulted = false;\n        }\n", ""),
    ("cofre reserva sem a assinatura do grupo", "vault",
     "        credit(&env)?.require_auth();\n        group(&env)?.require_auth();\n        let value",
     "        credit(&env)?.require_auth();\n        let value"),
    ("cofre reserva além do fundo comum livre", "vault",
     "if b.common - b.reserved < amount {", "if b.common < amount {"),
    ("cofre paga loja sem ser a carta", "vault",
     "    pub fn pay_seller(env: Env, store: Address, amount: i128) -> Result<(), VaultError> {\n        credit(&env)?.require_auth();\n",
     "    pub fn pay_seller(env: Env, store: Address, amount: i128) -> Result<(), VaultError> {\n"),
    ("carta usada sem a assinatura do titular", "credit",
     "        holder.require_auth();\n", ""),
    ("carta paga loja fora do cadastro", "credit",
     "        if !RegistryClient::new(&env, &registry).is_accredited(&store) {\n            return Err(CreditError::NotAccredited);\n        }\n", ""),
    ("congelar não devolve a reserva ao fundo", "credit",
     "            VaultClient::new(&env, &get(&env, &DataKey::Vault).unwrap()).release(&holder, &remaining);\n", ""),
    ("sorteador aceita assinatura de outra rodada", "beacon",
     "        if !valid {\n            return Err(BeaconError::InvalidSignature);\n        }\n", ""),
]


def run_tests(contract: str) -> tuple[bool, list[str], bool]:
    """(passou, testes que falharam, compilou)"""
    out = subprocess.run(
        ["cargo", "test", "--manifest-path", f"contracts/{contract}/Cargo.toml", "--", "--skip", SLOW],
        cwd=ROOT, capture_output=True, text=True,
    )
    failed = [line.split()[1].removeprefix("test::") for line in out.stdout.splitlines()
              if line.startswith("test ") and line.endswith("FAILED")]
    compiled = "test result:" in out.stdout
    return out.returncode == 0, failed, compiled


def main() -> int:
    holes = 0
    for desc, contract, old, new in MUTATIONS:
        path = ROOT / "contracts" / contract / "src" / "lib.rs"
        original = path.read_text(encoding="utf-8")
        if original.count(old) < 1:
            print(f"? {desc}: trecho não encontrado em contracts/{contract}/src/lib.rs")
            holes += 1
            continue
        try:
            path.write_text(original.replace(old, new), encoding="utf-8")
            passed, failed, compiled = run_tests(contract)
        finally:
            path.write_text(original, encoding="utf-8")
        if passed:
            print(f"✗ {desc} ({contract}): nenhum teste falhou")
            holes += 1
        else:
            names = ", ".join(failed) if failed else ("o código mutado nem compila" if not compiled else "falha sem nome")
            print(f"✓ {desc} ({contract}): pego por {names}")
    clean = all(run_tests(c)[0] for c in ("group", "vault", "credit", "beacon"))
    print(f"código restaurado, testes {'passando' if clean else 'FALHANDO'}")
    return 1 if holes or not clean else 0


if __name__ == "__main__":
    sys.exit(main())
