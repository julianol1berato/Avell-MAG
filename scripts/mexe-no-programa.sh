#!/usr/bin/env bash
# Diz se uma lista de arquivos mudados (um por linha, na entrada) mexe no programa ou no que o
# testa. Sai com 0 e mostra os arquivos se mexe; sai com 1 se não. É o que decide se um pull
# request passa pela esteira inteira e precisa do comprovante, ou só pelas conferências leves.
# Na dúvida a resposta é "mexe": a lista abaixo é fechada, e só o que NÃO casa com ela é dispensado.
# Uso: git diff --name-only main... | scripts/mexe-no-programa.sh
set -euo pipefail
DO_PROGRAMA='^(crates/|packaging/|data/|udev/|Cargo\.toml$|Cargo\.lock$|\.github/workflows/|scripts/(verificar|teste-interface|teste-fumaca|instalar-local|mexe-no-programa)\.sh$)'
grep -E "$DO_PROGRAMA"
