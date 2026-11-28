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

Uma mudança que não serve ao objetivo do marco aberto pode entrar em `main` (correção, limpeza,
teste), mas não adia nem apressa a versão. Uma ideia nova vira issue e é avaliada para o marco
seguinte.

## Critérios para publicar

Uma versão só é publicada quando todos estes itens estão cumpridos. A lista vira uma issue,
aberta pelo modelo "Publicar uma versão", e é marcada item a item:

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
scripts/preparar-versao.sh 0.2.0     # junta novidades/ no CHANGELOG.md e troca o número
scripts/verificar.sh --teclado       # tudo de novo, agora com o número novo
```

O resultado vai num pull request como qualquer outro. Depois do merge, com a issue da versão
toda marcada:

```sh
git tag v0.2.0 && git push origin v0.2.0
```

A esteira confere que a tag bate com o número nos arquivos e com o `CHANGELOG.md`, gera os
pacotes, testa a instalação e publica a versão com as novidades tiradas do `CHANGELOG.md`.

## Notas de novidade

Todo pull request que mexe no programa traz uma nota em `novidades/`, num arquivo próprio
(`novidades/nome-curto.md`), com uma linha:

```
novo: o que o usuário passa a poder fazer
mudou: o que funciona diferente de antes
corrigido: o defeito que deixou de existir
interno: mudança que quem usa não percebe (testes, esteira, limpeza)
```

Um arquivo por mudança evita conflito entre pull requests abertos ao mesmo tempo. A nota é escrita
para quem usa o teclado: diz o que mudou na vida dele, não o que mudou no código.
