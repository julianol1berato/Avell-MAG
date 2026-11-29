#!/usr/bin/env python3
"""Escreve o roadmap: cada versão em andamento, com o objetivo, o progresso e as issues por tipo.

O roadmap é uma issue fixada, com a etiqueta "roadmap", que a esteira reescreve quando uma issue
ou um marco muda. Rodando à mão, mostra o texto; com --aplicar, grava na issue (e a cria, se
ainda não existir). Precisa do gh autenticado.
Uso: scripts/roadmap.py [--aplicar]
"""
import json
import os
import re
import subprocess
import sys

TIPOS = [("bug", "Defeitos"), ("enhancement", "Melhorias"), ("task", "Tarefas internas")]
AREAS = {"keys": "teclas", "lighting": "iluminação", "macros": "macros", "profiles": "perfis e cópia", "device": "dispositivo", "install": "instalação", "cli": "linha de comando"}
FORA = {"release", "roadmap"}
TITULO = "Roadmap: o que vem em cada versão"


def gh(*args, entrada=None):
    r = subprocess.run(["gh", "api", *args], capture_output=True, text=True, input=entrada)
    if r.returncode != 0:
        sys.exit(f"gh api {' '.join(args)}: {r.stderr.strip()}")
    return json.loads(r.stdout) if r.stdout.strip() else None


def numero_da_versao(titulo):
    return tuple(int(p) for p in re.findall(r"\d+", titulo)[:3])


def barra(feitas, total):
    if total == 0:
        return "sem itens ainda"
    cheias = round(10 * feitas / total)
    return f"`{'█' * cheias}{'░' * (10 - cheias)}` {feitas} de {total} concluídos"


def linha(issue):
    etiquetas = [e["name"] for e in issue["labels"]]
    area = next((e.removeprefix("area: ") for e in etiquetas if e.startswith("area: ")), None)
    area = AREAS.get(area, area)
    afeta = next((e.removeprefix("affects: ") for e in etiquetas if e.startswith("affects: ")), None)
    notas = [n for n in (area, f"afeta a {afeta}" if afeta else None) if n]
    caixa = "x" if issue["state"] == "closed" else " "
    titulo = re.sub(r"^\[[^\]]+\]:\s*", "", issue["title"])
    return f"- [{caixa}] #{issue['number']} {titulo}" + (f" ({', '.join(notas)})" if notas else "")


def secao(issues):
    partes = []
    classificadas = set()
    for etiqueta, titulo in TIPOS:
        do_tipo = [i for i in issues if etiqueta in {e["name"] for e in i["labels"]}]
        classificadas.update(i["number"] for i in do_tipo)
        if do_tipo:
            partes.append(f"**{titulo}**\n\n" + "\n".join(linha(i) for i in do_tipo))
    resto = [i for i in issues if i["number"] not in classificadas]
    if resto:
        partes.append("**Sem classificação**\n\n" + "\n".join(linha(i) for i in resto))
    return "\n\n".join(partes)


def main():
    aplicar = "--aplicar" in sys.argv
    repo = os.environ.get("GITHUB_REPOSITORY") or subprocess.run(
        ["gh", "repo", "view", "--json", "nameWithOwner", "--jq", ".nameWithOwner"], capture_output=True, text=True
    ).stdout.strip()
    todas = [
        i
        for i in gh("--paginate", f"repos/{repo}/issues?state=all&per_page=100")
        if "pull_request" not in i and not ({e["name"] for e in i["labels"]} & FORA)
    ]
    marcos = sorted(gh(f"repos/{repo}/milestones?state=open&per_page=100"), key=lambda m: numero_da_versao(m["title"]))
    texto = [
        "O que está planejado para cada versão. Esta página é escrita pela esteira, a partir das issues e",
        "dos marcos: para mudar o que aparece aqui, mude a issue. Como as versões são decididas:",
        f"[docs/versoes.md](https://github.com/{repo}/blob/main/docs/versoes.md).",
    ]
    for i, marco in enumerate(marcos):
        do_marco = [x for x in todas if x.get("milestone") and x["milestone"]["number"] == marco["number"]]
        feitas = sum(1 for x in do_marco if x["state"] == "closed")
        objetivo = (marco.get("description") or "").strip().split("\n\n")[0] or "Objetivo ainda não escrito."
        texto += ["", f"## {marco['title']}" + (" (a próxima)" if i == 0 else ""), "", objetivo, "", barra(feitas, len(do_marco))]
        if do_marco:
            texto += ["", secao(do_marco)]
    sem_marco = [x for x in todas if x["state"] == "open" and not x.get("milestone")]
    if sem_marco:
        texto += ["", "## Sem versão definida", "", secao(sem_marco)]
    publicadas = gh(f"repos/{repo}/releases?per_page=5")
    if publicadas:
        texto += ["", "## Já publicadas", ""]
        texto += [f"- [{r['tag_name'].lstrip('v')}]({r['html_url']}), em {r['published_at'][:10]}" for r in publicadas]
        texto += [f"- [todas as versões](https://github.com/{repo}/releases) e o [CHANGELOG.md](https://github.com/{repo}/blob/main/CHANGELOG.md)"]
    corpo = "\n".join(texto) + "\n"
    print(corpo)
    if not aplicar:
        return
    existente = gh(f"repos/{repo}/issues?labels=roadmap&state=open&per_page=1")
    if existente:
        if existente[0].get("body") != corpo:
            gh("-X", "PATCH", f"repos/{repo}/issues/{existente[0]['number']}", "--input", "-", entrada=json.dumps({"body": corpo}))
        print(f"roadmap: issue #{existente[0]['number']}", file=sys.stderr)
    else:
        if "roadmap" not in {e["name"] for e in gh(f"repos/{repo}/labels?per_page=100")}:
            gh(f"repos/{repo}/labels", "-f", "name=roadmap", "-f", "color=5319e7", "-f", "description=A página do que vem em cada versão, escrita pela esteira")
        nova = gh(f"repos/{repo}/issues", "--input", "-", entrada=json.dumps({"title": TITULO, "body": corpo, "labels": ["roadmap"]}))
        print(f"roadmap criado: issue #{nova['number']}", file=sys.stderr)


if __name__ == "__main__":
    main()
