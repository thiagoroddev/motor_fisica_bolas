# Interação física da mão, braço e bola no basquete

**Estado:** levantamento ampliado de evidências e caminhos de pesquisa; não seleciona um modelo final.
**Escopo:** conduzir, receber, passar e arremessar a bola por interação entre mão, braço e bola. O objetivo físico pesquisado é levar a bola ao cesto ou a um colega por uma trajetória produzida pelo jogador. Regras, faltas, pontuação e propriedades próprias da bola ficam fora.
**Bola-base:** [[../../pesquisa-bolas/Basquete/3-Síntese em uma única bola de basquete]].
**Método:** [[../01 - Modelo de pesquisa por modo de jogo]].

## 1. Objetivo físico e ciclos de ação

A mão não atua apenas como um golpeador de um único instante. No basquete há ações com contato e estados diferentes:

| Ação | Ciclo físico | Efeito pretendido |
|---|---|---|
| Conduzir | mão empurra/guiará a bola; a bola se solta, voa e toca o piso; a mão a reencontra | manter cadência e controlar a subida, direção e altura |
| Receber | mão(s) encontra(m) bola em movimento, cede(m) e estabiliza(m) | absorver velocidade sem quicar para longe ou atravessar a mão |
| Passar | mão e braço aceleram a bola e depois deixam de tocá-la | definir direção, velocidade e spin no momento da liberação |
| Arremessar | braço e corpo sustentam/aceleram a bola; dedos e punho participam do último contato | criar uma trajetória livre que alcance o cesto |

A mão pode guiar, empurrar, amortecer ou soltar. Por isso, um comando de trajetória não pode continuar forçando a bola depois da soltura. Também não se deve supor que a mesma geometria ou o mesmo impulso sirvam para drible, recepção e arremesso.

Ainda faltam decisões de produto sobre quanto o jogador controla a mão e os dedos, se a pegada é uma ação explícita e qual erro deve aparecer em cada ciclo. A pesquisa registra possibilidades e evidências, sem definir a interface ou automatizar um gesto ideal.

## 2. Corpos, estados e contatos

| Parte | Estado relevante | Interação a investigar | Perguntas abertas |
|---|---|---|---|
| Bola | Translação, spin e deformação da base do modo | Contato alternado com mão, piso e eventualmente cesto | Como separar resposta própria da bola da ação da mão? |
| Palma | Pose, velocidade e superfície de contato | Contato relativamente amplo e pressão distribuída | Uma superfície rígida ou uma camada complacente representa o empurrão e a recepção? |
| Dedos | Posições e velocidades individuais ou em grupos | Contatos múltiplos, rotação e direção da soltura | Quantos proxies são necessários antes que a fidelidade adicional não altere o resultado? |
| Punho e braço | Juntas, massa, inércia, torques e velocidade | Absorção e transmissão de impulso; sequência até a liberação | Que parte do gesto precisa ser dinâmica em cada ação? |
| Piso | Superfície de rebote entre contatos com a mão | Resposta da bola durante o voo sem toque humano | O drible é um ciclo mão–bola–piso–bola–mão, não um contato único |
| Aro/tabela | Alvos/contatos ambientais | A bola pode colidir após a soltura | O contato com cesto é outra etapa física, fora do modelo da mão |

## 3. Mapa de evidências

| Evidência | Tipo, configuração e observação | Alcance e limite |
|---|---|---|
| Coordenação durante drible | **Experimento humano.** Um estudo recrutou 16 pessoas: oito novatas e oito atletas universitárias; uma foi excluída da análise. Variou experiência, cadência e tarefa de precisão, registrando movimento e desempenho. Relatou diferenças no padrão de coordenação e no tempo de contato da mão com a bola. | A amostra é pequena e não fornece por si só uma lei de força-tempo e atrito para qualquer drible. Ajuda a definir medidas de coordenação e variabilidade, não a fixar uma mão ideal. |
| Pressão da mão no arremesso | **Medição com sensores piezoresistivos.** Jogadores universitários arremessaram com sensores na palma e nos dedos; o estudo relata distribuição dinâmica desigual e participação do indicador na direção/força final. | É pressão local durante a ação, não um conjunto universal de forças tridimensionais nem parâmetros de contato para simular dedos e palma. A população e o aparelho precisam ser mantidos junto dos resultados. |
| Cinemática de liberação | **Captura de movimento sem marcadores.** Trinta e quatro homens recreativamente ativos com experiência prévia fizeram dez lances livres cada; o sistema registrou a sequência até a bola deixar a mão. As variáveis incluíram movimento articular, posição e características da liberação. | Descreve postura e cinemática de uma tarefa/população delimitadas; não mede diretamente força de cada dedo nem a reação durante o contato. |
| Modelos do movimento do arremesso | **Modelo analítico.** Modelos do braço relacionam velocidades/ângulos articulares à velocidade, ângulo e rotação de saída, comparando movimento só da mão, mão/antebraço e braço completo. | Mostram que diferentes combinações de juntas podem produzir resultados de saída semelhantes. Não demonstram qual controle é mais legível ou divertido no jogo e não fornecem um modelo completo de contato. |
| Recepção com mão em movimento | **Experimento motor humano fora de uma amostra específica de basquete.** Um estudo de captura com pessoas pegando bola projetada variou tempo de voo e altura de chegada; sincronização do fechamento da mão e velocidade do punho se associaram ao resultado da captura. | É evidência relacionada para formular questões de recepção, mas não substitui medições específicas de basquete, de duas mãos ou de diferentes bolas. |
| Drible robótico com complacência | **Experimento de robótica em bancada.** Num sistema manipulador, uma bola aproximou-se do atuador a 1,4 m/s. A configuração rígida registrou pico de força acima de 220 N e contato de cerca de 20 ms; a extremidade complacente reduziu o pico para cerca de 25 N e manteve uma fase de contato contínuo no ciclo. | É um robô/end-effector, não uma mão humana. Demonstra o efeito que a complacência pode ter no mesmo tipo de tarefa e oferece uma alternativa a comparar, mas os valores não são parâmetros humanos. |

Fontes: [Dribble Accuracy and Arm Coordination Pattern According to Motor Expertise and Tempo](https://pmc.ncbi.nlm.nih.gov/articles/PMC10218343/), [Finger and Palm Dynamic Pressure Monitoring for Basketball Shooting](https://onlinelibrary.wiley.com/doi/10.1155/2017/9352410), [Biomechanical characteristics of proficient free-throw shooters](https://pmc.ncbi.nlm.nih.gov/articles/PMC10436204/), [Comparison of Shooting Arm Motions in Basketball](https://www.sciencedirect.com/science/article/pii/S187770581630649X), [Grasping in One-Handed Catching in Relation to Performance](https://pmc.ncbi.nlm.nih.gov/articles/PMC4938428/) e [experimentos de drible com extremidade rígida e complacente](https://mediatum.ub.tum.de/doc/1071940/289260.pdf).

## 4. O que o protótipo representa hoje

src/physics/interactor.rs não define mão, palma, dedos, pega, punho ou braço. DirectLaunch em src/physics/interactor.rs determina diretamente velocidade e spin da bola; isso serve como comparação para a trajetória da bola, mas não representa a ação que a produziu. ArticulatedStriker descreve um golpe prescrito e não um contato de duração variável com superfícies múltiplas.

O solver usa massa efetiva do interator no cálculo do impulso, mas aplica a resposta somente à bola. Não há reação nos segmentos do braço, transição persistente entre contato/pega/soltura, limite de força da mão ou sequência acoplada entre drible, voo e impacto no piso.

Assim, a diferença principal para o objetivo do modo é de classe de interação: um impulso pontual pode servir para passe/arremesso como baseline, mas não descreve automaticamente a recepção amortecida ou o ciclo do drible. Os parâmetros e a geometria da bola continuam na sua síntese própria.

## 5. Famílias de modelo a comparar depois

| Família | O que permite investigar | Limite principal | Dados necessários |
|---|---|---|---|
| Lançamento direto com velocidade/spin definidos | Baseline de trajetória e alvo sem interator | Não relaciona resultado ao gesto ou à mão | Condições de saída para separar física da bola da física da mão |
| Mão rígida com um ponto/superfície | Primeiro estudo de colisão, orientação e reação simples | Perde dedos, pressão distribuída, pega e soltura | Velocidade/orientação da mão e saída observada |
| Palma e grupos de dedos como proxies | Distribuição espacial de contato, direção e spin na saída | Pode criar forças concorrentes e geometria complexa | Pressão/força por região e tolerância a contato simultâneo |
| Mão complacente | Janela de contato, absorção e empurrão contínuo | Rigidez e amortecimento não são conhecidos para a mão do jogo | Curvas de contato por tarefa/velocidade |
| Restrição temporária de pega com força limitada | Estado de segurar/receber e soltar por comando | Restrição rígida ou cinemática pode injetar energia e esconder escorregamento | Duração, força limite e condição de transição de pega/liberação |
| Braço por juntas e motores limitados | Reação articular e formação de movimento antes/depois do contato | Ganhos e limites dependem de população/escala; não resolve dedos sozinho | Cinemática, inércias e torques por tarefa |
| Contato + estado de ação | Distingue drible, recepção, condução e soltura | Precisa definir transições observáveis e evitar estados que forcem bola sem contato | Séries temporais que marquem início/fim de contato e liberação |

Uma pesquisa posterior deve comparar precisão de saída, erro de contato, continuidade do ciclo, reação no braço e custo de controle. Não se pode inferir que um modelo de recebimento sirva ao drible e ao arremesso só porque todos usam a mão.

## 6. Perguntas de pesquisa e dados que faltam

- Qual a duração, força e área de contato na palma/dedos em cada ação e como variam com velocidade, direção e habilidade?
- A mão do drible fica em contato contínuo ou alterna empurrão/voo? Como esse padrão muda com altura e cadência?
- O modelo precisa distinguir palma e dedos para reproduzir direção e spin, ou uma mão de baixa resolução já preserva o objetivo?
- Como a mão deve ceder à bola que chega para absorver o impulso sem uma pega rígida que apague a física?
- Em que instante e por qual condição termina o contato no passe e no arremesso? Qual a contribuição observável do último toque para o spin?
- Como representar recepção com uma ou duas mãos, incluindo diferenças de orientação e força?
- Que erros do jogador devem continuar possíveis e como separar contato perdido, bola atravessando uma colisão e soltura fora do alvo?
- Que parte do resultado vem de controle articular do braço e que parte vem do contato mão-bola?

As lacunas centrais são medições temporais/espaciais de força e pressão em mão e bola, cinemática sincronizada com o instante de contato, parâmetros de dedos/palma e força de preensão, transições observáveis de pega e soltura e variação entre jogadores. O estudo robótico ajuda a comparar complacência, mas não preenche os dados humanos.

## 7. Matriz para futuras bancadas

| Caso de investigação | Variáveis de entrada | Saídas a registrar | Comparação a buscar |
|---|---|---|---|
| Drible vertical periódico | Cadência, trajetória do punho e força de intenção | Duração do contato, altura/cadência, impulso e estabilidade | Dados de coordenação humana e robótica, separados |
| Drible com desvio | Orientação da palma e região dos dedos | Velocidade lateral, spin e contato perdido | Mão de baixa resolução versus múltiplos proxies |
| Recepção de bola que chega | Velocidade/direção e velocidade da mão | Redução relativa da velocidade, duração, força transmitida ao braço | Estudos de captura e medição de basquete, explicitando transferibilidade |
| Passe/arremesso | Sequência do braço, contato terminal e soltura | Velocidade, ângulo, altura e spin no instante de liberação | Modelos analíticos e cinemática observada |
| Recepção com duas mãos | Separação e orientação das palmas | Distribuição de impulso, estabilidade e erro da bola | Contato simultâneo versus aproximação agregada |
| Mudança de tarefa | Contato→voo→piso ou contato→soltura | Estado da bola, reação e ausência de força após liberar | Máquina de estados de interação versus restrição contínua |

## 8. Registro provisório, sem decisão final

A evidência confirma que o basquete combina tarefas de contato diferentes e que coordenação, pressão da mão, movimento de braço e estratégia de complacência afetam perguntas distintas. Dados sobre a saída do arremesso não substituem medições de contato; dados de robô ajudam a comparar famílias de modelo, mas não podem ser copiados como dados de mão humana.

A síntese posterior deverá decidir quais ações são centrais ao produto, comparar os níveis de representação e identificar as medidas necessárias. Esta pesquisa não fecha topologia da mão, controle, estado de pega ou dependência física.

### Fora deste dossiê

Regras de condução, faltas, pontuação, tática e animação final. O piso, aro e tabela são contatos ambientais que precisam de critérios próprios; não são parâmetros de mão–bola.

## Referências

- [Dribble Accuracy and Arm Coordination Pattern According to Motor Expertise and Tempo](https://pmc.ncbi.nlm.nih.gov/articles/PMC10218343/). *International Journal of Environmental Research and Public Health*, 2023.
- Hung et al. [Finger and Palm Dynamic Pressure Monitoring for Basketball Shooting](https://onlinelibrary.wiley.com/doi/10.1155/2017/9352410). *Journal of Sensors*, 2017.
- Cabarkapa et al. [Biomechanical characteristics of proficient free-throw shooters—markerless motion capture analysis](https://pmc.ncbi.nlm.nih.gov/articles/PMC10436204/). *Frontiers in Sports and Active Living*, 2023.
- [Comparison of Shooting Arm Motions in Basketball](https://www.sciencedirect.com/science/article/pii/S187770581630649X).
- [Grasping in One-Handed Catching in Relation to Performance](https://pmc.ncbi.nlm.nih.gov/articles/PMC4938428/).
- [Dribbling experiments with rigid and compliant robot end-effectors](https://mediatum.ub.tum.de/doc/1071940/289260.pdf).
- Base física da bola: docs/Pesquisas/pesquisas-estruturadas/pesquisa-bolas/Basquete/3-Síntese em uma única bola de basquete.md.
