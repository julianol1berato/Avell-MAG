---
name: Publicar uma versão
about: Lista de conferência do mantenedor antes de criar a tag
title: "Publicar a versão 0.X.0"
labels: versão
---

Objetivo da versão (o do marco):

Critérios de [docs/versoes.md](../blob/main/docs/versoes.md):

- [ ] O marco está fechado: tudo concluído ou movido, com o motivo, para o marco seguinte
- [ ] `main` está verde na esteira, no commit que vai receber a tag
- [ ] `scripts/verificar.sh --teclado` passou (comprovante abaixo)
- [ ] O roteiro manual de [docs/teste-no-teclado.md](../blob/main/docs/teste-no-teclado.md) foi cumprido
- [ ] O que a versão trouxe de novo foi conferido digitando (ou está dito abaixo o que não foi)
- [ ] O pacote instala por cima da versão anterior e abre, no Ubuntu e no Fedora
- [ ] `scripts/preparar-versao.sh` rodou e o pull request dele entrou
- [ ] As novidades no `CHANGELOG.md` estão escritas para quem usa

Firmware do teclado e distribuição usados no teste:

Comprovante:

```
```

O que não foi conferido, e por quê:
