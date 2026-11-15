# Pesquisa ampla de interações físicas por modo

**Estado:** mapa de quatro levantamentos em expansão; a síntese comparativa e as decisões técnicas ficam para uma etapa posterior.
**Objetivo:** estudar o que o jogador precisa fazer fisicamente em cada modo, quais dados e modelos existem e o que falta para decidir com evidência. As pesquisas usam o estudo anterior de futebol de campo como referência de estilo, mas não pressupõem uma mecânica corporal igual entre modos.

## Escopo e leitura dos dossiês

Os dossiês se concentram no objetivo físico, no ciclo da ação, nos corpos e contatos, nas evidências de laboratório/biomecânica/modelagem, na lacuna do protótipo e nas famílias de solução que ainda precisam ser comparadas. Não pesquisam regras, pontuação ou tática. Também não repetem massa, deformação, aerodinâmica, spin de voo ou outras propriedades que já pertencem às sínteses das bolas em pesquisa-bolas.

Cada evidência deve ser lida com seu tipo e condição: medida experimental, observação cinemática, simulação, modelo analítico, revisão ou analogia robótica. Uma fonte pode fundamentar uma pergunta sem oferecer parâmetros transferíveis ao jogo. Um achado de população pequena, aparato específico ou componente isolado não é uma constante universal.

| Modo | Objetivo físico em estudo | Interação central | Evidência que amplia o estudo | Lacuna destacada | Dossiê |
|---|---|---|---|---|---|
| Tênis de mesa | Alcançar e devolver a bola com direção, velocidade e rotação | Borracha/lâmina, raquete, mão e braço | Impacto de camadas poliméricas, massa reduzida por ponto da face e cinemática de golpes | Resposta tangencial e dependência por material/estado; relação entre massa efetiva, gesto e reação bilateral | [Raquete, braço e bola](Tênis%20de%20mesa/01%20-%20Interação%20física%20da%20raquete,%20braço%20e%20bola.md) |
| Tênis de campo | Acelerar e orientar a raquete para devolver a bola | Encordoamento, aro, pegada, braço e punho | Impacto oblíquo, localização do impacto, tensão da pegada e vibração | Massa local, deformação das cordas, torque articular e efeito da velocidade/posição | [Raquete, braço e bola](Tênis%20de%20campo/01%20-%20Interação%20física%20da%20raquete,%20braço%20e%20bola.md) |
| Beisebol | Sincronizar o taco com a chegada e redirecionar a bola | Bola/taco, duas pegadas, braços e tronco | Impactos oblíquos, resposta flexível do taco e geração de velocidade por cadeia corporal | Bola em movimento, massa efetiva por ponto, flexão e reação nas duas mãos | [Taco, mãos e bola](Beisebol/01%20-%20Interação%20física%20do%20taco,%20mãos%20e%20bola.md) |
| Basquete | Conduzir, receber, passar e arremessar por contatos diferentes | Palma, dedos, punho, braço, bola e piso | Coordenação do drible, pressão da mão, cinemática de liberação e robótica complacente | Forças humanas no contato, múltiplos pontos, pega e soltura entre tarefas | [Mão, braço e bola](Basquete/01%20-%20Interação%20física%20da%20mão,%20braço%20e%20bola.md) |
| Sorteio (demonstração, sem jogador; acrescentado em 15/11/2026) | Misturar 60 bolas de borracha num globo e capturar uma por vez | Bola–bola, bola–barras giratórias, bola–parede e captura | Patente da Ryo-Catteau, fotos do fabricante e transmissões oficiais da Caixa | Rotações das barras, espessura da parede e atrito com acrílico | [Roteiro](Sorteio/00%20-%20Roteiro%20de%20pesquisa%20do%20modo%20Sorteio.md) e [Globo Stresa](Sorteio/01%20-%20Globo%20Stresa,%20mistura%20e%20captura.md) |

## Comparação preliminar dos ciclos

| Questão | Raquetes | Taco de beisebol | Mão no basquete |
|---|---|---|---|
| Duração típica que define o evento | Impacto curto e deformação do alvo/bola | Impacto curto com vibração e offset espacial | Alterna contato curto, contato sustentado, soltura e rebote no piso |
| Variável espacial que merece estudo | Ponto na face e orientação da raquete | Ponto ao longo e ao redor do barril | Região da palma/dedos e número de mãos |
| Acoplamento com o corpo | Uma pegada/punho e braço | Duas mãos, punhos, braços e tronco | Múltiplos contatos da mão, punho e braço |
| Dados fortes já encontrados | Restituição, spin/desvio e massa reduzida local em estudos delimitados | Saída do impacto oblíquo e sensibilidade a material/posição | Coordenação, pressão e cinemática de liberação |
| Lacuna em comum | Reação bilateral ligada aos segmentos e controle humano | Reação distribuída às duas mãos e taco | Força-tempo e transição entre contato/pega/soltura |

A tabela compara perguntas, não escolhe arquitetura. Mesmo quando a física do impulso é compartilhada, as geometrias e os regimes de contato diferem. É cedo para fundir borracha, cordas, taco e mão em um perfil de material comum.

## Lacunas comuns a acompanhar

- Resposta bilateral: o código usa a massa efetiva do interator no cálculo do impacto, mas atualiza apenas a bola. Nenhum dos quatro casos tem uma cadeia física completa conectada ao contato no protótipo atual.
- Movimento antes do contato: as fontes de cinemática descrevem amostras e gestos delimitados; falta relacionar intenção do jogador, controle articular, erro de encontro e estado de contato.
- Contato normal e tangencial: restitution, atrito, stick-slip, complacência e vibração têm efeitos distintos e variáveis por condição.
- Efetividade local: massa efetiva e resposta do implemento podem depender do ponto e do apoio, enquanto um escalar único apaga essa distribuição.
- Validação: cada dossiê propõe uma matriz de condições para uma bancada posterior; dados de bolas continuam ligados às suas fontes canônicas e não são repetidos aqui.
- Representatividade: separar medidas de atletas treinados, novatos, amostras pequenas, equipamento específico, robôs e simulações.

## Famílias de pesquisa ainda abertas

1. Usar o golpeador escalar atual como baseline e identificar o que ele consegue prever.
2. Comparar contato impulsivo com massa efetiva localizada e contato complacente com força ao longo do tempo.
3. Avaliar quando implementar a dinâmica rígida do implemento e quando a flexibilidade/modalidade muda uma medida relevante.
4. Comparar movimento prescrito com segmentos e juntas acionados por controle limitado.
5. Para basquete, estudar estados explícitos de contato, absorção, pega, empurrão e soltura, sem forçar a bola após ela deixar a mão.
6. Só depois reunir as evidências numa síntese de decisões, indicando para cada decisão o benefício observado, os dados em falta e o custo de fidelidade.

Esta lista organiza as perguntas para a próxima rodada; não constitui plano de implementação nem seleção de dependência.

## Referências de engenharia para consulta, sem escolha de ferramenta

| Referência | O que permite estudar | O que não resolve automaticamente |
|---|---|---|
| Solver físico atual | Comparação com o estado implementado, resposta específica da bola e baseline de golpe | Reação no interator e segmentos; calibração das quatro interfaces |
| Rapier com integração para Bevy | Corpos rígidos, juntas, contatos e detecção contínua | Parâmetros experimentais de raquetes/taco/mão e integração com o solver especializado |
| MuJoCo | Referência de simulação multijunta, contatos e atuadores | Dados anatômicos/esportivos, integração ECS e decisão de qual contato é necessário ao produto |

A documentação oficial do Rapier e o catálogo de plugins do Bevy e do MuJoCo são referências de capacidade, não uma recomendação final: [Rapier](https://rapier.rs/docs/), [plugins do Bevy](https://bevy.org/assets/), [MuJoCo: visão geral](https://mujoco.readthedocs.io/en/stable/overview.html) e [licença Apache-2.0 do MuJoCo](https://github.com/google-deepmind/mujoco/blob/main/LICENSE). A versão do Bevy indicada no contexto do projeto diverge da dependência local; isso já está anotado no registro da tarefa e não é resolvido por esta pesquisa.

## Referências canônicas das bolas

- [[../pesquisa-bolas/ping-pong/3. Síntese em uma única bola de ping-pong]]
- [[../pesquisa-bolas/tenis de campo/3. Síntese em uma única bola de tênis]]
- [[../pesquisa-bolas/beisebol/3. Síntese em uma única bola de baseball - beisebol]]
- [[../pesquisa-bolas/Basquete/3-Síntese em uma única bola de basquete]]

## Relação com a pesquisa anterior de futebol

A cadeia de investigação permanece compatível com o estudo de movimento articulado do futebol: intenção/ação → controle do movimento → dinâmica e contato → pose apresentada. A semelhança está no método de separar essas camadas; as juntas, massas, controles e contatos ainda precisam ser pesquisados para cada modo.

Documento de referência: [[Futebol de campo/01 - Controle focado/5.2 - Movimento articulado dos personagens - técnicas, dados e roteiro de pesquisa]].
