#!/usr/bin/env bash
# Prepara uma versão: junta as notas de novidades/ no CHANGELOG.md, põe o número novo nos
# arquivos do projeto e apaga as notas usadas. Não cria tag nem publica: o resultado vai num
# pull request, e a tag é criada pelo mantenedor depois do merge.
# Uso: scripts/preparar-versao.sh 0.2.0
set -euo pipefail
RAIZ="$(cd "$(dirname "$0")/.." && pwd)"
cd "$RAIZ"
NOVA="${1:-}"
[[ "$NOVA" =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]] || { echo "uso: scripts/preparar-versao.sh X.Y.Z"; exit 2; }
ATUAL="$(grep -m1 '^version' Cargo.toml | cut -d'"' -f2)"
[ "$NOVA" != "$ATUAL" ] || { echo "a versão já é $ATUAL"; exit 1; }
notas=(novidades/*.md)
[ -e "${notas[0]}" ] || { echo "não há notas em novidades/: sem novidade não há versão"; exit 1; }
grep -q "^## \[$NOVA\]" CHANGELOG.md && { echo "o CHANGELOG.md já tem a versão $NOVA"; exit 1; }

HOJE="$(date +%Y-%m-%d)"
secao="$(mktemp)"
trap 'rm -f "$secao"' EXIT
{
    echo "## [$NOVA] - $HOJE"
    echo
    for titulo in Novo Mudou Corrigido Interno; do
        chave="$(echo "$titulo" | tr '[:upper:]' '[:lower:]')"
        itens="$(grep -h -i "^$chave:" novidades/*.md | sed "s/^[^:]*: */- /" || true)"
        [ -n "$itens" ] && printf '### %s\n\n%s\n\n' "$titulo" "$itens"
    done
} > "$secao"
grep -q "^- " "$secao" || { echo "nenhuma nota de novidades/ segue o formato 'novo:', 'mudou:', 'corrigido:' ou 'interno:'"; exit 1; }

# a seção entra logo antes da versão anterior
python3 - "$secao" <<'PY'
import sys
secao = open(sys.argv[1]).read()
texto = open("CHANGELOG.md").read()
i = texto.index("\n## [")
open("CHANGELOG.md", "w").write(texto[: i + 1] + secao + texto[i + 1 :])
PY
git rm -q novidades/*.md
sed -i "0,/^version = \"$ATUAL\"/s//version = \"$NOVA\"/" Cargo.toml
sed -i "s/%{!?versao:$ATUAL}/%{!?versao:$NOVA}/" packaging/mag82.spec
sed -i "0,/<release version=\"$ATUAL\"/s//<release version=\"$NOVA\" date=\"$HOJE\"\/>\n    <release version=\"$ATUAL\"/" data/io.github.mag82linux.metainfo.xml
# o Cargo.lock acompanha o número novo
cargo update --workspace --offline > /dev/null 2>&1 || cargo update --workspace > /dev/null \
    || { echo "o Cargo.lock não foi atualizado: rode 'cargo update --workspace' e veja o erro"; exit 1; }
grep -A1 '^name = "mag82"$' Cargo.lock | grep -q "\"$NOVA\"" || { echo "o Cargo.lock não ficou com a versão $NOVA"; exit 1; }
echo "versão $ATUAL -> $NOVA preparada. Confira com 'git diff', rode scripts/verificar.sh --teclado e abra o pull request."
