# Contribuindo

Obrigado por querer ajudar. Este guia explica o caminho de uma contribuição: do fork até a mudança
entrar numa versão.

Mantenedor: Juliano Liberato ([9level.com.br](https://9level.com.br) ·
[github.com/julianol1berato](https://github.com/julianol1berato)).

## Antes de começar

- **Problema ou ideia:** abra uma
  [issue](https://github.com/julianol1berato/Avell-MAG/issues/new/choose) pelo formulário de
  Defeito ou de Melhoria. O de defeito pede a distribuição, a versão do programa
  (`mag82 --version`), o firmware (`mag82 dispositivo`) e o passo a passo. Você não precisa
  classificar nada: a esteira põe o tipo, a área, a versão afetada, o marco e o responsável, e a
  issue aparece no [roadmap](https://github.com/julianol1berato/Avell-MAG/issues?q=is%3Aissue+label%3Aroadmap).
- **Mudança grande:** combine antes numa issue, para não gastar tempo em algo que não vai entrar.
- **Mudança pequena** (correção, texto, um item do [TODO.md](TODO.md)): pode mandar direto o
  pull request.
- **Outro teclado parecido:** mande a saída de `lsusb` numa issue. O programa hoje só procura o
  MAG82 (`1ca6:3920`).

## Passo a passo

1. **Faça um fork** do repositório pelo botão *Fork* do GitHub.
2. **Clone o seu fork** e crie um ramo a partir de `main`:

   ```sh
   git clone https://github.com/SEU-USUARIO/Avell-MAG.git
   cd Avell-MAG
   git checkout -b corrige-brilho-lateral
   ```

3. **Prepare o ambiente:**

   ```sh
   sudo apt install cargo libgtk-4-dev libadwaita-1-dev     # Ubuntu/Debian
   sudo dnf install cargo gtk4-devel libadwaita-devel       # Fedora
   ```

4. **Faça a mudança** e confira no seu computador. Os testes de desenvolvimento são sempre feitos
   na máquina de quem fez o código, antes de enviar; um comando roda tudo:

   ```sh
   scripts/verificar.sh             # compila, testa, exercita a interface e gera os pacotes
   ```

   Ele compila, roda os testes unitários e de integração, exercita todas as telas contra o
   teclado simulado e gera os pacotes da versão (`.deb`, `.tar.gz` e, onde houver `rpmbuild`,
   `.rpm`). No fim diz o que foi feito; cole esse resumo no pull request. A esteira de integração
   repete as conferências depois, numa máquina limpa: ela é a segunda opinião, não o lugar de
   descobrir que algo quebrou.

   Toda mudança de comportamento vem com o seu teste: unitário, junto do código, para a regra
   nova; e uma conferência no autoteste da interface (`crates/mag82-gui/src/teste.rs` e
   `scripts/teste-interface.sh`) quando a mudança aparece na tela.

   As partes, para rodar em separado:

   ```sh
   cargo test                   # precisa passar; não usa o teclado
   scripts/teste-interface.sh   # exercita todas as telas contra o teclado simulado
   packaging/deb.sh             # se mexeu em empacotamento
   scripts/teste-fumaca.sh      # confere um pacote instalado, sem teclado
   ```

   Você não precisa do teclado para contribuir: `MAG82_SIMULADO=1` troca o teclado de verdade
   por um simulado, na interface e na linha de comando. Se a sua mudança envia um comando novo
   ao teclado, ensine o simulado a respondê-lo (`crates/mag82/src/simulado.rs`).

   Se você tem o teclado, rode o mesmo autoteste nele, sem a variável do simulado:

   ```sh
   cargo build --release -p mag82-gui --features autoteste --target-dir target/autoteste
   MAG82_TESTE=/tmp/tela target/autoteste/release/mag82-gui
   ```

   Ele **grava no teclado de verdade** e restaura no fim, mas desfaz um SOCD entre A e D e uma cor
   fixa na tecla W, se existirem. Também grava na tecla Insert cada função das listas do modo
   Avançada, em cada tipo (algumas centenas de gravações), e remove no fim. O autoteste não vai nos pacotes.

5. **Faça commits pequenos**, cada um com uma mudança só e uma mensagem que diga o que mudou e por
   quê.
6. **Envie o ramo** para o seu fork e **abra o pull request** contra `main`:

   ```sh
   git push -u origin corrige-brilho-lateral
   ```

7. **Mantenha o ramo atualizado** se `main` andar enquanto o pull request está aberto:

   ```sh
   git remote add upstream https://github.com/julianol1berato/Avell-MAG.git
   git fetch upstream
   git rebase upstream/main
   git push --force-with-lease
   ```

## Antes de pedir o merge

Um pull request só é olhado quando traz a prova de que foi testado. O que se espera de quem envia:

1. **Rode a verificação completa depois do último commit** e cole o comprovante na descrição:

   ```sh
   scripts/verificar.sh
   ```

   Ele usa o teclado simulado: não é preciso ter o teclado para pedir um merge.

   **Se a mudança não mexe no programa** (só documentação, formulários, o `CHANGELOG.md`), não
   há o que comprovar: o próprio comando avisa e termina, o pull request vai sem comprovante, e a
   esteira pula os testes e os pacotes. O que conta como "mexer no programa" está em
   [`scripts/mexe-no-programa.sh`](scripts/mexe-no-programa.sh): o código, os pacotes, os
   roteiros de teste e a própria esteira.

   O comprovante traz a identificação do código testado. A esteira compara com o código enviado:
   se você fizer outro commit, o comprovante antigo deixa de valer e o pull request fica
   vermelho até você rodar de novo. Não é burocracia: é o que garante que ninguém pede merge do
   que não testou.

2. **Diga o que conferiu com as próprias mãos**, além do comprovante: as telas que abriu, as
   teclas que apertou, o que viu. E diga, com a mesma clareza, **o que não testou**. Um "não
   testei X" honesto vale mais que um "testado" vago, e não impede o merge; esconder impede.

3. **O teclado de verdade fica para a versão.** O merge em `main` não exige teste no teclado: ele
   é feito pelo mantenedor antes de publicar cada versão, seguindo
   [docs/teste-no-teclado.md](docs/teste-no-teclado.md). Se a sua mudança envia um comando novo ou
   altera uma gravação, diga isso no pull request, para entrar no roteiro da versão, e ensine o
   teclado simulado a responder.

4. **Mudança de comportamento vem com teste.** Unitário, junto do código, para a regra nova; e
   uma conferência no autoteste da interface quando a mudança aparece na tela. Correção de
   defeito vem com o teste que falhava antes dela.

5. **Acrescente um tópico ao [CHANGELOG.md](CHANGELOG.md)**, em "Próxima versão", se mexeu no
   programa: uma linha começando por hífen, dizendo o que muda para quem usa.

O formulário do pull request já traz esses itens. Pull request sem comprovante válido, ou sem
dizer o que foi e o que não foi testado, volta para o autor sem revisão.

## Uso de IA

Pode usar. O que não pode é esconder, nem enviar o que você não leu.

Se você trabalha com um agente de IA, aponte-o para o [AGENTS.md](AGENTS.md): é o guia escrito
para ele, com as regras que não se quebram, o que rodar antes de entregar e onde parar.

- **Declare no pull request**, no campo próprio: se usou IA e **em quê**, de forma específica
  ("o corpo de `Copia::plano` e os testes dele", não "usei um pouco de IA").
- **Você responde pela mudança.** Leia linha por linha o que a IA produziu, saiba explicar o que
  cada parte faz e teste como testaria código seu. "Foi a IA que escreveu" não é resposta numa
  revisão.
- **Nada de comando inventado.** IA sugere comandos e códigos de função plausíveis que o teclado
  não tem. Tudo o que é enviado ao teclado precisa ter origem conferida (ver "Regras para mexer no protocolo").
- **Limpe antes de enviar:** código gerado costuma vir com comentário demais e com trechos que
  ninguém pediu. Veja a seção seguinte.

## Código limpo

- **Comentário diz o porquê, não o quê.** Se o comentário repete o que a linha já diz, apague.
  Fica o que o código não consegue dizer sozinho: uma decisão que parece estranha, um limite
  medido no teclado, uma armadilha.
- **Nome bom dispensa comentário.** Antes de comentar, tente renomear.
- **Um comentário de documentação por item público**, curto. Não descreva parâmetro por
  parâmetro o que a assinatura já mostra.
- **Sem código morto, sem código comentado, sem "por via das dúvidas".** O histórico do git guarda
  o que saiu.
- **A mudança faz uma coisa.** Refatoração, formatação e recurso novo vão em pull requests
  separados.
- **Sem avisos:** o código compila sem avisos e passa no clippy; a verificação e a esteira
  recusam o contrário.

## A esteira de integração (CI)

Dois fluxos rodam em todo pull request.

**[`pr.yml`](.github/workflows/pr.yml)** confere o que só o autor pode garantir:

| Etapa | O que confere |
|---|---|
| **Comprovante de teste local** | A descrição traz o comprovante do `scripts/verificar.sh`, e ele é do mesmo código que foi enviado |
| **Nota de novidade** | Mudança que mexe no programa acrescenta o seu tópico ao `CHANGELOG.md` |

**[`ci.yml`](.github/workflows/ci.yml)** repete os testes numa máquina limpa e monta os pacotes.
Num pull request que não mexe no programa, as três etapas abaixo são puladas; a conferência que a
proteção da `main` exige é a última do fluxo, "Esteira completa", que passa quando nada falhou:

| Etapa | Onde roda | O que confere |
|---|---|---|
| **Testes** | Ubuntu 24.04 | Compila sem avisos, passa o clippy, roda os testes unitários e de integração (e falha se nenhum rodar), confere o que as teclas avançadas aceitam contra as respostas medidas no teclado e exercita a interface inteira contra o teclado simulado |
| **Pacote .deb** | Ubuntu 24.04 | Gera o `.deb`, instala com `apt` e roda o teste de fumaça como usuário comum |
| **Pacote .rpm** | Fedora | Gera o `.rpm` (compila e testa de novo), instala com `dnf` e roda o teste de fumaça como usuário comum |

O teste de fumaça confere que o programa roda sem root, que a linha de comando responde, que a
janela abre sem teclado e com o teclado simulado e que nada é criado fora da pasta do usuário.
Os pacotes gerados ficam anexados à execução, para quem quiser baixar e testar.

Três automações cuidam do que é mecânico, sem aprovar nem reprovar nada:

- **Triagem e roadmap** ([`issues.yml`](.github/workflows/issues.yml)): toda issue aberta ou
  editada recebe o responsável, o tipo (`bug`, `enhancement` ou `task`), a área, a versão afetada e
  o marco da próxima versão, e a issue fixada do roadmap é reescrita com o andamento de cada
  versão. Os mesmos roteiros rodam à mão: `scripts/triar-issue.py NUMERO` e `scripts/roadmap.py`.
- **Comentário no pull request** ([`pr-comentario.yml`](.github/workflows/pr-comentario.yml)): um
  comentário, sempre o mesmo, diz o que falta para o pull request poder ser revisado e se
  atualiza a cada commit ou edição da descrição.
- **Relatório da versão** ([`versao-relatorio.yml`](.github/workflows/versao-relatorio.yml)): na
  issue de "Publicar a versão", comenta o que dá para conferir sozinho (o marco, a esteira da
  `main`, o `CHANGELOG.md`, o número nos arquivos e o andamento da lista). O mesmo relatório sai
  na tela com `scripts/relatorio-da-versao.sh NUMERO`.

A esteira é a segunda opinião. Ela não substitui o teste de quem fez a mudança, e por isso exige
o comprovante dele.

A esteira usa o teclado simulado, que repete o que o teclado de verdade respondeu um dia; ela não
substitui o teste no hardware quando a mudança envia um comando novo.

No primeiro pull request de alguém, o GitHub só roda a esteira depois que o mantenedor aprova a
execução.

## Revisão e merge

- O pull request só entra com os **dois fluxos da esteira verdes** (comprovante e nota incluídos)
  e a revisão do mantenedor.
- A revisão olha primeiro o que foi e o que não foi testado, depois o código.
- O merge é feito pelo mantenedor, como **merge comum**: os commits do pull request entram em
  `main` como estão, junto com um commit de merge que leva o título do pull request. Por isso cada
  commit precisa ter uma mensagem que se explique sozinha, e o título do pull request precisa
  descrever bem a mudança.
- Pedidos de ajuste são respondidos com novos commits no mesmo ramo; não precisa abrir outro
  pull request.

## Versões

As versões saem por objetivo, não a cada merge nem a cada correção. Cada uma é um marco com um
objetivo escrito do ponto de vista de quem usa, e só é publicada quando cumpre os critérios de
[docs/versoes.md](docs/versoes.md), entre eles o
[roteiro de teste no teclado de verdade](docs/teste-no-teclado.md). Versão de correção, só para
defeito que atrapalha o uso. Só o mantenedor publica; a esteira recusa uma tag que não tenha sido
preparada.

## Regras para mexer no protocolo

O teclado aceita comandos que mudam tudo de uma vez, sem confirmação. Por isso:

1. **Nunca envie um comando cujo significado você não conhece.** Nada de varrer subcomandos para
   ver o que responde.
2. Atualização de firmware e restauração de fábrica ficam bloqueadas na biblioteca. Não remova o
   bloqueio.
3. Toda gravação deve ser conferida lendo de volta, e a interface só mostra o que o teclado
   confirmou.
4. **Só ofereça o que o teclado aceita.** Nas teclas avançadas (DKS, multiponto, dupla função,
   contínuo, ao soltar, SOCD e RS) ele recusa tudo o que não é tecla comum. O que ele respondeu a
   cada função está em
   [`crates/mag82/src/avancadas-medidas.txt`](crates/mag82/src/avancadas-medidas.txt), e a esteira
   confere três coisas contra essa tabela: a regra do programa (`serve_em_avancada`), que toda
   função do catálogo foi medida, e que cada função oferecida nas listas da interface é de fato
   gravada em cada tipo. Função nova no catálogo ou tipo novo de tecla avançada precisa ser medido
   no teclado e registrado na tabela; sem isso a esteira reprova. Não edite uma linha da tabela
   sem medir de novo.

## Estilo do código

- O código e os comentários são em português, como o resto do projeto.
- Poucos comentários, e só os que dizem o porquê (ver "Código limpo").
- A interface é para quem não é técnico: mensagem de erro diz o que fazer, sem mandar a pessoa
  para o terminal.
