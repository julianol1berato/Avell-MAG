# Novidades de cada versão

O que mudou em cada versão, da mais nova para a mais antiga. O que já está pronto e ainda não foi
publicado fica em "Próxima versão". Como as versões são decididas: [docs/versoes.md](docs/versoes.md).

## Próxima versão

- Repositório de pacotes para Ubuntu, Debian e Fedora: com ele adicionado, as versões novas chegam pelas atualizações do sistema. Os pacotes e os índices são assinados.
- Troca automática: em sessões X11, as regras podem valer só com a janela do programa em foco, e o teclado volta ao perfil de antes quando você passa para outra janela.
- Troca automática: uma regra pode usar um arquivo de configuração no lugar de um perfil, então cada programa pode ter a sua, sem o limite dos quatro perfis do teclado.
- As teclas F13 a F24 saíram das listas de funções: o MAG82 não as tem, e quase nenhum programa as usa.
- Calibração: o texto de abertura do diálogo não aparece mais todo selecionado.
- Atuação: o botão "Repetir o último ajuste" aplica em outras teclas o valor que você acabou de gravar, sem digitar de novo.

## 0.2.0 - 2026-11-29

- Cópia da configuração: o perfil inteiro pode ser salvo num arquivo e trazido de volta, com conferência do que muda antes de gravar e opção de desfazer (Dispositivo → Cópia da configuração, ou `mag82 exportar` e `mag82 importar`).
- Predefinições nos pares e nas teclas avançadas: SOCD em A/D ou W/S, Caps Lock que é Esc no toque e Ctrl ao segurar, W que anda sem segurar ou corre ao apertar até o fundo.
- Macros: os passos podem ser digitados. Um diálogo capta as teclas apertadas e soltas, com as pausas se você quiser, e elas entram na lista para conferir antes de gravar.
- Tecla com modificadores montada na tela: nos modos Funções e Com Fn, a linha "Junto com" põe Ctrl, Shift, Alt ou Super junto com a tecla escolhida (ex.: Ctrl + C).
- Troca automática de perfil: o teclado muda de perfil quando um programa ou jogo da sua lista abre e volta quando ele fecha (Dispositivo → Perfil, ou `mag82 automatico`). Vem desligada. A lista para escolher mostra um nome por programa aberto.
- As cores fixas valem em todos os perfis, e o programa agora diz isso: na tela, na confirmação da importação e no arquivo da cópia, onde elas têm seções próprias, separadas das luzes do perfil.
- Com a luz das teclas ou da lateral desligada, gravar uma cor fixa apagava as outras cores fixas, e a cópia da configuração saía sem elas. Agora o programa enxerga as cores fixas mesmo com a luz desligada.

## 0.1.6 - 2026-11-28

- Mais funções para as teclas: teclado numérico, F13 a F24, funções de mouse e atalhos prontos, como Super + D e Ctrl + Shift + Esc.
- Tecla com modificadores pela linha de comando: `mag82 remapear f9 ctrl+c`.
- Tecla com função trocada fica marcada em todos os modos, com o desenho da função ao lado do nome.
- Curso ao vivo mostra as zonas mortas da tecla, com as medidas em milímetros.
- A tela é conferida ao voltar para a janela: se algo mudou no teclado por fora, o programa percebe.
- Linha de comando pelo nome (`insert -> abrir-a-calculadora`), e `mag82 funcoes` lista os nomes.
- As listas das teclas avançadas só oferecem o que o teclado aceita, e uma recusa dele vira uma mensagem que explica o motivo.
- O par RS acompanha o remapeamento das suas teclas, como o SOCD.
- Janela mínima de 800 × 800.

## 0.1.5 - 2026-11-27

- Macros: sequências de teclas que o teclado executa sozinho, montadas na página Macros e ligadas a qualquer tecla.
- Teclas avançadas: dupla função, contínuo, multiponto, ao soltar e RS, além do DKS e do SOCD.
- Curso ao vivo: no modo Atuação, a tela mostra o quanto a tecla afunda e onde fica o ponto de atuação.
- Teclado simulado: o programa inteiro abre sem o teclado, com `MAG82_SIMULADO=1`.
- Páginas de manual: `man mag82` e `man mag82-gui`.
- Página Teclas mais limpa: seletor de modos centralizado, e Remapear e Atalhos Fn juntos em Funções.
- Janela mínima de 800 × 600.

## 0.1.4 - 2026-11-27

- A demonstração da luz lateral mostra as duas barras ao lado do teclado, e os LEDs ficam em duas colunas, na ordem em que estão no teclado.
- Janela Sobre nova, com o letreiro MAG82.
- A linha de modos e o painel da página Teclas não mudam mais de tamanho ao trocar de modo.
- Trocar de Competitivo para Digitação não deixa mais valores da predefinição anterior na tela, e as zonas mortas de cada tecla são preservadas.
- Voltar uma tecla ou um LED ao efeito funciona também no modo "Só as cores fixas".

## 0.1.3 - 2026-11-26

- DKS: até quatro funções na mesma tecla, acionadas em pontos diferentes do curso.
- A lista "Cor do efeito" mostra a cor ao lado do nome.
- Atalhos com nome: Fn + F3 aparece como "Alternar entre janelas (Alt + Tab)".
- O `.rpm` é feito no Fedora 43 e testado no 43, no 44 e no mais recente.
- Gravações só terminam quando o teclado confirma, e a janela mostra "Gravando…" enquanto espera.
- Remapear uma tecla de um par SOCD atualiza o par.
- O seletor de modos cabe na janela mínima.

## 0.1.2 - 2026-11-26

- Janela de atualização redesenhada: as novidades aparecem em lista, com os botões organizados embaixo.

## 0.1.1 - 2026-11-26

- Atualizações: o programa avisa quando sai uma versão nova e instala com um clique. Dá para desligar em Dispositivo → Atualizações.
- Iluminação em duas abas: Teclas e Lateral.
- A lista "Cor do efeito" mostra "Vermelho", "Verde", "Âmbar" em vez de "Cor 1" a "Cor 7".
- `mag82 paleta --lateral` mostra e troca a paleta da luz lateral.

## 0.1.0 - 2026-11-26

- Atuação, Rapid Trigger e zonas mortas por tecla, com predefinições.
- Remapeamento, atalhos com a tecla Fn, SOCD e cor fixa por tecla.
- Efeitos e paleta das teclas e da faixa lateral, com demonstração ao vivo.
- Perfis, taxa de resposta e calibração com registro.
- Linha de comando (`mag82`) com tudo o que a interface faz.
