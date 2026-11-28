# Novidades de cada versão

O que mudou para quem usa o programa, da versão mais nova para a mais antiga. As mudanças que
ainda não saíram numa versão ficam em [`novidades/`](novidades/), uma nota por mudança, e entram
aqui quando a versão é preparada. Como as versões são decididas: [docs/versoes.md](docs/versoes.md).

## [0.1.6] - 2026-11-28

### Novo

- Mais funções para as teclas: teclado numérico, F13 a F24, funções de mouse e atalhos prontos, como Super + D e Ctrl + Shift + Esc.
- Tecla com modificadores pela linha de comando: `mag82 remapear f9 ctrl+c`.
- Tecla com função trocada fica marcada em todos os modos, com o desenho da função ao lado do nome.
- Curso ao vivo mostra as zonas mortas da tecla, com as medidas em milímetros.
- A tela é conferida ao voltar para a janela: se algo mudou no teclado por fora, o programa percebe.
- Linha de comando pelo nome (`insert -> abrir-a-calculadora`), e `mag82 funcoes` lista os nomes.

### Mudou

- As listas das teclas avançadas só oferecem o que o teclado aceita, e uma recusa dele vira uma mensagem que explica o motivo.
- O par RS acompanha o remapeamento das suas teclas, como o SOCD.
- Janela mínima de 800 × 800.

## [0.1.5] - 2026-11-27

### Novo

- Macros: sequências de teclas que o teclado executa sozinho, montadas na página Macros e ligadas a qualquer tecla.
- Teclas avançadas: dupla função, contínuo, multiponto, ao soltar e RS, além do DKS e do SOCD.
- Curso ao vivo: no modo Atuação, a tela mostra o quanto a tecla afunda e onde fica o ponto de atuação.
- Teclado simulado: o programa inteiro abre sem o teclado, com `MAG82_SIMULADO=1`.
- Páginas de manual: `man mag82` e `man mag82-gui`.

### Mudou

- Página Teclas mais limpa: seletor de modos centralizado, e Remapear e Atalhos Fn juntos em Funções.
- Janela mínima de 800 × 600.

## [0.1.4] - 2026-11-27

### Mudou

- A demonstração da luz lateral mostra as duas barras ao lado do teclado, e os LEDs ficam em duas colunas, na ordem em que estão no teclado.
- Janela Sobre nova, com o letreiro MAG82.
- A linha de modos e o painel da página Teclas não mudam mais de tamanho ao trocar de modo.

### Corrigido

- Trocar de Competitivo para Digitação não deixa mais valores da predefinição anterior na tela, e as zonas mortas de cada tecla são preservadas.
- Voltar uma tecla ou um LED ao efeito funciona também no modo "Só as cores fixas".

## [0.1.3] - 2026-11-26

### Novo

- DKS: até quatro funções na mesma tecla, acionadas em pontos diferentes do curso.
- A lista "Cor do efeito" mostra a cor ao lado do nome.
- Atalhos com nome: Fn + F3 aparece como "Alternar entre janelas (Alt + Tab)".
- O `.rpm` é feito no Fedora 43 e testado no 43, no 44 e no mais recente.

### Corrigido

- Gravações só terminam quando o teclado confirma, e a janela mostra "Gravando…" enquanto espera.
- Remapear uma tecla de um par SOCD atualiza o par.
- O seletor de modos cabe na janela mínima.

## [0.1.2] - 2026-11-26

### Mudou

- Janela de atualização redesenhada: as novidades aparecem em lista, com os botões organizados embaixo.

## [0.1.1] - 2026-11-26

### Novo

- Atualizações: o programa avisa quando sai uma versão nova e instala com um clique. Dá para desligar em Dispositivo → Atualizações.
- Iluminação em duas abas: Teclas e Lateral.
- A lista "Cor do efeito" mostra "Vermelho", "Verde", "Âmbar" em vez de "Cor 1" a "Cor 7".
- `mag82 paleta --lateral` mostra e troca a paleta da luz lateral.

## [0.1.0] - 2026-11-26

Primeira versão.

- Atuação, Rapid Trigger e zonas mortas por tecla, com predefinições.
- Remapeamento, atalhos com a tecla Fn, SOCD e cor fixa por tecla.
- Efeitos e paleta das teclas e da faixa lateral, com demonstração ao vivo.
- Perfis, taxa de resposta e calibração com registro.
- Linha de comando (`mag82`) com tudo o que a interface faz.
