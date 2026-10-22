# Futebol de campo — organização dos modos

Esta pasta separa duas experiências de controle que usam a mesma bola, mas exigem pesquisas diferentes. Os contatos da bola com o corpo e a trave ficam numa base compartilhada; cada modo mantém seus próprios controles, estados e cenários.

## Modos

### Controle focado

O jogador prepara e executa uma ação em fases, em câmera lenta: corrida de aproximação, altura da perna, aceleração e eixos da perna/tornozelo, força, ponto e direção do contato. O equilíbrio deve resultar dessas escolhas. Chutar o vento, acertar de raspão ou enviar a bola longe são resultados possíveis. Faltas com ou sem barreira, pênaltis e escanteios são cenários deste modo.

As decisões detalhadas da sequência de cobrança estão em [[01 - Controle focado/00 - Jogabilidade e fases]].

O estudo inicial de movimento articulado e chute está em [[01 - Controle focado/5.2 - Movimento articulado dos personagens - técnicas, dados e roteiro de pesquisa]]. Ele contém evidência reunida e um roteiro exploratório; não é uma especificação fechada.

### Controle livre do corpo inteiro

O jogador controla locomoção e orientação de um humanoide inteiro. Chutes de bico, trivela e colocado são ações direcionadas à bola. Na partida multiplayer, socos e chutes contra outros jogadores são permitidos; puxar e empurrar também permanecem no escopo inicial. Esses contatos entre jogadores são distintos do contato com a bola. O modo precisa representar movimento, apoio, equilíbrio, resposta bilateral às colisões e recuperação do personagem.

O [[02 - Controle livre do corpo inteiro/00 - Escopo inicial]] registra as ações e as decisões ainda abertas. As [[02 - Controle livre do corpo inteiro/01 - Pesquisa técnica do controle livre do corpo inteiro|evidências técnicas iniciais]] cobrem locomoção, equilíbrio, chute na bola e contatos entre jogadores; os parâmetros e as regras do modo continuam sem decisão final. A topologia multiplayer (local ou em rede) também está aberta.

## Base física compartilhada

O estudo da bola contra o corpo e a trave está em [[00 - Base compartilhada/5.1 - Interações da bola com o corpo humano e a trave]]. Os dossiês físicos da bola — características, voo, deformação, spin e variáveis do motor — permanecem em `pesquisa-bolas/Futebol de campo/`.

O escopo inicial não inclui rede do gol nem propriedades da grama. Para ensaios de controle livre do corpo inteiro, porém, um plano rígido genérico de apoio é necessário para simular os pés, o equilíbrio e a locomoção. Esse plano não representa uma pesquisa de grama; material e superfície esportiva ficam para outra rodada.
