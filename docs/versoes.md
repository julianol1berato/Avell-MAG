# Como as versões saem

Uma versão existe para entregar um objetivo a quem usa o programa. Ela não sai porque se
acumularam correções, nem a cada merge.

## Tipos de versão

| Número | O que é | Quando sai |
|---|---|---|
| `0.X.0` | Versão com objetivo | Quando o objetivo dela está completo e conferido |
| `0.X.Y` | Correção | Só para defeito que atrapalha o uso da versão publicada |

**Defeito que atrapalha o uso** é o que faz perder configuração, grava no teclado algo diferente do
que a tela mostra, impede de instalar ou de abrir o programa, ou trava uma função que já existia.
Erro de texto, ajuste visual e melhoria pequena não justificam uma versão de correção: entram na
próxima versão com objetivo.

## O objetivo de uma versão

Cada versão com objetivo é um **marco** no GitHub
([lista de marcos](https://github.com/julianol1berato/Avell-MAG/milestones)), com:

- **o objetivo em uma frase**, escrito do ponto de vista de quem usa ("ter o perfil inteiro sob
  controle: guardar, copiar e trocar sozinho"), não uma lista de tarefas;
- **as issues e os pull requests** que o compõem;
- **o que fica de fora**, para a versão não crescer no meio do caminho.

O que está em cada marco aparece no
[roadmap](https://github.com/julianol1berato/Avell-MAG/issues?q=is%3Aissue+label%3Aroadmap), uma
issue fixada que a esteira reescreve sozinha. Toda issue nova entra no marco da próxima versão: os
defeitos e as melhorias se acumulam ali e saem juntos, quando a versão é publicada.

Uma mudança que não serve ao objetivo do marco aberto pode entrar em `main` (correção, limpeza,
teste), mas não adia nem apressa a versão. Uma ideia nova vira issue e é avaliada para o marco
seguinte.

## Critérios para publicar

Uma versão só é publicada quando todos estes itens estão cumpridos. A lista vira uma issue,
aberta pelo formulário "Publicar uma versão", e é marcada item a item. A esteira comenta nessa
issue o que consegue conferir sozinha e refaz a conta quando a issue é editada ou quando alguém
comenta `/conferir`:

1. **O marco está fechado:** todas as issues e pull requests dele foram concluídos ou movidos, com
   o motivo, para o marco seguinte.
2. **`main` está verde** na esteira, no commit que vai receber a tag.
3. **O roteiro de teste no teclado foi cumprido** ([teste-no-teclado.md](teste-no-teclado.md)),
   com o firmware e a distribuição anotados na issue. A esteira usa um teclado simulado; só este
   roteiro diz que o teclado de verdade faz o que a tela mostra.
4. **O que a versão trouxe de novo foi conferido digitando**, ou está dito na issue o que não foi.
5. **O pacote foi instalado e aberto** em Ubuntu e em Fedora, por cima da versão anterior.
6. **As novidades estão escritas** para quem usa, não para quem programa.

## Passo a passo de quem publica

Só o mantenedor publica.

```sh
scripts/preparar-versao.sh 0.2.0     # dá número e data à "Próxima versão" do CHANGELOG.md
scripts/verificar.sh --teclado       # tudo de novo, agora com o número novo
```

O resultado vai num pull request como qualquer outro. Depois do merge, com a issue da versão
toda marcada:

```sh
git tag v0.2.0 && git push origin v0.2.0
```

A esteira confere que a tag bate com o número nos arquivos e com o `CHANGELOG.md`, gera os
pacotes, testa a instalação e publica a versão com as novidades tiradas do `CHANGELOG.md`. Em
seguida, o fluxo [`repositorio.yml`](../.github/workflows/repositorio.yml) refaz o repositório de
pacotes (APT e DNF), assinado, com todas as versões, e o publica no GitHub Pages.

A chave que assina os pacotes fica com o mantenedor e, para a esteira, no segredo
`CHAVE_DOS_PACOTES`. A parte pública está em `packaging/chave-publica.asc`. Se a chave for
trocada, quem já adicionou o repositório precisa baixar a nova.

## O CHANGELOG.md

O [CHANGELOG.md](../CHANGELOG.md) é um arquivo só, com uma seção por versão: o número, a data e
os tópicos em lista. O que já entrou em `main` e ainda não foi publicado fica no topo, em
"Próxima versão".

Todo pull request que mexe no programa acrescenta ali o seu tópico, uma linha começando por hífen:

```
## Próxima versão

- Cópia da configuração: o perfil inteiro pode ser salvo num arquivo e trazido de volta.
- Com a luz desligada, gravar uma cor fixa apagava as outras.
```

O tópico é escrito para quem usa o teclado: diz o que mudou na vida dele, não o que mudou no
código. Ao preparar a versão, a seção ganha o número e a data.
