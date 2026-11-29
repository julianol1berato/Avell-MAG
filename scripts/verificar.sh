#!/usr/bin/env bash
# Verificação completa antes de pedir o merge: compila sem avisos, clippy, testes, interface
# contra o teclado simulado e pacotes. No fim escreve o COMPROVANTE, que vai colado no pull
# request: a esteira confere que ele é do mesmo código que foi enviado.
#
# Uso: scripts/verificar.sh [--teclado] [--sem-pacotes]
#   --teclado       roda também o autoteste no teclado de verdade: GRAVA nele e restaura no fim.
#                   É para o mantenedor, antes de publicar uma versão.
#   --sem-pacotes   pula a geração dos pacotes (.deb, .tar.gz e .rpm).
#   --tudo          roda mesmo que a mudança não mexa no programa.
set -euo pipefail
RAIZ="$(cd "$(dirname "$0")/.." && pwd)"
cd "$RAIZ"
teclado=0 pacotes=1 tudo=0
for opcao in "$@"; do
    case "$opcao" in
        --teclado) teclado=1 ;;
        --sem-pacotes) pacotes=0 ;;
        --tudo) tudo=1 ;;
        *) echo "opção desconhecida: $opcao"; exit 2 ;;
    esac
done
falhou() { echo; echo "VERIFICAÇÃO FALHOU: $*"; exit 1; }

# Mudança que não mexe no programa nem no que o testa (documentação, formulários, CHANGELOG)
# não precisa de comprovante, e a esteira também pula os testes e os pacotes dela.
if [ "$tudo" = 0 ] && [ "$teclado" = 0 ] && git rev-parse --verify -q origin/main > /dev/null; then
    mudados="$({ git diff --name-only origin/main...HEAD; git status --porcelain | cut -c4-; } | sort -u)"
    if [ -n "$mudados" ] && ! printf '%s\n' "$mudados" | scripts/mexe-no-programa.sh > /dev/null; then
        echo "A mudança não mexe no programa nem no que o testa: o pull request não precisa de comprovante."
        echo "Para rodar mesmo assim: scripts/verificar.sh --tudo"
        exit 0
    fi
fi
etapa() { echo; echo "== $* =="; }
feito=()
saida="dist/verificacao"
rm -rf "$saida"
mkdir -p "$saida"
VERSAO="$(grep -m1 '^version' Cargo.toml | cut -d'"' -f2)"

# o comprovante vale para um código exato: o que está no commit, sem sobras fora dele
ARVORE="$(git rev-parse 'HEAD^{tree}')"
COMMIT="$(git rev-parse --short HEAD)"
limpo=1
[ -z "$(git status --porcelain --untracked-files=no)" ] || limpo=0

etapa "Compilar sem avisos (versão $VERSAO)"
RUSTFLAGS="-D warnings" cargo build --release --locked || falhou "não compilou, ou compilou com avisos"
feito+=("compilou sem avisos")

etapa "Análise do código (clippy)"
cargo clippy --version > /dev/null 2>&1 || falhou "falta o clippy: instale com 'rustup component add clippy'"
cargo clippy --release --all-targets --locked -- -D warnings > "$saida/clippy.txt" 2>&1 \
    || { grep -E "^(warning|error)" -A6 "$saida/clippy.txt" | head -40; falhou "o clippy apontou problemas (veja $saida/clippy.txt)"; }
feito+=("clippy sem apontamentos")

etapa "Testes unitários e de integração"
cargo test --release --locked 2>&1 | tee "$saida/testes.txt" | grep -E "^test result|FAILED|panicked|^error" || true
grep -q "^test result: FAILED\|^error" "$saida/testes.txt" && falhou "há teste falhando (veja $saida/testes.txt)"
total="$(grep "^test result: ok" "$saida/testes.txt" | sed 's/.*ok\. \([0-9]*\) passed.*/\1/' | paste -sd+ | bc)"
[ "${total:-0}" -gt 0 ] || falhou "nenhum teste rodou"
feito+=("$total testes unitários e de integração passaram")

etapa "Interface contra o teclado simulado"
scripts/teste-interface.sh "$saida/telas" > "$saida/interface.txt" 2>&1 || { tail -5 "$saida/interface.txt"; falhou "o teste da interface não passou (veja $saida/interface.txt)"; }
tail -1 "$saida/interface.txt"
telas="$(ls "$saida/telas"/*.png 2> /dev/null | wc -l)"
feito+=("interface exercitada no teclado simulado ($telas telas)")

if [ "$teclado" = 1 ]; then
    etapa "Interface no teclado de verdade (grava e restaura)"
    target/release/mag82 exportar "$saida/antes.mag82" > /dev/null || falhou "o teclado não respondeu"
    # o autoteste também importa uma configuração: o arquivo de desfazer do usuário é preservado
    guardada="${XDG_STATE_HOME:-$HOME/.local/state}/mag82/antes-da-ultima-importacao.mag82"
    [ -f "$guardada" ] && cp "$guardada" "$saida/guardada.bak"
    mkdir -p "$saida/teclado"
    MAG82_TESTE="$PWD/$saida/teclado/tela" timeout 600 target/autoteste/release/mag82-gui > "$saida/teclado.txt" 2>&1 \
        || falhou "o autoteste no teclado não rodou até o fim (veja $saida/teclado.txt)"
    if [ -f "$saida/guardada.bak" ]; then cp "$saida/guardada.bak" "$guardada"; else rm -f "$guardada"; fi
    grep -q "^restaurado: true" "$saida/teclado.txt" || falhou "o autoteste não restaurou o teclado (veja $saida/teclado.txt)"
    target/release/mag82 exportar "$saida/depois.mag82" > /dev/null
    diff -q "$saida/antes.mag82" "$saida/depois.mag82" > /dev/null \
        || falhou "o teclado não ficou como estava: compare $saida/antes.mag82 e $saida/depois.mag82"
    firmware="$(target/release/mag82 dispositivo | sed -n 's/^firmware: *//p')"
    feito+=("interface exercitada no teclado de verdade (firmware $firmware), que ficou idêntico ao que era")
else
    feito+=("teclado de verdade: fica para a versão")
fi

if [ "$pacotes" = 1 ]; then
    etapa "Gerar os pacotes da versão $VERSAO"
    gerados=()
    if command -v dpkg-deb > /dev/null; then
        packaging/deb.sh > "$saida/deb.txt" 2>&1 || falhou "o .deb não foi gerado (veja $saida/deb.txt)"
        gerados+=(dist/mag82_"$VERSAO"_*.deb)
    else
        echo "sem dpkg-deb: o .deb fica para a integração contínua"
    fi
    packaging/tar.sh > "$saida/tar.txt" 2>&1 || falhou "o .tar.gz não foi gerado (veja $saida/tar.txt)"
    gerados+=(dist/mag82-"$VERSAO"-*.tar.gz)
    if command -v rpmbuild > /dev/null; then
        packaging/rpm.sh > "$saida/rpm.txt" 2>&1 || falhou "o .rpm não foi gerado (veja $saida/rpm.txt)"
        gerados+=(dist/mag82-"$VERSAO"-*.rpm)
    else
        echo "sem rpmbuild: o .rpm é gerado no Fedora pela integração contínua"
    fi
    sha256sum "${gerados[@]}"
    feito+=("${#gerados[@]} pacote(s) da versão $VERSAO em dist/")
fi

sistema="$(. /etc/os-release 2> /dev/null && echo "$PRETTY_NAME" || uname -sr)"
{
    echo "COMPROVANTE DE VERIFICAÇÃO"
    if [ "$limpo" = 1 ]; then
        echo "código: $ARVORE (commit $COMMIT)"
    else
        echo "código: COM MUDANÇAS FORA DO COMMIT; este comprovante não vale para pull request"
    fi
    echo "onde: $sistema, $(rustc --version | cut -d' ' -f1-2)"
    for item in "${feito[@]}"; do echo "- $item"; done
} > "$saida/comprovante.txt"
echo
echo "VERIFICAÇÃO OK. Cole no pull request o que está em $saida/comprovante.txt:"
echo
cat "$saida/comprovante.txt"
[ "$limpo" = 1 ] || { echo; echo "Atenção: há mudanças fora do commit. Faça o commit e rode de novo para ter um comprovante válido."; }
