#!/usr/bin/env bash
# Autoteste da interface contra o teclado simulado (não grava em teclado nenhum); é o que a
# integração contínua roda a cada mudança.
# Uso: scripts/teste-interface.sh [pasta-das-capturas]     (com xvfb-run e dbus-run-session, roda sem janela)
set -euo pipefail
RAIZ="$(cd "$(dirname "$0")/.." && pwd)"
cd "$RAIZ"
falhou() { echo "FALHOU: $*"; exit 1; }

cargo build --release --locked -p mag82-gui --features autoteste --target-dir target/autoteste
saida="${1:-$(mktemp -d)}"
mkdir -p "$saida"
# pasta de usuário própria: o teste não lê nem escreve a configuração de quem o roda
export HOME="$saida/home" XDG_CONFIG_HOME="$saida/home/.config" XDG_STATE_HOME="$saida/home/.local/state" \
    XDG_CACHE_HOME="$saida/home/.cache" XDG_DATA_HOME="$saida/home/.local/share"
mkdir -p "$HOME"
# com xvfb a janela não aparece para ninguém; sem ele, o teste usa a tela de quem o roda
if command -v xvfb-run >/dev/null && command -v dbus-run-session >/dev/null; then
    tela=(dbus-run-session -- xvfb-run -a -s "-screen 0 1600x1100x24" env GSK_RENDERER=cairo GTK_A11Y=none)
else
    echo "sem xvfb-run: a janela do teste vai aparecer na sua tela por cerca de um minuto"
    tela=(env)
fi
MAG82_SIMULADO=1 MAG82_TESTE="$saida/tela" timeout 300 "${tela[@]}" \
    target/autoteste/release/mag82-gui > "$saida/saida.txt" 2>&1 \
    || { cat "$saida/saida.txt"; falhou "o autoteste não rodou até o fim"; }
grep -v -e WARNING -e '^$' "$saida/saida.txt" || true

confere() { grep -q -F -- "$1" "$saida/saida.txt" || falhou "esperava no resultado: $1"; }
confere "atuação W: rt=true ponto=1500"
confere "lote: ponto W=1200 A=1200  rt_press W=500 A=300"
confere "repetir o ajuste: a tela mostra o valor da tecla=true aplicar sem editar não muda=true botão oferece=true depois de repetir=1200"
confere "zonas recusadas: topo W=200 A=200"
confere "curso ao vivo: tecla afundada vista=Some((2, 2))"
confere "curso ao vivo, legenda: zonas mortas em mm=true trecho=true"
confere "depois de Digitação: rt ao pressionar na tela=0.30 rt=false"
confere "zonas marcadas=false"
confere "cor W: Some(Rgb(255, 0, 0))"
confere "cor W removida: None"
confere "função W: a"
confere "W remapeada, dica da tecla: Some(true)"
confere 'desenhos das funções: calculadora=Some("accessories-calculator-symbolic") volume=Some("audio-volume-high-symbolic") tecla comum=None'
confere "combinação no W: gravado=0x1306 (ctrl+shift+c) linha apagada com multimídia=true relida na tela=0x1306"
confere "função W restaurada: w"
confere "Fn+Q restaurado: 0x1"
confere "socd removido: Nenhuma"
confere "dks Insert: gravado igual ao montado=true"
confere "dks removido: Nenhuma"
confere "rs A: Rs { par: (3, 3), codigos: (4, 7), atraso: 0 }"
confere "rs com A remapeada, lido do teclado: Some((Rs { par: (3, 3), codigos: (26, 7), atraso: 0 }, Rs { par: (3, 1), codigos: (7, 26), atraso: 0 }))"
confere "rs com A remapeada, na tela: Rs { par: (3, 3), codigos: (26, 7), atraso: 0 }"
confere "rs: A depois de tentar multimídia envia 0x001a"
confere "rs com A restaurada: Rs { par: (3, 3), codigos: (4, 7), atraso: 0 }"
confere "rs removido: Nenhuma"
confere "mt Insert: gravado igual ao montado=true"
confere "tgl Insert: gravado igual ao montado=true"
confere "mpt Insert: gravado igual ao montado=true"
confere "end Insert: gravado igual ao montado=true"
confere "avançadas removidas: Nenhuma"
# as listas das teclas avançadas só oferecem o que o teclado aceita, e nenhuma função especial passa
confere "funções oferecidas em 5 tipos, recusadas pelo teclado=[]"
confere "avançadas: funções especiais aceitas=[]"
confere "par com tecla de multimídia: A=Nenhuma D=Nenhuma (A envia 0x20e9)"
confere "função A restaurada: a"
confere "macro 1: gravada igual à montada=true (+lctrl c -lctrl 50ms v)"
confere "W ligada à macro 1: macro1"
confere "macro 1 de volta ao que era: true"
confere "brilho no teclado: Some(77)"
confere "depois de voltar ao efeito: []"
confere "troca por fora percebida: perfil Some(2), seletor em 2"
confere "remapeamento por fora enviado: Some(true)"
confere "antes de voltar para a janela, a tela ainda mostra: 0x0014"
confere "ao voltar para a janela, a tela mostra: 0x2192"
confere "desfeito por fora: 0x0014; sem mudança, a configuração fica igual=true"
confere "depois da falha: tela=ok brilho voltou=true edição preservada=true"
confere "reconectou sozinho: tela=ok dados=true"
# digitar os passos de uma macro: toques rápidos viram toques, as pausas são opcionais, nada é gravado
confere 'digitar passos: com pausas="+lctrl 90ms c 120ms -lctrl 690ms v 60ms" sem pausas="+lctrl c -lctrl v"'
confere "digitar passos: entraram na lista=4 diálogo fechado=true nada gravado=true"
# predefinições de pares e de teclas avançadas: montam a tela e não gravam
confere "predefinição de par 0: teclas certas=true modo=0 dá para aplicar=true"
confere "predefinição de par 1: teclas certas=true modo=0 dá para aplicar=true"
confere "predefinição avançada 0: tecla certa=true montada igual=true"
confere "predefinição avançada 1: tecla certa=true montada igual=true"
confere "predefinição avançada 2: tecla certa=true montada igual=true"
confere "predefinições: nada gravado=true"
# troca automática de perfil: os ajustes e o início com a sessão acompanham o interruptor
confere "troca automática ligada: ajuste=true regras=1 na tela=1 perfil da regra=Some(1) inicia com a sessão=true"
confere "regra com arquivo: regras=2 na tela=2 usa o perfil reservado=Some(3) arquivo ruim recusado=true"
confere "janela em foco: chave disponível como deve=true ajuste acompanha a chave=true"
confere "troca automática desligada: ajuste=false inicia com a sessão=false"
# cópia da configuração: exporta, importa um arquivo editado, desfaz e recusa o que não conhece
confere "exportação: arquivo com as seções=true"
confere "importar o que já está no teclado: sem diálogo=true"
confere "importação: diálogo lista o que muda=true Rapid Trigger do W trocou=true brilho novo=true"
confere "importação desfeita: true"
confere "cópia para outro perfil: chegou=true o outro perfil voltou ao que era=true este ficou como estava=true"
confere "arquivo com função desconhecida: recusado=true nada mudou=true"
confere "restaurado: true"
# Aviso de tela que não coube na janela. Sob o xvfb, sem gerenciador de janelas, a janela fica
# 10 px menor que o pedido em cada medida e o aviso aparece com 20 px de diferença: até aí é do
# ambiente, acima disso é a tela que cresceu.
excesso="$(sed -n 's/.*exceeds AdwApplicationWindow \(.*\)/\1/p' "$saida/saida.txt" | python3 -c '
import re, sys
pior = 0
for linha in sys.stdin:
    pedido, disponivel = [list(map(int, re.findall(r"\d+", parte))) for parte in linha.split(" px, ")[:2]]
    pior = max([pior] + [p - d for p, d in zip(pedido, disponivel)])
print(pior)')"
if [ "$excesso" -gt 20 ]; then
    grep "exceeds AdwApplicationWindow" "$saida/saida.txt" | sed 's/.*exceeds/exceeds/' | sort | uniq -c
    falhou "alguma tela não coube na janela (passou $excesso px)"
fi
telas="$(find "$saida" -maxdepth 1 -name 'tela-*.png' | wc -l)"
[ "$telas" -ge 30 ] || falhou "poucas telas desenhadas: $telas"
echo "TESTE DA INTERFACE OK ($telas telas em $saida)"
