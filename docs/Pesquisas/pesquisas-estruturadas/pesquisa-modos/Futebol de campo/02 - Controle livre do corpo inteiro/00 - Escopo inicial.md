# Futebol de campo — controle livre do corpo inteiro

**Estado:** evidências iniciais reunidas; lacunas de pesquisa abertas. Consulte [[01 - Pesquisa técnica do controle livre do corpo inteiro]].

## Objetivo do modo

Permitir controle livre de um humanoide que corre, orienta o corpo e interage fisicamente com a bola de futebol no chão e com outros participantes. O jogador escolhe o movimento; apoio, equilíbrio, colisões e consequência do contato decorrem da simulação.

## Ações previstas

- Locomoção e orientação do corpo inteiro.
- Chute de bico, trivela e colocado contra a bola, com movimentos predefinidos que ainda exigem acertar tempo, orientação e contato.
- **Na partida multiplayer, são permitidos socos e chutes contra outros jogadores.** Esses contatos são ações entre participantes e ficam separados dos chutes direcionados à bola.
- Puxar e empurrar continuam no escopo inicial como outras ações de interação entre jogadores.

## Perguntas da pesquisa futura

- Como o controle de locomoção produz forças e torques sem teleportar o personagem?
- Como o apoio dos pés, o atrito e a transferência de peso determinam equilíbrio e recuperação antes e depois de um golpe recebido ou executado?
- Que geometria, massa e inércia representam pés, pernas, tronco, braços e cabeça nos contatos?
- Como as ações de chute à bola, soco/chute a outro jogador, empurrão e puxão diferem em entrada, contato e resultado físico?
- Como o contato corpo-corpo aplica uma resposta coerente ao atacante e ao alvo, inclusive em contatos excêntricos e simultâneos?
- Que resultado de jogo acompanha um soco, chute, empurrão ou puxão? Regras de alvo, equipe, dano, atordoamento, queda e falta ainda não foram definidas.
- Multiplayer será local, em rede ou ambos? Não há decisão sobre autoridade, replicação, latência ou rollback.
- Quais cenários de corpo inteiro validam recuperação, ausência de penetração persistente e correspondência entre a pose visual e o contato físico?

## Limite do primeiro protótipo

Um plano rígido simples de apoio é necessário para sustentar o personagem e calcular a resposta dos pés. Ele pode ser usado sem modelar ou calibrar grama, textura, relevo ou propriedades de um campo real. A pesquisa de rede do gol também continua fora desta etapa. As ações entre jogadores estão confirmadas como parte da ideia, mas suas regras de partida e a topologia multiplayer permanecem em aberto.
