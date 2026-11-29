#!/usr/bin/env bash
# Prepara uma versão: no CHANGELOG.md, o que está em "Próxima versão" passa a ser a versão nova,
# com a data de hoje, e o número novo vai para os arquivos do projeto. Não cria tag nem publica:
# o resultado vai num pull request, e a tag é criada pelo mantenedor depois do merge.
# Uso: scripts/preparar-versao.sh 0.2.0
set -euo pipefail
RAIZ="$(cd "$(dirname "$0")/.." && pwd)"
cd "$RAIZ"
NOVA="${1:-}"
[[ "$NOVA" =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]] || { echo "uso: scripts/preparar-versao.sh X.Y.Z"; exit 2; }
ATUAL="$(grep -m1 '^version' Cargo.toml | cut -d'"' -f2)"
[ "$NOVA" != "$ATUAL" ] || { echo "a versão já é $ATUAL"; exit 1; }
grep -q "^## $NOVA " CHANGELOG.md && { echo "o CHANGELOG.md já tem a versão $NOVA"; exit 1; }
pendentes="$(awk '/^## Próxima versão/ {dentro=1; next} /^## / {dentro=0} dentro && /^- /' CHANGELOG.md | wc -l)"
[ "$pendentes" -gt 0 ] || { echo "não há nada em \"Próxima versão\" no CHANGELOG.md: sem novidade não há versão"; exit 1; }

HOJE="$(date +%Y-%m-%d)"
# a seção pendente ganha o número e a data, e uma "Próxima versão" vazia fica no lugar dela
sed -i "s/^## Próxima versão\$/## Próxima versão\n\n## $NOVA - $HOJE/" CHANGELOG.md
sed -i "0,/^version = \"$ATUAL\"/s//version = \"$NOVA\"/" Cargo.toml
sed -i "s/%{!?versao:$ATUAL}/%{!?versao:$NOVA}/" packaging/mag82.spec
sed -i "0,/<release version=\"$ATUAL\"/s//<release version=\"$NOVA\" date=\"$HOJE\"\/>\n    <release version=\"$ATUAL\"/" data/io.github.mag82linux.metainfo.xml
# o Cargo.lock acompanha o número novo
cargo update --workspace --offline > /dev/null 2>&1 || cargo update --workspace > /dev/null \
    || { echo "o Cargo.lock não foi atualizado: rode 'cargo update --workspace' e veja o erro"; exit 1; }
grep -A1 '^name = "mag82"$' Cargo.lock | grep -q "\"$NOVA\"" || { echo "o Cargo.lock não ficou com a versão $NOVA"; exit 1; }
echo "versão $ATUAL -> $NOVA preparada, com $pendentes novidades. Confira com 'git diff', rode scripts/verificar.sh --teclado e abra o pull request."
