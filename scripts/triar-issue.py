#!/usr/bin/env python3
"""Classifica uma issue: responsável, tipo, área, versão afetada e marco.

É o que a esteira faz quando uma issue é aberta ou editada. Rodando à mão, mostra o que faria;
com --aplicar, faz. Precisa do gh autenticado.
Uso: scripts/triar-issue.py NUMERO [--aplicar]
"""
import json
import os
import re
import subprocess
import sys

# As etiquetas ficam em inglês, como o GitHub as traz; o que se mostra a quem lê é em português.
TIPOS = {"bug": "defeito", "enhancement": "melhoria", "task": "tarefa interna"}
SEM_TIPO = "needs triage"
# o que o formulário oferece no campo "Área" -> (etiqueta, nome mostrado)
AREAS = {
    "teclas": ("area: keys", "teclas"),
    "iluminação": ("area: lighting", "iluminação"),
    "macros": ("area: macros", "macros"),
    "perfis": ("area: profiles", "perfis e cópia"),
    "dispositivo": ("area: device", "dispositivo"),
    "instalação": ("area: install", "instalação e atualização"),
    "linha de comando": ("area: cli", "linha de comando"),
}
NOME_DA_AREA = dict(AREAS.values())
FORA_DA_TRIAGEM = {"release", "roadmap"}
MARCA = "<!-- mag82-triagem -->"


def gh(*args, entrada=None):
    r = subprocess.run(["gh", "api", *args], capture_output=True, text=True, input=entrada)
    if r.returncode != 0:
        sys.exit(f"gh api {' '.join(args)}: {r.stderr.strip()}")
    return json.loads(r.stdout) if r.stdout.strip() else None


def campo(corpo, titulo):
    """O que foi respondido num campo do formulário ("### Título" seguido da resposta)."""
    m = re.search(rf"^### {re.escape(titulo)}\s*\n+(.*?)(?=^### |\Z)", corpo, re.S | re.M)
    resposta = m.group(1).strip() if m else ""
    return "" if resposta in ("_No response_", "None") else resposta


def versao(texto):
    m = re.search(r"\b(\d+\.\d+\.\d+)\b", texto)
    return m.group(1) if m else None


def numero_da_versao(titulo):
    return tuple(int(p) for p in re.findall(r"\d+", titulo)[:3])


def main():
    if len(sys.argv) < 2 or not sys.argv[1].isdigit():
        sys.exit(__doc__)
    numero, aplicar = sys.argv[1], "--aplicar" in sys.argv
    repo = os.environ.get("GITHUB_REPOSITORY") or subprocess.run(
        ["gh", "repo", "view", "--json", "nameWithOwner", "--jq", ".nameWithOwner"], capture_output=True, text=True
    ).stdout.strip()
    dono = repo.split("/")[0]
    issue = gh(f"repos/{repo}/issues/{numero}")
    if "pull_request" in issue:
        sys.exit("isso é um pull request, não uma issue")
    etiquetas = {e["name"] for e in issue["labels"]}
    if etiquetas & FORA_DA_TRIAGEM:
        print("issue de versão ou de roadmap: fica fora da triagem")
        return
    corpo = issue.get("body") or ""
    feito, por, tirar = [], [], []

    tipo = next((t for t in TIPOS if t in etiquetas), None)
    if tipo is None:
        por.append(SEM_TIPO)
        feito.append("**Tipo:** não foi possível classificar; o mantenedor escolhe entre `bug`, `enhancement` e `task`")
    else:
        if SEM_TIPO in etiquetas:
            tirar.append(SEM_TIPO)
        feito.append(f"**Tipo:** {TIPOS[tipo]} (`{tipo}`)")

    area = next((etq for chave, (etq, _) in AREAS.items() if campo(corpo, "Área").lower().startswith(chave)), None)
    area_atual = sorted(e for e in etiquetas if e.startswith("area: "))
    if area and area not in etiquetas:
        por.append(area)
    if area or area_atual:
        etq = area or area_atual[0]
        feito.append(f"**Área:** {NOME_DA_AREA.get(etq, etq.removeprefix('area: '))} (`{etq}`)")

    afetada = versao(campo(corpo, "Versão do programa")) if tipo == "bug" else None
    if afetada:
        etq = f"affects: {afetada}"
        if etq not in etiquetas:
            por.append(etq)
        feito.append(f"**Versão afetada:** {afetada}")

    marco = issue.get("milestone")
    novo_marco = None
    if marco is None:
        abertos = gh(f"repos/{repo}/milestones?state=open&per_page=100")
        if abertos:
            novo_marco = min(abertos, key=lambda m: numero_da_versao(m["title"]))
            feito.append(f"**Marco:** {novo_marco['title']}, a próxima versão")
        else:
            feito.append("**Marco:** não há versão aberta; fica sem marco")
    else:
        feito.append(f"**Marco:** {marco['title']}")

    responsaveis = [a["login"] for a in issue["assignees"]]
    atribuir = not responsaveis
    feito.append(f"**Responsável:** {dono if atribuir else responsaveis[0]}")

    relatorio = (
        f"{MARCA}\n### Triagem automática\n\n"
        + "\n".join(f"- {linha}" for linha in feito)
        + "\n\nA classificação pode ser corrigida à mão; esta nota se atualiza quando a issue é editada. "
        f"O andamento de cada versão está no [roadmap](https://github.com/{repo}/issues?q=is%3Aissue+label%3Aroadmap)."
    )
    print(relatorio.replace(MARCA + "\n", ""))
    print(f"\netiquetas a pôr: {por or 'nenhuma'}; a tirar: {tirar or 'nenhuma'}")
    if not aplicar:
        return

    existentes = {e["name"] for e in gh(f"repos/{repo}/labels?per_page=100")}
    for etq in por:
        if etq not in existentes:
            cor = "fbca04" if etq == SEM_TIPO else "1d76db" if etq.startswith("area: ") else "c5def5"
            gh(f"repos/{repo}/labels", "-f", f"name={etq}", "-f", f"color={cor}")
    if por:
        gh(f"repos/{repo}/issues/{numero}/labels", "--input", "-", entrada=json.dumps({"labels": por}))
    for etq in tirar:
        subprocess.run(["gh", "api", "-X", "DELETE", f"repos/{repo}/issues/{numero}/labels/{etq}"], capture_output=True)
    mudanca = {}
    if novo_marco:
        mudanca["milestone"] = novo_marco["number"]
    if atribuir:
        mudanca["assignees"] = [dono]
    if mudanca:
        gh("-X", "PATCH", f"repos/{repo}/issues/{numero}", "--input", "-", entrada=json.dumps(mudanca))
    comentarios = gh("--paginate", f"repos/{repo}/issues/{numero}/comments")
    meu = next((c for c in comentarios if c["user"]["login"] == "github-actions[bot]" and c["body"].startswith(MARCA)), None)
    if meu:
        gh("-X", "PATCH", f"repos/{repo}/issues/comments/{meu['id']}", "--input", "-", entrada=json.dumps({"body": relatorio}))
    else:
        gh(f"repos/{repo}/issues/{numero}/comments", "--input", "-", entrada=json.dumps({"body": relatorio}))


if __name__ == "__main__":
    main()
