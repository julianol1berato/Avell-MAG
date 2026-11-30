<h1 align="center">MAG82 para Linux</h1>

<p align="center">
  <b>O configurador que faltava para o Avell Volcano's MAG82 no Linux.</b><br>
  Atuação, Rapid Trigger, remapeamento, atalhos Fn, macros, SOCD, DKS, RGB, perfis e calibração.<br>
  Nativo, em GTK 4, sem root.
</p>

<p align="center">
  <a href="LICENSE"><img alt="Licença MIT" src="https://img.shields.io/badge/licen%C3%A7a-MIT-2ea44f"></a>
  <img alt="Plataforma: Linux" src="https://img.shields.io/badge/plataforma-Linux-1793d1?logo=linux&logoColor=white">
  <a href="https://github.com/julianol1berato/Avell-MAG/releases"><img alt="Pacotes .deb e .rpm" src="https://img.shields.io/badge/pacotes-.deb%20%7C%20.rpm-e66100"></a>
  <img alt="Interface em GTK 4 e libadwaita" src="https://img.shields.io/badge/interface-GTK%204%20%2B%20libadwaita-613583">
</p>

<p align="center">
  <img src="docs/img/hero.png" width="900" alt="MAG82 para Linux: a página Teclas com o curso ao vivo e, atrás, a de Iluminação com a demonstração">
</p>

O **Avell Volcano's MAG82** é um ótimo teclado magnético, mas o aplicativo dele só existe para
Windows. Este projeto resolve isso: uma interface gráfica e uma linha de comando nativas para
configurar o teclado no Linux.

> Projeto independente, mantido pela comunidade. **Sem vínculo com a Avell.**
> O programa grava configurações no teclado; use por sua conta.

**Tem um MAG82 e usa Linux?** [Instale](#instalação), use e conte como foi.
Ainda não tem o teclado? Dá para [conhecer o programa com um simulado](#desenvolvimento).
Cada relato, de problema ou de "funcionou aqui", ajuda o próximo que chegar.

## Um passeio pelas telas

<p align="center">
  <img src="docs/img/tour.gif" width="820" alt="Passeio animado pelas telas: Atuação com o curso ao vivo, Funções, Cor fixa, Pares, Teclas avançadas, Iluminação, Macros e Dispositivo">
</p>

Quatro páginas, tudo à mão:

- **Teclas**: clique (ou arraste) no teclado, escolha o que mudar, aplique.
- **Iluminação**: luz das teclas e da faixa lateral, com o resultado na tela.
- **Macros**: sequências de teclas gravadas no teclado, montadas passo a passo ou digitando.
- **Dispositivo**: perfis e troca automática, cópia da configuração, taxa de resposta e calibração.

O programa percebe sozinho quando o teclado é conectado, desconectado ou troca de perfil. Se
outro programa mudar o teclado (o configurador web, a linha de comando), a tela se atualiza
quando você volta para a janela.
E a interface só mostra o que o teclado confirmou.

## O que ele faz

<p align="center">
  <img src="docs/img/teclado-rgb.svg" width="620" alt="Ilustração animada do teclado com uma onda RGB">
</p>

### O curso da tecla, ao vivo

<p align="center">
  <img src="docs/img/curso-ao-vivo.gif" width="820" alt="A tecla W sendo apertada: a barra acompanha o curso, laranja antes do ponto de atuação e verde depois, e a tecla se enche no desenho">
</p>

Num teclado magnético, cada tecla sabe o quanto está afundada. Com o **curso ao vivo** ligado, a
barra acompanha o dedo em milímetros: laranja enquanto a tecla ainda não atuou, verde depois do
ponto de atuação, com as zonas mortas riscadas nas pontas. Dá para ver onde a tecla dispara antes
de mexer em qualquer ajuste.

<table>
  <tr>
    <td width="50%" valign="top">
      <img src="docs/img/recurso-atuacao.png" alt="Painel de atuação com predefinições, ponto de atuação e Rapid Trigger">
      <h3>Atuação e Rapid Trigger</h3>
      Ponto de atuação, Rapid Trigger e zonas mortas, em milímetros.<br>
      Por tecla ou em lote, e um clique repete o último ajuste em outras teclas.<br>
      Predefinições prontas: competitivo, digitação e padrão de fábrica.
    </td>
    <td width="50%" valign="top">
      <img src="docs/img/recurso-atalhos-fn.png" alt="Teclado mostrando o atalho Fn de cada tecla">
      <h3>Funções e atalhos com Fn</h3>
      Os 31 atalhos de fábrica aparecem no próprio teclado.<br>
      Mude qualquer um, ou crie os seus.<br>
      Troque o que cada tecla envia, com Ctrl, Shift, Alt ou Super junto se quiser, e volte ao
      padrão quando quiser.
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <img src="docs/img/recurso-iluminacao.png" alt="Demonstração ao vivo do efeito de luz nas teclas e na faixa lateral">
      <h3>Iluminação com demonstração ao vivo</h3>
      Efeito, brilho, velocidade, sentido e paleta de sete cores.<br>
      A demonstração mostra o que o teclado está fazendo agora.<br>
      Cor fixa por tecla, por cima do efeito.
    </td>
    <td width="50%" valign="top">
      <img src="docs/img/recurso-dispositivo.png" alt="Página do dispositivo com o nome do perfil, a troca automática e a cópia da configuração">
      <h3>Perfis e cópia da configuração</h3>
      Quatro perfis, com nome, e troca automática conforme o programa aberto.<br>
      Salve o perfil inteiro num arquivo e traga de volta.<br>
      Taxa de resposta, modelo e firmware do teclado.
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <img src="docs/img/recurso-lateral.png" alt="Ajustes da luz lateral e editor de cor por LED">
      <h3>Faixa lateral</h3>
      Efeitos, brilho e velocidade próprios.<br>
      Cor fixa por LED: clique nos LEDs e aplique.
    </td>
    <td width="50%" valign="top">
      <img src="docs/img/recurso-calibracao.png" alt="Janela de calibração das teclas">
      <h3>Calibração com registro</h3>
      Mede de novo o curso de cada tecla.<br>
      Cada tecla fica verde quando termina.<br>
      Tudo anotado em um registro, para consultar depois.
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <img src="docs/img/recurso-avancadas.png" alt="Painel de teclas avançadas com o multiponto montado por uma predefinição">
      <h3>Teclas avançadas</h3>
      DKS, dupla função, contínuo, multiponto e ao soltar, cada um com a sua explicação.<br>
      Predefinições montam os casos comuns: você confere e aplica.
    </td>
    <td width="50%" valign="top">
      <img src="docs/img/recurso-macros.png" alt="Diálogo de digitar os passos de uma macro, com a prévia da sequência">
      <h3>Macros digitadas</h3>
      Digite a sequência e o programa capta as teclas, com as pausas se você quiser.<br>
      Os passos entram na lista para conferir antes de gravar no teclado.
    </td>
  </tr>
</table>

E mais:

- **Macros**: sequências de teclas que o teclado executa sozinho, ligadas a qualquer tecla. Monte
  os passos um a um ou digite a sequência e deixe o programa captar, com ou sem as pausas.
- **Troca automática de perfil**: o teclado muda de perfil quando um programa ou jogo abre e volta
  quando ele fecha. Desligada por padrão. Veja [como funciona](#troca-automática-de-perfil).
- **Cópia da configuração**: salve o perfil inteiro num arquivo e traga de volta quando quiser, para
  guardar, copiar para outro perfil ou compartilhar. Veja [como funciona](#cópia-da-configuração).
- **SOCD** para teclas opostas (A/D, W/S): vale a última, uma delas sempre vence, ou nenhuma.
- **Teclas avançadas**: DKS (até quatro funções por ponto do curso), dupla função (toque e segurar),
  contínuo, multiponto, ao soltar e RS (entre duas teclas, vale a mais pressionada).
  Veja [o que cada uma aceita](#o-que-as-teclas-avançadas-aceitam).
- **Tecla com modificadores**: uma tecla que envia Ctrl + C, Ctrl + Shift + Esc ou outra combinação,
  montada na tela (linha "Junto com") ou pela linha de comando.
- **Predefinições** nos pares e nas teclas avançadas: SOCD em A/D ou W/S, Caps Lock que é Esc no
  toque e Ctrl ao segurar, W que anda sem segurar ou corre ao apertar até o fundo. Elas escolhem as
  teclas e preenchem a tela; você confere e aplica.
- **Linha de comando** com tudo o que a interface faz.
- **Sem root**: roda como usuário comum.

A janela se ajusta ao espaço que tiver:

<p align="center">
  <img src="docs/img/recurso-adaptavel.png" width="820" alt="As três páginas em janela estreita: Teclas, Iluminação e Dispositivo">
</p>

## Instalação

Há dois caminhos. Em qualquer um, depois é só procurar por **MAG82** no menu.

**Pelo repositório de pacotes** (as versões novas chegam com as atualizações do sistema):

```sh
# Ubuntu, Debian, Mint, Pop!_OS
sudo curl -fsSL -o /usr/share/keyrings/mag82.gpg https://julianol1berato.github.io/Avell-MAG/chave.gpg
sudo curl -fsSL -o /etc/apt/sources.list.d/mag82.sources https://julianol1berato.github.io/Avell-MAG/mag82.sources
sudo apt update && sudo apt install mag82

# Fedora
sudo curl -fsSL -o /etc/yum.repos.d/mag82.repo https://julianol1berato.github.io/Avell-MAG/mag82.repo
sudo dnf install mag82
```

Os pacotes e os índices do repositório são assinados. A impressão digital da chave é
`A399 3B47 166A DB84 C3A0 B9D1 D79F 801A 7675 5C55`, e a chave pública está também em
[`packaging/chave-publica.asc`](packaging/chave-publica.asc).

**Baixando o pacote** na [página de versões](https://github.com/julianol1berato/Avell-MAG/releases),
com dois cliques ou pelo terminal:

```sh
sudo apt install ./mag82_*.deb     # Ubuntu, Debian, Mint, Pop!_OS
sudo dnf install ./mag82-*.rpm     # Fedora
```

Duas coisas que vale saber:

- A instalação pede senha porque precisa liberar o acesso ao teclado (uma regra udev).
  **O programa roda como usuário comum, sem root.**
- Se o teclado já estava conectado e o programa reclamar de permissão, tire e ponha o cabo.

Requisitos: GTK 4.12 e libadwaita 1.5 ou mais novos.
Na prática: Ubuntu 24.04, Debian 13 e Fedora 43 em diante.

### Tamanho da tela

- **Mínimo:** a janela precisa de 800 × 800 pixels. Abaixo disso o programa não cabe; numa tela
  com menos de 800 pixels de altura (1366 × 768, por exemplo) a janela não aparece inteira.
- **Recomendado:** tela de 1920 × 1080 ou maior. A janela abre em 1020 × 880 e mostra o teclado e
  os ajustes sem precisar rolar; no tamanho mínimo os ajustes rolam abaixo do teclado.

### A partir do código

```sh
sudo apt install cargo libgtk-4-dev libadwaita-1-dev     # Ubuntu, Debian
sudo dnf install cargo gtk4-devel libadwaita-devel       # Fedora

scripts/instalar-local.sh
```

O script compila e instala tudo em `~/.local`, sem root.
A regra udev é o único passo que pede senha, e só na primeira vez.

## Atualizações

Quem instalou pelo repositório de pacotes recebe as versões novas pelas atualizações do sistema.
Além disso, ao abrir, o programa confere se saiu versão nova e avisa em uma faixa no topo da janela.
Você escolhe: **Atualizar**, **Agora não** ou **Pular esta versão**.

- Instalado por `.deb` ou `.rpm`: ele baixa o pacote e chama o instalador do sistema, que pede a senha.
- Instalado em `~/.local`: ele atualiza sozinho, sem senha.
- Todo arquivo baixado é conferido com o SHA-256 publicado antes de instalar.

A consulta vai só à página de versões do projeto no GitHub, no máximo uma vez por dia, e não envia
nenhum dado seu.
Não quer? Desligue em **Dispositivo → Atualizações**; aí o programa nunca acessa a internet.

## Linha de comando

Tudo o que a interface faz também está no terminal:

```sh
mag82 dispositivo                          # firmware e recursos
mag82 atuacao w a s d --ponto 0.5 --rt on
mag82 remapear caps lctrl
mag82 remapear f9 abrir-a-calculadora         # `mag82 funcoes` lista os nomes
mag82 remapear f10 ctrl+shift+esc             # tecla com modificadores
mag82 atalhos pgdn home                    # Fn + PgDn passa a ser Home
mag82 socd a d --modo neutro
mag82 dks caps --acao lshift:1-3 --acao w:4   # Shift do início até sair do fundo; W ao soltar
mag82 mt caps --toque esc --segura lctrl      # Esc no toque, Ctrl ao segurar
mag82 macro 1 --acoes "+lctrl c -lctrl"       # grava a macro 1
mag82 remapear f9 macro1                      # F9 passa a disparar a macro 1
mag82 cor w a s d --cor ff8800
mag82 luz --modo 1 --brilho 60
mag82 luz --lateral --modo 2
mag82 paleta 1 ff8800
mag82 taxa 1000
mag82 perfil 2
mag82 exportar meu-teclado.mag82             # salva o perfil ativo num arquivo
mag82 importar meu-teclado.mag82 --simular   # mostra o que mudaria, sem gravar
mag82 importar meu-teclado.mag82
mag82 calibrar
```

`mag82 --help` lista o resto.

## Troca automática de perfil

Em **Dispositivo → Perfil**, ligue **Trocar de perfil conforme o programa aberto** e crie as
regras: escolha um programa entre os que estão abertos e o perfil que ele usa. Quando o programa
abre, o teclado vai para o perfil dele; quando fecha, volta ao perfil de antes.

- **De fábrica, o que conta é o programa estar aberto**, não a janela estar em foco: funciona
  igual no X11 e no Wayland.
- **Só com a janela em foco:** numa sessão X11 dá para ligar essa opção, e aí o teclado volta ao
  perfil de antes quando você passa para outra janela. Precisa do `xprop` (pacote `x11-utils` no
  Ubuntu e no Debian, `xprop` no Fedora). No Wayland não há forma geral de um programa saber qual
  janela está ativa, e a opção fica apagada.
- **Mais de quatro configurações:** o teclado só guarda quatro perfis, mas uma regra pode usar um
  **arquivo de configuração** (dos que o Exportar gera) no lugar de um perfil. Na lista de perfis
  da regra nova, escolha "Um arquivo de configuração…". Quando o programa abre, o teclado vai para
  o perfil reservado aos arquivos (o 4, se você não escolher outro) e recebe a configuração do
  arquivo; o que houver nesse perfil é substituído. As cores fixas do arquivo não entram, porque
  valem em todos os perfis.
- **Com mais de um programa da lista aberto**, vale o que vem primeiro na lista.
- **Se você trocar de perfil à mão** com o programa aberto, o teclado fica onde você deixou quando
  o programa fechar.
- **Um vigia roda em segundo plano** enquanto o recurso está ligado: ele inicia com a sessão,
  confere os programas abertos a cada dois segundos e só fala com o teclado no instante da troca.
  Desligado (o padrão), nada do programa roda em segundo plano.
- Programas feitos em Python ou em script aparecem com o nome do interpretador (`python3`,
  `bash`), e jogos do Windows, com o nome do `.exe`.

Pela linha de comando:

```sh
mag82 automatico abertos          # os programas abertos, com o nome a usar
mag82 automatico regra 2 cs2      # enquanto o cs2 estiver aberto, perfil 2
mag82 automatico regra blender.mag82 blender   # ou a configuração de um arquivo
mag82 automatico foco on          # só com a janela do programa em foco (X11)
mag82 automatico ligar            # liga o recurso e inicia o vigia
mag82 automatico                  # mostra a situação e a regra em vigor
```

Os ajustes ficam em `~/.config/mag82/perfil-automatico`, e o início com a sessão, em
`~/.config/autostart/mag82-perfil-automatico.desktop`.

## Cópia da configuração

Em **Dispositivo → Cópia da configuração**, **Exportar** salva num arquivo tudo o que o perfil
ativo tem: atuação e Rapid Trigger de cada tecla, o que cada tecla envia (sozinha e com Fn), teclas
avançadas, macros, efeitos de luz e paletas. Leva também as cores fixas das teclas e da faixa
lateral, que não são do perfil: o teclado guarda um conjunto só, que vale em todos. Ficam de fora o
nome do perfil, a taxa de resposta e a calibração.

**Importar** lê um arquivo desses e mostra o que muda antes de gravar. Só o que for diferente é
gravado, no perfil que estiver ativo, e no fim o programa relê o teclado para conferir que ficou
igual ao arquivo. A configuração de antes fica guardada em
`~/.local/state/mag82/antes-da-ultima-importacao.mag82`, e o aviso de "Configuração importada" tem
um botão **Desfazer**.

Para copiar de um perfil para outro: exporte, troque de perfil e importe. Como as cores fixas
valem em todos os perfis, importar um arquivo com outras cores fixas muda as de todos; a tela de
confirmação avisa. Para não mexer nelas, apague do arquivo as seções `[cores-teclas]` e
`[cores-lateral]`.

O arquivo é texto simples e pode ser editado. Ele é dividido em seções (`[atuacao]`, `[funcoes]`,
`[avancadas]`, `[macros]`, `[luz-teclas]`, `[luz-lateral]`, `[cores-teclas]`, `[cores-lateral]`): cada seção presente vale por inteiro, e
uma seção apagada deixa aquela parte do teclado como está. Um arquivo só com `[luz-teclas]`, por
exemplo, muda só a luz das teclas. O programa só grava funções que conhece: um arquivo que peça
outra coisa é recusado antes de qualquer gravação.

## O que as teclas avançadas aceitam

O teclado só aceita **teclas comuns** dentro de uma função avançada. Vale para todos os tipos e
para todas as vagas de cada um:

| Função | DKS | Multiponto | Dupla função | Contínuo | Ao soltar | Pares (SOCD e RS) |
|---|:-:|:-:|:-:|:-:|:-:|:-:|
| Letras, números, F1 a F12, setas, Enter, Espaço… | sim | sim | sim | sim | sim | sim |
| Ctrl, Shift, Alt e Super (dos dois lados) | sim | sim | sim | sim | sim | sim |
| Tecla com Ctrl, Shift, Alt ou Super junto (ex.: Ctrl + D) | não | não | não | não | não | não |
| Mouse (botões, movimento e roda) | não | não | não | não | não | não |
| Multimídia (volume, faixas, player, navegador…) | não | não | não | não | não | não |
| Luz das teclas e luz lateral | não | não | não | não | não | não |
| Perfis, trava da tecla Super, Alt + Tab | não | não | não | não | não | não |
| Macros | não | não | não | não | não | não |

Nos pares, a "função" é o que cada uma das duas teclas envia: uma tecla remapeada para volume, por
exemplo, não entra num par.

As funções que não entram aqui continuam valendo direto na tecla (**Teclas → Funções**) e nos
atalhos com Fn. Por isso as listas do modo **Avançada** só mostram teclas comuns, e a linha de
comando recusa o resto antes de gravar, dizendo qual função não serve.

Uma tecla com modificador junto (Ctrl + D) é um caso à parte. Direto na tecla e nos atalhos com Fn
ela funciona: é como vem de fábrica o Super + D em Fn + F4, dá para montar na tela (linha "Junto
com") e a linha de comando aceita `mag82 remapear f9 ctrl+shift+esc`. Dentro de uma função avançada, não: o teclado recusa a
combinação e, numa variante do código, até grava, mas ao digitar envia só a tecla. O programa
recusa as duas, para não deixar na tecla uma função que parece uma coisa e faz outra.

As funções de mouse são o outro caso à parte: o teclado deixa gravá-las no DKS (e só nele), mas
ninguém conferiu se funcionam ali, então o programa não as oferece em nenhuma função avançada.

A tabela foi medida no teclado (firmware 0.0.2.0), função por função; as respostas estão em
[`crates/mag82/src/avancadas-medidas.txt`](crates/mag82/src/avancadas-medidas.txt) e os testes
conferem o programa contra elas.

## Calibração

Em **Dispositivo → Calibrar…**

Durante a calibração as teclas ficam vermelhas e o teclado **para de digitar**.
Aperte cada tecla até o fundo (ela fica verde) e conclua com o mouse.

Fechou o programa no meio, ou a luz caiu? Sem drama: abra de novo e ele tira o teclado do modo de
calibração sozinho.

Cada calibração fica registrada em `~/.local/state/mag82/calibracao.log`.
`mag82 registro` mostra o conteúdo.

## Limitações

- Testado só no **MAG82** (USB `1ca6:3920`, firmware 0.0.2.0).
- O teclado guarda quatro perfis. Para ter mais configurações, a troca automática aceita arquivos
  no lugar de perfis.
- A troca automática de perfil pela janela em foco só funciona em sessões X11; no Wayland ela
  vale enquanto o programa está aberto.
- As cores fixas valem em todos os perfis: é assim que o teclado as guarda.
- Não deixe o configurador web oficial aberto junto com este programa.

O resto das pendências está no [TODO.md](TODO.md).

## Contribuindo

O projeto é de quem usa. Não precisa saber programar para ajudar:

- **Use e relate.** Funcionou na sua distribuição? Travou em algum ponto? Abra uma
  [issue](https://github.com/julianol1berato/Avell-MAG/issues).
- **Teste as versões novas** antes de elas saírem.
- **Mande código** para um item do [TODO.md](TODO.md) ou para algo que faz falta para você.
- **Divulgue** para quem tem o teclado e acha que no Linux ele não tem jeito.

O [CONTRIBUTING.md](CONTRIBUTING.md) explica o caminho, do fork ao merge. Para quem usa agentes de
IA, há o [AGENTS.md](AGENTS.md). Em resumo: todo pull request que mexe no programa traz o
comprovante de que foi testado no computador de quem o fez, diz com clareza se e onde houve uso de
IA, e o código vem limpo, sem comentário sobrando. As versões saem por objetivo,
não a cada merge ([docs/versoes.md](docs/versoes.md)). O que vem na próxima está no
[roadmap](https://github.com/julianol1berato/Avell-MAG/issues?q=is%3Aissue+label%3Aroadmap), e o
que já saiu, no [CHANGELOG.md](CHANGELOG.md).

### Desenvolvimento

```sh
scripts/verificar.sh       # tudo de uma vez, com o comprovante para o pull request
cargo test                 # não precisa do teclado
scripts/teste-interface.sh # exercita todas as telas contra o teclado simulado
packaging/deb.sh           # gera dist/mag82_*.deb
packaging/rpm.sh           # gera dist/mag82-*.rpm (precisa de rpmbuild)
packaging/tar.sh           # gera dist/mag82-*.tar.gz (atualização das instalações em ~/.local)
scripts/teste-fumaca.sh    # confere um pacote instalado, sem teclado
```

As imagens desta página saem das capturas do autoteste:

```sh
MAG82_TESTE_QUADROS=90 scripts/teste-interface.sh dist/telas
scripts/imagens-do-readme.py dist/telas    # precisa do python3-pil
```

O código se divide em três partes:

- `crates/mag82`: a biblioteca que fala com o teclado
- `crates/mag82-cli`: a linha de comando
- `crates/mag82-gui`: a interface, em GTK 4 e libadwaita

**Não tem o teclado?** Dá para abrir o programa inteiro com um teclado simulado:

```sh
MAG82_SIMULADO=1 mag82-gui        # a interface, com todas as telas preenchidas
MAG82_SIMULADO=1 mag82 luz        # a linha de comando também
```

O teclado simulado responde como o de verdade e guarda o que você gravar enquanto o programa
estiver aberto. É com ele que os testes rodam, então dá para contribuir sem ter o MAG82.

## Para a Avell

Este projeto nasceu de boa-fé, por quem gosta do produto e quer vê-lo funcionando bem no Linux.

Ele não distribui nada da Avell, não mexe em firmware e não se apresenta como oficial.
O objetivo é somar: quem compra o MAG82 e usa Linux passa a ter o teclado completo.

Se a Avell quiser conversar, seja para corrigir algo, apontar um caminho melhor ou apoiar o
suporte a Linux, a porta está aberta. É só abrir uma issue ou escrever pelo
[9level.com.br](https://9level.com.br).

## Autor

Criado e mantido por **Juliano Liberato**, de Joinville - SC.

- Site: [9level.com.br](https://9level.com.br)
- GitHub: [@julianol1berato](https://github.com/julianol1berato)

## Licença

[MIT](LICENSE).
