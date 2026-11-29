#!/usr/bin/env bash
# Confere o que dá para conferir sozinho numa issue de "Publicar a versão" e escreve o relatório:
# o marco, a esteira da main, o CHANGELOG.md, o número nos arquivos e o andamento da lista da
# issue. É o que a esteira comenta na issue; rodando à mão, mostra o relatório na tela.
# Uso: scripts/relatorio-da-versao.sh NUMERO-DA-ISSUE [--comentar]
#   (precisa do gh autenticado; lê CHANGELOG.md e Cargo.toml da pasta atual)
set -euo pipefail
NUMERO="${1:?uso: scripts/relatorio-da-versao.sh NUMERO-DA-ISSUE [--comentar]}"
R="${GITHUB_REPOSITORY:-$(gh repo view --json nameWithOwner --jq .nameWithOwner)}"
sim="✅" nao="❌" falta=0
linhas=()
item() { linhas+=("| $1 | $2 | $3 |"); [ "$1" = "$sim" ] || falta=$((falta + 1)); }

issue="$(gh api "repos/$R/issues/$NUMERO")"
titulo="$(jq -r .title <<< "$issue")"
corpo="$(jq -r '.body // ""' <<< "$issue")"
marco="$(jq -r '.milestone.number // empty' <<< "$issue")"
versao="$(grep -o -E '[0-9]+\.[0-9]+\.[0-9]+' <<< "$titulo" | head -1 || true)"

if [ -z "$versao" ]; then
    item "$nao" "Versão" "O título da issue não diz o número (ex.: \"Publicar a versão 0.2.0\")"
fi

if [ -z "$marco" ]; then
    item "$nao" "Marco" "A issue não está num marco"
else
    nome_do_marco="$(jq -r .milestone.title <<< "$issue")"
    abertos="$(gh api --paginate "repos/$R/issues?milestone=$marco&state=open&per_page=100" --jq ".[] | select(.number != $NUMERO) | \"#\(.number)\"" | paste -sd' ' -)"
    if [ -z "$abertos" ]; then
        item "$sim" "Marco" "Tudo do marco $nome_do_marco foi concluído"
    else
        item "$nao" "Marco" "Ainda abertos no marco $nome_do_marco: $abertos"
    fi
fi

esteira="$(gh api "repos/$R/actions/workflows/ci.yml/runs?branch=main&per_page=1" --jq '.workflow_runs[0] | "\(.status) \(.conclusion) \(.head_sha[:7])"')"
read -r estado resultado commit <<< "$esteira"
if [ "$estado" = completed ] && [ "$resultado" = success ]; then
    item "$sim" "Esteira da main" "Verde no commit \`$commit\`"
elif [ "$estado" != completed ]; then
    item "$nao" "Esteira da main" "Ainda rodando no commit \`$commit\`"
else
    item "$nao" "Esteira da main" "Terminou com \"$resultado\" no commit \`$commit\`"
fi

nos_arquivos="$(grep -m1 '^version' Cargo.toml | cut -d'"' -f2)"
pendentes="$(awk '/^## Próxima versão/ {dentro=1; next} /^## / {dentro=0} dentro && /^- /' CHANGELOG.md | wc -l)"
if [ -n "$versao" ] && grep -q "^## $versao " CHANGELOG.md && [ "$nos_arquivos" = "$versao" ]; then
    topicos="$(awk -v v="$versao" 'index($0, "## " v " ") == 1 {dentro=1; next} /^## / {dentro=0} dentro && /^- /' CHANGELOG.md | wc -l)"
    item "$sim" "Versão preparada" "O \`CHANGELOG.md\` tem a seção $versao, com $topicos tópicos, e os arquivos dizem $nos_arquivos"
    [ "$pendentes" = 0 ] || item "$nao" "Tópicos de fora" "Há $pendentes tópicos em \"Próxima versão\" que não entraram na $versao"
else
    item "$nao" "Versão preparada" "Falta rodar \`scripts/preparar-versao.sh ${versao:-X.Y.Z}\`: os arquivos dizem $nos_arquivos e há $pendentes tópicos em \"Próxima versão\""
fi

marcados="$(grep -c -i -E '^\s*- \[x\]' <<< "$corpo" || true)"
em_aberto="$(grep -c -E '^\s*- \[ \]' <<< "$corpo" || true)"
if [ "$((marcados + em_aberto))" = 0 ]; then
    item "$nao" "Lista da issue" "A issue não tem itens para marcar"
elif [ "$em_aberto" = 0 ]; then
    item "$sim" "Lista da issue" "Os $marcados itens estão marcados"
else
    item "$nao" "Lista da issue" "$marcados de $((marcados + em_aberto)) itens marcados; faltam $em_aberto"
fi

if [ "$falta" = 0 ]; then
    conclusao="**Nada impede a tag** pelo que a esteira consegue ver. Criar a tag continua sendo decisão do mantenedor."
else
    conclusao="**Ainda não é hora da tag:** $falta item(ns) acima em aberto."
fi
marca="<!-- mag82-relatorio-da-versao -->"
relatorio="$(printf '%s\n## O que a esteira conferiu para a versão %s\n\n| | O quê | Situação |\n|---|---|---|\n%s\n\n%s\n\nO teste no teclado de verdade a esteira não vê: vale o que está marcado na lista. Para refazer esta conta, edite a issue ou comente `/conferir`.\n' "$marca" "${versao:-?}" "$(printf '%s\n' "${linhas[@]}")" "$conclusao")"

if [ "${2:-}" != "--comentar" ]; then
    printf '%s\n' "$relatorio"
    exit 0
fi
existente="$(gh api --paginate "repos/$R/issues/$NUMERO/comments" --jq ".[] | select(.user.login == \"github-actions[bot]\" and (.body | startswith(\"$marca\"))) | .id" | head -1)"
if [ -n "$existente" ]; then
    gh api -X PATCH "repos/$R/issues/comments/$existente" -f body="$relatorio" --jq .html_url
else
    gh api "repos/$R/issues/$NUMERO/comments" -f body="$relatorio" --jq .html_url
fi
