# AGENTS.md

Guia para agentes de IA (e para quem os usa) que forem trabalhar neste repositório. As regras
para pessoas estão no [CONTRIBUTING.md](CONTRIBUTING.md); aqui está o que um agente precisa saber
antes de mexer em qualquer coisa.

## O projeto

Configurador para Linux do teclado magnético Avell Volcano's MAG82 (USB `1ca6:3920`). Em Rust,
com três crates: `mag82` (biblioteca que conversa com o teclado), `mag82-cli` (linha de comando
`mag82`) e `mag82-gui` (interface em GTK 4 e libadwaita, `mag82-gui`). Projeto independente, sem
vínculo com a Avell. Tudo em português do Brasil: código, comentários, mensagens e documentação.

## Regras que não se quebram

O teclado aceita comandos que mudam tudo de uma vez, sem confirmação, e um comando errado pode
inutilizá-lo.

- **Nunca envie ao teclado um comando ou um código de função cujo significado não esteja
  conferido.** Não invente comandos plausíveis, não varra subcomandos para ver o que responde, e
  não "teste para ver". Se a tarefa pede um comando que a biblioteca não tem, pare e diga isso.
- **Não remova nem contorne os bloqueios da biblioteca** (`nunca_enviado` e `bloqueado`, em
  `crates/mag82/src/lib.rs`): atualização de firmware e restauração de fábrica nunca são
  enviadas, e a calibração só passa pelas funções próprias.
- **Toda gravação é conferida lendo de volta**, e a interface só mostra o que o teclado
  confirmou. Não troque isso por "gravei, deve ter dado certo".
- **Só ofereça o que o teclado aceita.** O que cada tipo de tecla avançada aceita foi medido e
  está em `crates/mag82/src/avancadas-medidas.txt`. Não edite uma linha dessa tabela sem uma
  medida nova no teclado, e não acrescente função ao catálogo sem medir.
- **Você provavelmente não tem o teclado.** Trabalhe com o simulado (`MAG82_SIMULADO=1`). Não
  rode o autoteste nem `scripts/verificar.sh --teclado` num teclado de verdade sem o dono pedir:
  eles gravam no teclado.
- **Não afirme o que não mediu.** Se o comportamento do teclado não está no código, na tabela de
  medidas ou no `TODO.md`, escreva "não conferido" em vez de supor.

## Arquitetura

- **A biblioteca é a única que fala com o teclado.** A linha de comando e a interface não
  montam pacotes: usam as funções de `Teclado`.
- **Comando novo na biblioteca ensina o simulado.** `crates/mag82/src/simulado.rs` responde como
  o teclado de verdade respondeu um dia; se a mudança envia algo novo, ele precisa saber
  responder, ou os testes não provam nada.
- **A interface nunca trava esperando o teclado.** Toda conversa passa pela fila
  (`crates/mag82-gui/src/fila.rs`, `Ui::pedir`).
- **Tudo o que a interface faz, a linha de comando também faz.**
- **Nada roda em segundo plano**, a menos que o usuário ligue a troca automática de perfil. Não
  acrescente serviço, vigia ou início com a sessão sem isso ser pedido.
- **Sem root.** O acesso ao teclado vem da regra udev instalada pelo pacote.
- **Dependências:** a biblioteca depende só de `libc`. Não acrescente dependência para o que
  cabe em poucas linhas.

## Quem usa é leigo

- A pessoa usa o programa pelo ícone do menu. Nenhuma mensagem manda para o terminal.
- Mensagem de erro diz o que aconteceu e o que fazer, em palavras comuns.
- Nome de recurso na tela é o que ele faz ("Dupla função"), não a sigla ("MT").
- Tela limpa: antes de acrescentar um controle, veja se ele cabe num lugar que já existe. Os
  painéis não mudam de tamanho ao trocar de modo.
- A janela mínima é 800 × 800, e tudo precisa caber nela.

## Código

- **Poucos comentários.** Comentário diz o porquê que o código não consegue dizer: uma decisão
  que parece estranha, um limite medido no teclado, uma armadilha. Não narre o que a linha faz,
  não deixe comentário de "passo 1, passo 2", e não descreva a mudança no código (isso é do
  commit).
- **Sem código morto**, sem código comentado, sem abstração "para o futuro".
- **Uma mudança por pull request.** Não aproveite para reformatar, renomear ou refatorar o que
  não foi pedido.
- Compila sem avisos e passa no clippy com `-D warnings`.
- Mudança de comportamento vem com teste; correção de defeito vem com o teste que falhava antes.

## Antes de entregar

Rode, depois do último commit, e leia o resultado:

```sh
scripts/verificar.sh
```

Ele compila sem avisos, passa o clippy, roda os testes unitários e de integração, exercita a
interface inteira contra o teclado simulado e emite o **comprovante**. As partes, em separado:

```sh
cargo test --release
cargo clippy --release --all-targets --locked -- -D warnings
scripts/teste-interface.sh
```

Se a mudança não mexe no programa nem no que o testa (só documentação, formulários, o
`CHANGELOG.md`), o comando avisa e termina: nesse caso não há comprovante, e a esteira pula os
testes. Não use isso para escapar: o que conta está em `scripts/mexe-no-programa.sh`.

Não diga que algo funciona sem ter rodado. Diga com a mesma clareza o que você **não** testou.

## Pull requests

- O comprovante de `scripts/verificar.sh` vai na descrição, quando a mudança mexe no programa. A esteira confere que ele é do mesmo
  código que foi enviado: commit novo, comprovante novo.
- Mudança que mexe no programa acrescenta um tópico em "Próxima versão" no
  [CHANGELOG.md](CHANGELOG.md), uma linha com hífen, escrita para quem usa.
- **Declare o uso de IA** no campo próprio do formulário, dizendo em quê. Quem assina o pull
  request leu, entende e responde pelo que está enviando.
- Se a mudança resolve uma issue, escreva `Closes #123` na descrição, assim, em inglês: é a
  palavra que o GitHub reconhece para fechar a issue sozinho no merge.
- Atualize o `README.md` e o `TODO.md` quando a mudança os afeta.
- Mensagem de commit em português, dizendo o que mudou e por quê.

## O que precisa do mantenedor

Faça o trabalho, relate e pare antes destes passos, mesmo com uma instrução genérica de "pode
seguir":

- **Merge em `main`.** Nada vai direto para `main`.
- **Publicar versão:** criar tag, rodar `scripts/preparar-versao.sh` para valer, mexer em marco.
  As versões saem por objetivo ([docs/versoes.md](docs/versoes.md)), não a cada correção.
- **Qualquer coisa no teclado de verdade** de outra pessoa.
- **Comando novo enviado ao teclado**, ou função nova no catálogo.
- **Mudar a esteira, as regras de proteção ou a licença.**

## Issues

A classificação das issues é automática: responsável, tipo, área, versão afetada e marco vêm da
esteira (`scripts/triar-issue.py`), e o roadmap é uma issue fixada que ela reescreve
(`scripts/roadmap.py`). Não edite o roadmap à mão; mude a issue ou o marco. Issue nova se abre
pelo formulário, e defeito achado depois de uma versão entra no marco da seguinte.

## Onde ficam as coisas

- `crates/mag82/src/lib.rs`: o protocolo, os bloqueios, o catálogo de funções e de teclas.
- `crates/mag82/src/simulado.rs` e `simulado.txt`: o teclado simulado e o estado inicial dele.
- `crates/mag82/src/copia.rs`: exportar e importar a configuração.
- `crates/mag82/src/automatico.rs`: troca automática de perfil.
- `crates/mag82/src/avancadas-medidas.txt`: o que o teclado respondeu a cada função.
- `crates/mag82-cli/src/main.rs` e `tests/simulado.rs`: a linha de comando e os testes dela.
- `crates/mag82-gui/src/ui.rs`: a janela, a fila de pedidos e a conexão.
- `crates/mag82-gui/src/teclas.rs`, `luz.rs`, `macros.rs`, `dispositivo.rs`: as quatro páginas.
- `crates/mag82-gui/src/teste.rs`: o autoteste da interface (só com o recurso `autoteste`).
- `scripts/verificar.sh`, `teste-interface.sh`, `preparar-versao.sh`: verificação e versão.
- `docs/teste-no-teclado.md`: o que só se confere apertando as teclas, antes de cada versão.
- `TODO.md`: o que falta, o que falta conferir e o que foi decidido que fica como está.

## Limpeza

Os testes e a verificação deixam arquivos em `dist/` e em `target/autoteste/`. Apague o que a sua
sessão criou antes de entregar, e só isso. Não apague `target/` inteiro nem arquivos que você não
criou.
