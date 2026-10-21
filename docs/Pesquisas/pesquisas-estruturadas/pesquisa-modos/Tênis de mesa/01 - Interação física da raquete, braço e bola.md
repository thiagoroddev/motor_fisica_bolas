# Interação física da raquete, braço e bola no tênis de mesa

**Estado:** levantamento ampliado de evidências e caminhos de pesquisa; não seleciona um modelo final.
**Escopo:** ação física de alcançar, interceptar e direcionar a bola usando raquete, mão e braço. O objetivo pesquisado é devolver a bola em uma trajetória que chegue ao lado oposto e possa dificultar a resposta. Regras, pontuação e características próprias da bola ficam fora deste documento.
**Bola-base:** [[../../pesquisa-bolas/ping-pong/3. Síntese em uma única bola de ping-pong]].
**Método:** [[../01 - Modelo de pesquisa por modo de jogo]].

## 1. Objetivo físico e sequência da ação

A raquete precisa chegar à região de encontro com a bola, apresentar uma orientação de face adequada e levar velocidade linear e angular ao ponto de contato. A interação transforma a velocidade e o spin que chegam em uma nova velocidade, direção e rotação. A devolução também depende de erro de tempo, posição, orientação e velocidade; uma animação pode sugerir o golpe, mas não deve corrigir a bola depois do contato.

A sequência a investigar é:

1. deslocar e orientar tronco, ombro e braço para interceptar a trajetória;
2. acelerar antebraço, mão e raquete até o ponto e o instante do encontro;
3. combinar compressão aproximadamente normal da face com movimento tangencial de raspagem;
4. transmitir o impulso à bola e a reação à raquete, à mão e aos segmentos articulados;
5. permitir que a raquete recue/rotacione e que o braço acompanhe e se reorganize para a próxima ação.

Ainda estão em aberto a representação da intenção do jogador (por exemplo, direção e intensidade desejadas), a forma de convertê-la em movimento articular e quanto do gesto deve ser fisicamente livre. A pesquisa não escolhe eixos de controle nem uma animação canônica.

## 2. Corpos, estados e contatos

| Parte | Estado relevante | Interação a investigar | Questão ainda aberta |
|---|---|---|---|
| Bola | Velocidade, rotação e deformação descritas no dossiê da bola | Impulso normal e tangencial, com contato curto contra a cobertura | Quais variáveis de entrada bastam para prever velocidade, spin e desvio de saída? |
| Face da raquete | Posição, orientação e velocidade no ponto atingido | Borracha, espuma e lâmina transmitem cargas em série | É suficiente uma lei equivalente de contato ou a camada da borracha precisa aparecer explicitamente? |
| Raquete inteira | Massa distribuída, centro de massa, tensor de inércia e vibração | Impacto central ou deslocado gera translação, rotação e vibração | Qual efeito vem da massa/inércia global e qual depende das propriedades locais da face? |
| Mão e braço | Posição e velocidade dos segmentos; limites e torques das juntas | A pegada transmite força e torque e condiciona a massa efetiva | Como representar aperto e articulações sem presumir que o braço é rígido? |
| Corpo do jogador | Apoio e movimento do tronco e dos membros | Posiciona a raquete antes do golpe e recebe a reação | Qual nível corporal altera materialmente o contato, e qual pode ficar fora da primeira bancada? |

## 3. Mapa de evidências

| Evidência | Tipo, configuração e observação | Alcance e limite |
|---|---|---|
| Rinaldi et al., impacto em camadas poliméricas | **Experimento + modelo numérico.** Testaram bola contra amostras de espuma e de espuma com camada externa, com velocidade incidente de 14 m/s, ângulos de 0°, 30° e 60° e spins de 0, 33 e 66 rotações/s. Mediram restituição linear, razão de spin e ângulo de desvio. | A resposta mudou com a condição e com a camada. O modelo de elementos finitos reproduziu razoavelmente a restituição em alguns casos, mas divergiu mais em spin e desvio; o artigo identifica o contato tangencial/atrito como lacuna e não mediu diretamente as forças normais e tangenciais com uma célula de carga. São ensaios de componentes, não uma raquete completa nem um braço humano. |
| Kawazoe e Suzuki, sistema bola–raquete–braço | **Caracterização experimental e análise não linear.** A massa reduzida da raquete manejada depende do ponto na face; o tempo de contato foi ligado ao período natural do conjunto bola–borracha–raquete. A análise encontrou pico de potência de retorno da raquete a 16 cm da extremidade do cabo e queda com maior velocidade de impacto. | O braço alterou a massa reduzida calculada, mas pouco a velocidade de retorno da bola nas condições analisadas, devido à massa pequena da bola em comparação com a raquete. É evidência contra assumir que o braço sempre domina o resultado do impacto; não elimina a necessidade de medir a reação do braço ou representar gestos. |
| Correlações entre junta e velocidade da raquete | **Cinemática observacional.** Em dez atletas juvenis de elite, mulheres, foram comparadas velocidades angulares de segmentos/juntas e a velocidade da raquete em golpes topspin de direita e de esquerda. As associações variaram com o tipo de golpe. | Ajuda a definir grandezas e relações para observar, mas correlação em uma amostra treinada não fornece torques causais nem um comando universal. Não define os controles do jogo. |
| Revisões de biomecânica da modalidade | **Revisão de escopo.** A literatura revisada inclui estudos sobre trabalho da mão, diferentes golpes e níveis de experiência, mas não cobre igualmente todos os gestos e populações. | Serve para localizar viés de cobertura: muito do material descreve gesto/cinemática; isso não equivale a curvas completas de força e contato para parametrizar uma simulação. |
| Modelos de quique para robótica | **Pré-publicação recente de robótica.** Uma coleta com câmera de alta velocidade e estimativa de spin compara respostas de diferentes borrachas; o trabalho relata variação de restituição e resposta tangencial conforme estado de entrada e material, usando um modelo de contato impulsivo com correção estatística. | É uma referência de modelagem e de dados para raquete–bola, não evidência de movimento humano nem prova de que a abordagem generalize a qualquer borracha. Deve ser tratada como trabalho emergente até avaliação e reprodução independentes. |

Fontes: [Rinaldi et al., 2019](https://www.mdpi.com/2076-3417/9/1/158), [Kawazoe e Suzuki, 2003](https://www.jstage.jst.go.jp/article/nctam/52/0/52_0_163/_article/-char/en), [correlações de velocidade angular em golpes topspin](https://pmc.ncbi.nlm.nih.gov/articles/PMC5950751/), [revisão de escopo de biomecânica](https://www.mdpi.com/2076-3417/10/15/5203) e [modelo de quique para robótica, preprint](https://arxiv.org/abs/2604.11349).

## 4. O que o protótipo representa hoje

O tipo InteractorTool::Racket em src/physics/interactor.rs fornece um preset com massa efetiva-base de 0,32 kg, restituição anatômica 1,08, atrito 0,82 e restituição tangencial 0,62. Esses números são parâmetros internos do protótipo; não identificam uma raquete, borracha, ponto da face ou gesto medido.

ArticulatedStriker carrega ponto de contato, normal, velocidade do golpeador, massa efetiva, rigidez articular e propriedades de contato. O solver inclui a massa efetiva do outro corpo no cálculo do impulso, mas aplica as mudanças de velocidade e spin somente à bola. Não existe estado dinâmico de raquete com tensor de inércia, mão/ braço articulados ou reação do impulso. Também não há um modelo do contato da borracha que distinga compressão e raspagem por parâmetros medidos.

A diferença relevante para o objetivo é entre prescrever um golpe e simular uma interação em que o estado de ambos os lados muda. O preset atual pode ser referência inicial para comparar saídas, mas não é validação de um golpe de tênis de mesa.

## 5. Famílias de modelo a comparar depois

| Família | O que permite investigar | O que deixa sem resposta | Dados necessários |
|---|---|---|---|
| Impulso instantâneo com massa efetiva e parâmetros fixos | Baseline simples de velocidade, spin e direção de saída | Dependência por ângulo, spin, material, ponto e velocidade; resposta após impacto | Curvas de saída sob condições de entrada controladas |
| Massa efetiva variável por ponto da face | Efeito da distribuição de massa e do apoio no punho sobre o impacto | Deformação da borracha e transição entre agarrar e deslizar | Massa, inércia, eixo de rotação/pegada e medições por posição |
| Contato normal/tangencial complacente | Duração, armazenamento e perda de energia, stick-slip e geração de spin | Complexidade e identificabilidade dos parâmetros; interação com as camadas reais | Rigidez, dissipação e fricção para faixa de velocidades e incidências |
| Mapa empírico dependente do estado | Interpolar respostas observadas em velocidade, spin, face e material | Extrapolação fora da amostra, comportamento físico entre pontos e reação no braço | Conjunto amplo e rastreável de ensaios, com incerteza |
| Elementos finitos da bola e da face | Deformação local, área de contato e resposta dos materiais | Custo de construção/execução e dificuldade de usar diretamente em jogo | Geometria e constitutivos medidos; validação de contato |
| Raquete prescrita, corpo rígido ou braço articulado | Compara, respectivamente, gesto imposto, recuo rígido e transmissão por juntas | Cada nível acrescenta graus de liberdade e parâmetros | Cinemática do gesto, inércias segmentares, limites articulares e resposta de punho |

Essas famílias são alternativas para a pesquisa; nenhuma foi escolhida. O estudo de 2003, por exemplo, sugere que a massa reduzida local pode explicar a raquete sem começar por um braço completo. Já os estudos de cinemática tratam a geração de velocidade e mostram variação do gesto. Precisamos manter separados o problema do contato curto e o problema de produzir o movimento que leva a raquete até ele.

## 6. Perguntas de pesquisa e dados que faltam

- Qual conjunto mínimo de variáveis de entrada prevê as três saídas importantes para o objetivo: velocidade/direção, rotação e altura da devolução?
- Como variam restituição e impulso tangencial com velocidade, incidência, spin recebido, ponto da face, borracha, espuma e lâmina?
- É observável a duração do contato de forma confiável nas fontes disponíveis? Que efeito ela tem sobre a saída e sobre a reação no punho?
- Quando a massa reduzida no ponto de impacto basta, e quando é necessário incluir vibração e deformação local da face?
- Quais intervalos de velocidade da raquete e movimento articular representam a população e o nível de controle que o produto quer oferecer?
- Como distinguir dados de atletas treinados, novatos, aparatos robóticos e ensaios de material sem combinar populações como se fossem uma distribuição?
- Que erros de tempo, posição e orientação devem aparecer como contato perdido, contato excêntrico ou saída diferente, sem correção artificial?

Ainda faltam, especialmente, conjuntos de dados cruzando simultaneamente velocidade, ângulo, spin recebido, posição na face e resposta do braço; identificação de borracha/espuma/lâmina; propriedades de massa e inércia de uma raquete selecionada; curvas de força ao longo do contato; e medidas comparáveis para mais de um perfil de jogador.

## 7. Matriz para futuras bancadas

| Caso de investigação | Variáveis de entrada | Saídas a registrar | Comparação a buscar |
|---|---|---|---|
| Contato quase normal e próximo do centro | Velocidade relativa e configuração da face | Velocidade de saída, duração, rotação e recuo | Ensaios de impacto frontal e identificação da raquete |
| Contato oblíquo com spin recebido | Ângulo, spin, direção de raspagem e velocidade tangencial | Restituição, spin de saída, desvio e condição de escorregamento | Dados de Rinaldi por material e ângulo |
| Impacto em diferentes pontos da face | Posição longitudinal/lateral e orientação da raquete | Massa reduzida, recuo, rotação, velocidade da bola | Análise de massa reduzida versus corpo rígido |
| Gesto humano repetido | Sequência articular, velocidade da mão e ponto de contato | Variabilidade, erro, resposta da bola e recuperação | Estudos de cinemática com população e protocolo explícitos |
| Limite de generalização | Material ou estado de entrada fora do conjunto de ajuste | Erro de velocidade, spin e desvio | Mapa empírico contra contato físico interpretável |

## 8. Registro provisório, sem decisão final

As fontes mostram que uma restituição normal constante não resume todos os resultados; ponto de impacto, resposta tangencial, material e gesto podem ter efeitos distintos. Também mostram que massa efetiva localizada pode capturar parte do efeito do braço, embora não descreva por si só movimento articular ou reação bilateral.

A síntese posterior deverá comparar quais mecanismos realmente alteram o resultado percebido do modo, quanto custam de medir e simular e que erro cada família produz. Esta pesquisa não define ainda a arquitetura, o controle, os materiais finais nem a fidelidade da animação.

### Fora deste dossiê

Regras, pontuação, saque, tática adversária e propriedades da mesa/rede. O contato da bola com a mesa ou a rede é uma interação ambiental própria; não é inferido a partir dos estudos de raquete.

## Referências

- Rinaldi, R. G. et al. [Table Tennis Ball Impacting Racket Polymeric Coatings: Experiments and Modeling of Key Performance Metrics](https://www.mdpi.com/2076-3417/9/1/158). *Applied Sciences*, 2019.
- Kawazoe, Y.; Suzuki, D. [Prediction of Table Tennis Racket Restitution Performance Based on the Impact Analysis](https://www.jstage.jst.go.jp/article/nctam/52/0/52_0_163/_article/-char/en). *Theoretical and Applied Mechanics Japan*, 2003.
- [Correlations between Angular Velocities in Selected Joints and Velocity of Table Tennis Racket during Topspin Forehand and Backhand](https://pmc.ncbi.nlm.nih.gov/articles/PMC5950751/).
- [Biomechanics of Table Tennis: A Systematic Scoping Review of Playing Levels and Maneuvers](https://www.mdpi.com/2076-3417/10/15/5203).
- [Learning Racket-Ball Bounce Dynamics Across Diverse Rubbers for Robotic Table Tennis](https://arxiv.org/abs/2604.11349). Preprint.
- Base física da bola: docs/Pesquisas/pesquisas-estruturadas/pesquisa-bolas/ping-pong/3. Síntese em uma única bola de ping-pong.md.
