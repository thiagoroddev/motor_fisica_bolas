# Futebol de campo — jogabilidade do controle focado

**Estado:** decisões de jogabilidade fornecidas pelo autor; parâmetros e implementação técnica ainda serão pesquisados.\
**Escopo:** sequência de cobrança focada em um jogador que corre até a bola e controla a preparação e o chute em fases. Este documento registra comportamento do modo; não é uma especificação de código nem uma pesquisa biomecânica concluída.

## 1. Objetivo do modo

O jogador deve executar uma cobrança de bola parada controlando a preparação e o movimento da perna. A dificuldade vem de coordenar os eixos, a velocidade e o momento do chute para acertar o ponto desejado da bola. O resultado deve decorrer do movimento e do contato, permitindo chutes fortes, fracos, desviados, de raspão ou sem acertar a bola.

Este é o **modo focado** de futebol de campo. O modo de controle livre do corpo inteiro é uma experiência separada, descrita em [[../00 - Organização dos modos]].

## 2. Sequência de jogo decidida

| Fase                    | Comportamento decidido                                                                                                                                                                                                                                                                                                                                                 |
| ----------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Preparação              | O jogador clica uma vez para iniciar. O personagem começa a correr em direção à bola.                                                                                                                                                                                                                                                                                  |
| Entrada em câmera lenta | Ao alcançar uma distância determinada da bola, a simulação entra em câmera lenta e a interface informa a fase atual. A distância exata ainda será definida.                                                                                                                                                                                                            |
| Preparação do chute     | Um texto instrui o jogador a determinar a força. A perna continua o movimento de recuo enquanto aparece uma contagem regressiva. A quantidade e o mapeamento dos comandos ainda são uma hipótese revisável: devem acompanhar os movimentos que podem ser alterados nesta fase. A perna sempre executa o recuo; os comandos definem como esse movimento acontece.       |
| Avanço e ajuste         | Ao terminar a contagem, a próxima fase começa automaticamente. A perna sempre avança. O jogador controla os movimentos disponíveis naquele instante, incluindo altura da perna e orientação do tornozelo para os lados e para cima/baixo quando esses movimentos puderem ser comandados pelo rig. A quantidade de ações não é fixa entre fases nem precisa ser quatro. |
| Contato com a bola      | O pé alcança a bola e o contato é mostrado em câmera lenta. A câmera lenta permanece enquanto houver contato físico entre pé e bola.                                                                                                                                                                                                                                   |
| Saída da câmera lenta   | Quando o contato físico termina e pé e bola se separam, o jogo deixa a câmera lenta.                                                                                                                                                                                                                                                                                   |

### Resultados esperados

- Um contato bem alinhado pode produzir um chute forte e direcionado.
- Um contato fora do centro pode desviar a bola ou alterar seu giro.
- Um comando mal temporizado pode resultar em raspão, erro completo, chute fraco ou bola enviada longe do alvo.
- A altura maior da perna deve permitir potencial para um chute mais forte; como isso se traduz em movimento articular e velocidade no contato ainda depende da pesquisa física.

## 3. Personagem, esqueleto e controle

- O personagem é um humanoide completo desde o início do modo, com corpo e esqueleto adequados à corrida de aproximação e à apresentação do chute.
- O modo não exige que o jogador controle todas as articulações do corpo. A entrada do jogador controla as articulações usadas na preparação e no chute; as demais partes seguem a corrida ou uma postura de suporte definida pela implementação.
- Antes de fechar a animação, a pesquisa deve identificar quais segmentos e articulações participam do movimento, quais eixos serão controlados e quais limites físicos ou de controle se aplicam.
- A animação exibida, a pose do esqueleto e os colisores usados pela física precisam representar o mesmo estado do movimento. A bola não pode atravessar o pé por divergência entre pose visual e colisão.

Ter o personagem completo é uma decisão de escopo visual e de jogo; **não** decide, por si só, que todo o corpo será dinâmico ou controlável em todos os eixos.

## 4. Decisões de jogabilidade e questões técnicas

As regras da seção 2 são comportamento do modo. A pesquisa técnica deve fundamentar como realizá-las, sem alterar silenciosamente esse comportamento.

| Tema | Decidido | Ainda precisa de pesquisa ou definição |
|---|---|---|
| Personagem | Humanoide completo; controles do jogador limitados às articulações usadas no chute. | Rig, segmentos físicos, juntas, eixos locais, limites, suporte do corpo e correspondência entre esqueleto e colisores. |
| Corrida | Um clique inicia a corrida automática em direção à bola. | Como produzir a corrida, velocidade e trajetória; distância de transição; como preservar pose e velocidade ao entrar na fase controlada. |
| Controles | Há comandos para alterar o movimento da perna nas fases de recuo e avanço; quatro comandos é somente uma hipótese inicial revisável. A quantidade de ações disponíveis depende dos movimentos que ainda podem ser realizados no estado atual. | Quais ações independentes ficam expostas em cada estado, quais movimentos continuam automáticos, mapeamento para dispositivos físicos, efeito de apertar/segurar, sensibilidade, remapeamento e como representar movimentos simultâneos. |
| Força | A preparação com maior altura deve possibilitar um chute potencialmente mais forte. | Como obter esse efeito por trajetória, torques, velocidade do pé e contato, sem adicionar força artificial à bola. |
| Câmera lenta | Começa ao se aproximar da bola; continua durante o contato; termina após a separação física. | Relógio usado pela simulação, relógio da contagem regressiva, fator de escala, atualização da animação e critério robusto de separação/recontato. |
| Cenários | Faltas são o exemplo desta sequência; o modo também prevê faltas com/sem barreira, pênaltis e escanteios. | Quais cenários reutilizam a mesma sequência e quais exigem outra posição inicial ou ajuste de fase. |

## 5. Ordem de pesquisa para futura implementação

1. Confirmar o rig humanoide completo e documentar os segmentos e eixos articulares necessários à corrida e ao chute.
2. Definir como a corrida automática leva o personagem até a distância de transição e como a pose passa à fase controlada sem salto ou teleporte.
3. Fundamentar o controle da perna nas duas fases: alvos de movimento, flexão/extensão, velocidade, limites e orientação do tornozelo; derivar as ações disponíveis de cada estado, mantendo quatro apenas como hipótese inicial revisável.
4. Definir o temporizador e a relação entre tempo de jogo, tempo real e câmera lenta; separar ações semânticas das entradas físicas e remapeáveis.
5. Fundamentar o contato pé–bola, a detecção durante movimento rápido, a resposta bilateral e o fim do contato.
6. Validar os resultados de chute forte, contato excêntrico, raspão, erro e saída da câmera lenta; manter lacunas experimentais explícitas.

O roteiro técnico inicial está em [[5.2 - Movimento articulado dos personagens - técnicas, dados e roteiro de pesquisa]]. A pesquisa focada está organizada em [[6.0 - Roteiro da pesquisa técnica]], [[6.1 - Pesquisa técnica do controle focado]] e [[6.2 - Síntese técnica para implementação]]. Este documento registra **o que o modo deve fazer**; os documentos técnicos registram **o que a evidência sustenta e o que ainda falta decidir**.
