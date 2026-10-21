# Decisão — organizar pesquisas por modo de jogo

## Contexto e restrições

O jogo terá modos diferentes que podem compartilhar uma bola e variar personagem, objeto controlado, contatos, objetivos e regras. Organizar tudo somente por bola mistura propriedades da bola com mecânicas de jogador; começar por um motor geral antecipa abstrações sem evidência suficiente.

## Alternativas

1. Manter pesquisas exclusivamente por bola: preserva a árvore atual, mas espalha e duplica interações entre modos.
2. Organizar tudo somente por modo: facilita estudar cada experiência, mas duplica dados físicos já levantados para uma mesma bola.
3. Manter dossiês físicos por bola e criar dossiês de interação por modo, referenciando os dados existentes: conserva a fonte dos parâmetros e dá contexto completo às interações.

## Decisão

Adotar a opção 3. `pesquisa-bolas/` guarda resultados sobre cada bola. `pesquisa-modos/` guarda movimento, contatos, controle e objetivos de cada modo, referenciando os dossiês de bola. Futebol de campo tem modos separados de controle focado e controle livre do corpo inteiro, além de uma base de contatos compartilhada. O motor físico geral será extraído depois da pesquisa dos modos, a partir do que as evidências mostrarem em comum.

## Consequências

Os dados de uma bola não são copiados entre modos. Dossiês de modo precisam separar medidas, normas, observações, inferências e perguntas em aberto. Links entre as duas árvores devem ser mantidos. A organização pode ser revertida por movimentação de documentos; a consequência permanente é a necessidade de seguir esta fronteira ao adicionar pesquisas novas.
