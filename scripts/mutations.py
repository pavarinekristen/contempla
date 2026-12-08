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

# (descrição, contrato, trecho original, trecho mutado). Um trecho que aparece mais de uma
# vez é trocado em todas.
MUTATIONS = [
    # Autorização entre contratos
    ("grupo não autoriza a reserva no cofre (sem authorize_as_current_contract)", "group",
     "    authorize_reserve(env, winner, value);\n", ""),
    # Governança
    ("voto sem finalidade (voto para sorteador vale para atualizar o grupo)", "group",
     "DataKey::Votes(purpose, hash.clone())", "DataKey::Votes(0, hash.clone())"),
    ("voto não é consumido depois da atualização", "group",
     "            consume(&env, PURPOSE_UPGRADE, &new_wasm_hash);\n", ""),
    ("votos de antes de outra mudança de código continuam valendo", "group",
     "        Some(v) if v.epoch == epoch(env) => v.voters,\n", "        Some(v) => v.voters,\n"),
    ("metade das cotas já aprova", "group",
     "    count * 2 > params(env).max_members\n", "    count * 2 > params(env).max_members - 1\n"),
    ("voto de quem ficou inadimplente continua contando", "group",
     "        if member(env, &v).is_some_and(|info| stuck || !info.defaulted) {\n", "        if member(env, &v).is_some() {\n"),
    ("inadimplente não conta nem para tirar o grupo de um sorteio preso", "group",
     "    let stuck = draw_timed_out(env, &st);\n", "    let stuck = false && draw_timed_out(env, &st);\n"),
    ("inadimplente não vota nem com o sorteio preso", "group",
     "        if info.defaulted && !draw_timed_out(&env, &state(&env)) {\n", "        if info.defaulted {\n"),
    ("votos de uma assembleia valem na seguinte", "group",
     "        // Votos valem dentro de uma assembleia: os que ninguém usou não ficam guardados para\n        // sempre.\n        bump_epoch(&env);\n", ""),
    ("mudança de código aceita durante o sorteio, antes do limite de espera", "group",
     "        if !draw_timed_out(env, st) {\n            return Err(GroupError::WrongPhase);\n        }\n        return Ok(true);\n", "        return Ok(true);\n"),
    ("qualquer um pede mudança de código fora do sorteio preso", "group",
     "    admin(env).require_auth();\n    Ok(false)\n", "    Ok(false)\n"),
    ("aprovação conta antes do início do grupo", "group",
     "    if st.phase == Phase::NotStarted {\n        return false;\n    }\n", ""),
    ("troca de sorteador sem aprovação", "group",
     "Some(Executable::Wasm(hash)) if approved(&env, PURPOSE_BEACON, &hash) => hash,",
     "Some(Executable::Wasm(hash)) => hash,"),
    ("rodada nova com o mesmo sorteador (sorteio refeito)", "group",
     "        if beacon == recorded || beacon.executable() == recorded.executable() {\n            return Err(GroupError::SameBeacon);\n        }\n", ""),
    ("rodada nova com outro endereço do mesmo código de sorteador", "group",
     "        if beacon == recorded || beacon.executable() == recorded.executable() {\n", "        if beacon == recorded {\n"),
    ("atualização com o sorteio preso não fixa rodada nova", "group",
     "        if stuck {\n", "        if false {\n"),
    ("grupo esvaziado antes do início volta a aceitar mudança sem votos", "group",
     "    get(env, &DataKey::Opened).unwrap_or(false)\n", "    !members(env).is_empty()\n"),
    ("votos dados antes do início valem depois dele", "group",
     "        // Votos dados antes do início (com as cotas ainda mudando) não valem depois dele.\n        bump_epoch(&env);\n", ""),
    # Adesão e sorteio
    ("entra no grupo quem não foi convidado", "group",
     "        if !env.storage().persistent().has(&DataKey::Invited(member.clone())) {\n            return Err(GroupError::NotInvited);\n        }\n", ""),
    ("entra no grupo antes de o sorteador estar ligado", "group",
     "        // exigiria votos, que antes do início não contam.\n        if get::<Address>(&env, &DataKey::Beacon).is_none() {\n            return Err(GroupError::NoBeacon);\n        }\n",
     "        // exigiria votos, que antes do início não contam.\n"),
    ("vaga perdida por falta de dinheiro não volta", "group",
     "        let slots = waiting.div_ceil(p.assemblies - st.assembly + 1).min(MAX_SLOTS);\n",
     "        let slots = p.max_members.div_ceil(p.assemblies).max(waiting - waiting);\n"),
    ("com uma vaga só por assembleia, o lance nunca vence", "group",
     "        let bid_room = slots.max(2).min(MAX_SLOTS);\n", "        let bid_room = slots;\n"),
    ("o maior lance perde", "group",
     "                if amount > best {\n", "                if amount < best {\n"),
    ("sorteio aceita quem não pagou", "group",
     "if info.paid >= assembly && !info.contemplated && !info.defaulted {",
     "if !info.contemplated && !info.defaulted {"),
    ("contempla sem dinheiro no fundo (art. 23)", "group",
     "    if vault.available() < p.credit_value {\n        NotEnoughFunds", "    if false {\n        NotEnoughFunds"),
    ("parcela aceita com a assembleia fechada para o sorteio", "group",
     "            _ => false,\n        };\n        if !open {", "            _ => true,\n        };\n        if !open {"),
    ("lance aceito com a assembleia fechada para o sorteio", "group",
     "        if st.phase != Phase::Collecting {\n            return Err(GroupError::WrongPhase);\n        }\n        let info = self::member(&env, &member).ok_or(GroupError::NotMember)?;\n        if info.defaulted {",
     "        let info = self::member(&env, &member).ok_or(GroupError::NotMember)?;\n        if info.defaulted {"),
    ("contemplado dá lance", "group",
     "        if info.contemplated {\n            return Err(GroupError::AlreadyContemplated);\n        }\n", ""),
    ("lance da assembleia em andamento pode ser retirado", "group",
     "        let bids: Map<Address, i128> = get(&env, &DataKey::Bidders).unwrap();\n        if bids.contains_key(member.clone()) {\n            return Err(GroupError::BidExists);\n        }\n", ""),
    ("lance antigo não retirado se soma ao novo", "group",
     "        if vault.bid_of(&member) > 0 {\n            let old = vault.refund_bid(&member);\n            BidWithdrawn { member: member.clone(), amount: old }.publish(&env);\n        }\n", ""),
    ("grupo nasce com mais cotas que o teto medido", "group",
     "            || max_members > MAX_MEMBERS\n", ""),
    ("grupo nasce com mais contemplações por assembleia que o teto medido", "group",
     "            || max_members.div_ceil(assemblies) > MAX_SLOTS\n", ""),
    # Inadimplência, carência e acerto
    ("parcela atrasada não tira da inadimplência", "group",
     "        if regularized {\n            info.defaulted = false;\n        }\n", ""),
    ("regularização não descongela a carta", "group",
     "            if info.contemplated {\n                credit(&env).unfreeze(&member);\n            }\n", ""),
    ("parcela aceita depois da carência", "group",
     "            Phase::Finished => env.ledger().timestamp() < st.deadline,\n", "            Phase::Finished => true,\n"),
    ("acerto antes do fim da carência", "group",
     "        if !grace_over(&env, &st) {\n            return Err(GroupError::TooEarly);\n        }\n        let p = params(&env);", "        let p = params(&env);"),
    ("carta cancelada ainda na carência", "group",
     "        if !grace_over(&env, &st) {\n            return Err(GroupError::TooEarly);\n        }\n        let mut info =", "        let mut info ="),
    ("acerto final inclui quem não pagou todas as parcelas", "group",
     "    info.paid >= p.assemblies && !info.defaulted\n}", "    let _ = (info, p);\n    true\n}"),
    ("quem pagou tudo e ficou sem carta não recebe primeiro no acerto", "group",
     "    if s.pending > 0 && pending(p, info) {\n", "    if false {\n"),
    ("quem não foi contemplado e não pagou tudo perde o que pôs no fundo comum", "group",
     "        info.contributed\n", "        0\n"),
    ("carta vira dinheiro para quem não pagou tudo", "group",
     "        if !paid_all(&params(&env), &info) {\n            return Err(GroupError::NotPaid);\n        }\n        match credit(&env).letter(&member) {\n            Some(l) if !l.frozen",
     "        match credit(&env).letter(&member) {\n            Some(l) if !l.frozen"),
    ("carta vira dinheiro sem o titular pedir", "group",
     "        member.require_auth();\n        if !grace_over(&env, &state(&env)) {\n", "        if !grace_over(&env, &state(&env)) {\n"),
    ("contemplado que não pagou tudo, sem marcação, fica com a carta depois da carência", "group",
     "            info.defaulted = true;\n            save_member(&env, &member, &info);\n            credit(&env).freeze(&member);\n            Defaulted { member: member.clone(), letter_frozen: true }.publish(&env);\n        }\n",
     "            return Err(GroupError::NothingToCancel);\n        }\n"),
    ("contemplado inadimplente perde o que pôs no fundo comum", "group",
     "        let owed = (info.contributed - spent).max(0).min(remaining);\n", "        let owed = (spent - spent).max(0).min(remaining);\n"),
    ("faixa 2 ignora o que os contemplados inadimplentes puseram", "group",
     "    let second = s.restitution + owed_total(env);\n", "    let second = s.restitution;\n"),
    ("na divisão proporcional, quem já levou carta também entra", "group",
     "    info.paid > 0 && (s.contemplated_share || !info.contemplated)\n", "    info.paid > 0\n"),
    ("votos de antes do fechamento valem no sorteio preso", "group",
     "        // Votos dados antes do fechamento não servem para mexer no sorteio pendente: se ele\n        // ficar preso, a saída precisa de votos dados depois, por uma maioria das cotas.\n        bump_epoch(&env);\n", ""),
    ("o wire falha com um sorteio pendente", "group",
     "        if get::<Address>(&env, &DataKey::Beacon) == Some(beacon.clone()) {\n            return Ok(());\n        }\n        let st = state(&env);\n        authorize_change(&env, &st)?;\n",
     "        let st = state(&env);\n        authorize_change(&env, &st)?;\n        if get::<Address>(&env, &DataKey::Beacon) == Some(beacon.clone()) {\n            return Ok(());\n        }\n"),
    ("parcela paga sem a assinatura do membro", "group",
     "    pub fn pay(env: Env, member: Address) -> Result<(), GroupError> {\n        member.require_auth();\n",
     "    pub fn pay(env: Env, member: Address) -> Result<(), GroupError> {\n"),
    ("lance dado sem a assinatura do membro", "group",
     "    pub fn bid(env: Env, member: Address, amount: i128) -> Result<(), GroupError> {\n        member.require_auth();\n",
     "    pub fn bid(env: Env, member: Address, amount: i128) -> Result<(), GroupError> {\n"),
    ("lance retirado sem a assinatura do dono", "group",
     "    pub fn withdraw_bid(env: Env, member: Address) -> Result<i128, GroupError> {\n        member.require_auth();\n",
     "    pub fn withdraw_bid(env: Env, member: Address) -> Result<i128, GroupError> {\n"),
    ("adesão sem a assinatura de quem entra", "group",
     "    pub fn join(env: Env, member: Address) -> Result<(), GroupError> {\n        member.require_auth();\n",
     "    pub fn join(env: Env, member: Address) -> Result<(), GroupError> {\n"),
    ("voto dado sem a assinatura do membro", "group",
     "    pub fn approve_code(env: Env, member: Address, purpose: u32, hash: BytesN<32>) -> Result<(), GroupError> {\n        member.require_auth();\n",
     "    pub fn approve_code(env: Env, member: Address, purpose: u32, hash: BytesN<32>) -> Result<(), GroupError> {\n"),
    ("inadimplência marcada em quem está em dia", "group",
     "        if info.defaulted || info.paid >= due(&env, &st) {\n", "        if info.defaulted {\n"),
    ("assembleia fechada antes do prazo", "group",
     "        if now < st.deadline {\n            return Err(GroupError::TooEarly);\n        }\n", ""),
    ("grupo nasce ligado a um cofre de outra moeda", "group",
     "        if v.credit_value() != credit_value || v.token() != token {\n", "        if v.credit_value() != credit_value {\n"),
    ("parte da sobra paga de novo ao mesmo membro", "group",
     "        set_persistent(&env, &DataKey::Claimed(member.clone()), &(claimed(&env, &member) + amount));\n", ""),
    # Cofre
    ("cofre aceita depósito de quem não é o grupo", "vault",
     "    pub fn deposit(env: Env, member: Address, common: i128, reserve_fund: i128, fee: i128) -> Result<(), VaultError> {\n        group(&env)?.require_auth();\n",
     "    pub fn deposit(env: Env, member: Address, common: i128, reserve_fund: i128, fee: i128) -> Result<(), VaultError> {\n"),
    ("cofre aceita lance de quem não é o grupo", "vault",
     "    pub fn escrow_bid(env: Env, member: Address, amount: i128) -> Result<(), VaultError> {\n        group(&env)?.require_auth();\n",
     "    pub fn escrow_bid(env: Env, member: Address, amount: i128) -> Result<(), VaultError> {\n"),
    ("cofre devolve lance a pedido de quem não é o grupo", "vault",
     "    pub fn refund_bid(env: Env, member: Address) -> Result<i128, VaultError> {\n        group(&env)?.require_auth();\n",
     "    pub fn refund_bid(env: Env, member: Address) -> Result<i128, VaultError> {\n"),
    ("cofre põe lance no fundo comum a pedido de quem não é o grupo", "vault",
     "    pub fn commit_bid(env: Env, member: Address) -> Result<i128, VaultError> {\n        group(&env)?.require_auth();\n",
     "    pub fn commit_bid(env: Env, member: Address) -> Result<i128, VaultError> {\n"),
    ("cofre faz o acerto a pedido de quem não é o grupo", "vault",
     "    pub fn settle_to(env: Env, member: Address, amount: i128) -> Result<(), VaultError> {\n        group(&env)?.require_auth();\n",
     "    pub fn settle_to(env: Env, member: Address, amount: i128) -> Result<(), VaultError> {\n"),
    ("cofre libera reserva a pedido de quem não é a carta", "vault",
     "    pub fn release(env: Env, holder: Address, amount: i128) -> Result<(), VaultError> {\n        credit(&env)?.require_auth();\n",
     "    pub fn release(env: Env, holder: Address, amount: i128) -> Result<(), VaultError> {\n"),
    ("taxa sacada por quem não é o admin", "vault",
     "    pub fn withdraw_fees(env: Env, to: Address) -> Result<i128, VaultError> {\n        get::<Address>(&env, &DataKey::Admin).unwrap().require_auth();\n",
     "    pub fn withdraw_fees(env: Env, to: Address) -> Result<i128, VaultError> {\n"),
    ("cofre reserva sem a assinatura do grupo", "vault",
     "        credit(&env)?.require_auth();\n        group(&env)?.require_auth();\n        let value",
     "        credit(&env)?.require_auth();\n        let value"),
    ("cofre reserva além do fundo comum livre", "vault",
     "if b.common - b.reserved < amount {", "if b.common < amount {"),
    ("cofre paga loja sem ser a carta", "vault",
     "    pub fn pay_seller(env: Env, store: Address, amount: i128) -> Result<(), VaultError> {\n        credit(&env)?.require_auth();\n",
     "    pub fn pay_seller(env: Env, store: Address, amount: i128) -> Result<(), VaultError> {\n"),
    # Carta
    ("carta usada sem a assinatura do titular", "credit",
     "        holder.require_auth();\n", ""),
    ("carta paga loja fora do cadastro", "credit",
     "        if !RegistryClient::new(&env, &registry).is_accredited(&store) {\n            return Err(CreditError::NotAccredited);\n        }\n", ""),
    ("carta paga o saldo em dinheiro sem ser o grupo", "credit",
     "    pub fn cash_out(env: Env, holder: Address) -> Result<i128, CreditError> {\n        group(&env)?.require_auth();\n",
     "    pub fn cash_out(env: Env, holder: Address) -> Result<i128, CreditError> {\n"),
    ("cancelar a carta não devolve o saldo ao fundo", "credit",
     "            VaultClient::new(&env, &get(&env, &DataKey::Vault).unwrap()).release(&holder, &released);\n", ""),
    ("carta emitida sem ser o grupo", "credit",
     "    pub fn issue(env: Env, holder: Address, value: i128) -> Result<(), CreditError> {\n        group(&env)?.require_auth();\n",
     "    pub fn issue(env: Env, holder: Address, value: i128) -> Result<(), CreditError> {\n"),
    ("carta congelada sem ser o grupo", "credit",
     "    pub fn freeze(env: Env, holder: Address) -> Result<(), CreditError> {\n        group(&env)?.require_auth();\n",
     "    pub fn freeze(env: Env, holder: Address) -> Result<(), CreditError> {\n"),
    ("carta cancelada sem ser o grupo", "credit",
     "    pub fn cancel(env: Env, holder: Address) -> Result<i128, CreditError> {\n        group(&env)?.require_auth();\n",
     "    pub fn cancel(env: Env, holder: Address) -> Result<i128, CreditError> {\n"),
    # Cadastro
    ("loja descredenciada volta por um accredit repetido (o wire)", "registry",
     "        if env.storage().persistent().has(&DataKey::Revoked(store.clone())) {\n            return Err(RegistryError::Revoked);\n        }\n", ""),
    # Sorteador
    ("sorteador não valida o ponto antes do pareamento", "beacon",
     "        if !is_valid_g1(&env, &raw) {\n            return Err(BeaconError::MalformedPoint);\n        }\n", ""),
    ("sorteador aceita assinatura de outra rodada", "beacon",
     "        if !valid {\n            return Err(BeaconError::InvalidSignature);\n        }\n", ""),
]


def build_wasm(contract: str) -> None:
    """Recompila o WASM de um contrato no lugar que os testes do grupo importam. Uma falha
    aqui para o script: os testes do grupo rodariam contra um WASM velho."""
    subprocess.run(["stellar", "contract", "build"], cwd=ROOT / "contracts" / contract,
                   capture_output=True, text=True, check=True)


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


def run_mutated(contract: str) -> tuple[bool, list[str], bool]:
    """Os testes do contrato e, para o cofre e a carta, também os testes de ponta a ponta do
    grupo, com o WASM mutado recompilado (o grupo importa o WASM, não o código-fonte)."""
    passed, failed, compiled = run_tests(contract)
    if contract in ("vault", "credit") and compiled and passed:
        build_wasm(contract)
        g_passed, g_failed, _ = run_tests("group")
        passed = passed and g_passed
        failed = failed + [f"group::{name}" for name in g_failed]
    return passed, failed, compiled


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
            passed, failed, compiled = run_mutated(contract)
        finally:
            path.write_text(original, encoding="utf-8")
            if contract in ("vault", "credit"):
                build_wasm(contract)
        if passed:
            print(f"✗ {desc} ({contract}): nenhum teste falhou")
            holes += 1
        elif not failed:
            # Uma mutação que não compila (ou que derruba a suíte sem um teste com nome) não
            # prova nada sobre os testes: conta como buraco, para ser reescrita.
            why = "o código mutado não compila" if not compiled else "a suíte falhou sem nome de teste"
            print(f"? {desc} ({contract}): {why}")
            holes += 1
        else:
            print(f"✓ {desc} ({contract}): pego por {', '.join(failed)}")
    clean = all(run_tests(c)[0] for c in ("group", "vault", "credit", "beacon", "registry"))
    print(f"{len(MUTATIONS)} mutações, {len(MUTATIONS) - holes} pegas; código restaurado, testes {'passando' if clean else 'FALHANDO'}")
    return 1 if holes or not clean else 0


if __name__ == "__main__":
    sys.exit(main())
