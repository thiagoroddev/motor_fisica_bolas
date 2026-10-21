# Futebol de campo — controle livre do corpo inteiro

**Estado:** escopo inicial vindo da ideia do jogo; sem resultados de pesquisa ainda.

## Objetivo do modo

Permitir controle livre de um humanoide que corre, orienta o corpo e interage fisicamente com a bola de futebol no chão. O jogador escolhe o movimento; o apoio, equilíbrio, colisões e resultado do contato decorrem da simulação.

## Ações previstas

- Locomoção e orientação do corpo inteiro.
- Chute de bico, trivela e colocado, com movimentos predefinidos que ainda exigem acertar tempo, orientação e contato.
- Puxar, empurrar e dar socos como ações lúdicas.

## Perguntas da pesquisa futura

- Como o controle de locomoção produz forças e torques sem teleportar o personagem?
- Como os pés apoiados, o atrito e a transferência de peso determinam equilíbrio e recuperação?
- Que geometria e massa efetiva representam pés, pernas, tronco, braços e cabeça nos contatos?
- Como as ações predefinidas são alvos para a dinâmica, preservando erros e contatos excêntricos?
- Como a bola reage bilateralmente a chute, empurrão e soco, incluindo rotação e impulso fora do centro?
- Quais cenários de corpo inteiro e de bola validam que não há penetração persistente nem contato invisível?

## Limite do primeiro protótipo

Um plano rígido simples de apoio é necessário para sustentar o personagem e calcular a resposta dos pés. Ele pode ser usado sem modelar ou calibrar grama, textura, relevo ou propriedades de um campo real. A pesquisa de rede do gol também continua fora desta etapa.
