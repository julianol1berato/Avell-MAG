# Roteiro de teste no teclado

A esteira roda contra um teclado simulado, que repete o que o teclado de verdade respondeu um
dia. Ela mostra que o programa não quebrou; não mostra que o teclado faz o que a tela diz. Isso só
aparece com o teclado ligado e alguém apertando as teclas.

## Quando rodar

**Antes de publicar uma versão**, o roteiro inteiro, pelo mantenedor. É um dos critérios de
[versoes.md](versoes.md).

O merge de um pull request em `main` não depende deste roteiro: lá valem os testes com o teclado
simulado. O que entrou em `main` desde a última versão é conferido aqui, de uma vez, antes da
seguinte.

## Parte automática

```sh
scripts/verificar.sh --teclado
```

Roda o autoteste da interface no teclado de verdade: grava, lê de volta, restaura, e compara a
configuração exportada antes e depois. **Ele grava no teclado** (e desfaz no fim); feche a
interface antes. O resultado entra no comprovante.

## Parte manual

Cada item é uma coisa que só se confere apertando. Anote o firmware (`mag82 dispositivo`) e a
distribuição. Abra um editor de texto para ver o que sai.

### Atuação

- [ ] Ponto de atuação em 0,5 mm numa tecla: ela dispara com um toque leve. Em 3,0 mm: só perto do fundo.
- [ ] Rapid Trigger ligado: a tecla solta e dispara de novo com movimentos curtos, sem voltar ao topo.
- [ ] Curso ao vivo: a barra acompanha o dedo e chega a cerca de 3,4 mm no fundo.

### Funções das teclas

- [ ] Uma tecla remapeada para outra tecla envia a nova.
- [ ] Uma tecla com função de multimídia (volume, calculadora) faz o que diz.
- [ ] Um atalho com Fn criado funciona, e a tecla sozinha continua normal.
- [ ] Uma tecla com modificadores (Ctrl + C) envia a combinação.
- [ ] "Restaurar padrão" devolve a função de fábrica.

### Pares e teclas avançadas

- [ ] SOCD "vale a última": com A apertado, apertar D passa a enviar só D.
- [ ] Dupla função: toque curto envia uma função; segurar, a outra.
- [ ] Contínuo: um toque deixa a tecla repetindo; outro toque para.
- [ ] Multiponto: de leve sai a primeira função; até o fundo, somam as outras.
- [ ] Ao soltar: sai uma função ao apertar e outra ao soltar.
- [ ] DKS: as funções saem nos momentos marcados.
- [ ] Remover a função avançada devolve a tecla ao normal.

### Macros

- [ ] Uma macro montada passo a passo digita a sequência, com a pausa no lugar certo.
- [ ] Uma macro digitada no diálogo, com as pausas guardadas, sai igual ao que foi digitado.
- [ ] As repetições e o modo de disparo (toque, segurar) fazem o que a tela descreve.

### Luz

- [ ] Efeito, brilho e velocidade mudam nas teclas e na lateral, cada um na sua aba.
- [ ] Uma cor fixa numa tecla aparece na tecla certa; num LED da lateral, no LED certo.
- [ ] "Voltar ao efeito" tira a cor fixa, também no modo "Só as cores fixas".

### Perfis e cópia

- [ ] Trocar de perfil muda as funções das teclas, o efeito e a paleta; as cores fixas continuam as mesmas, porque valem em todos os perfis. O nome novo de um perfil aparece no seletor.
- [ ] Exportar, mudar alguma coisa, importar: o teclado volta ao que estava no arquivo.
- [ ] Exportar, trocar de perfil, importar: o outro perfil fica com as teclas, as macros e as luzes do primeiro.
- [ ] Com a luz desligada, gravar uma cor fixa não apaga as outras, e a cópia da configuração leva todas.
- [ ] Troca automática: abrir o programa da regra leva ao perfil dele; fechar, volta.

### Dispositivo

- [ ] A taxa de resposta escolhida é a que `mag82 taxa` mostra depois.
- [ ] Calibração: as teclas ficam verdes ao serem apertadas até o fundo, e "Concluir" devolve o teclado a digitar.
- [ ] Com o cabo tirado e posto de volta, o programa reconecta sozinho.

### Instalação

- [ ] O pacote novo instala por cima do anterior, e o programa abre pelo menu, sem root.
- [ ] O aviso de atualização aparece numa instalação com a versão anterior.
