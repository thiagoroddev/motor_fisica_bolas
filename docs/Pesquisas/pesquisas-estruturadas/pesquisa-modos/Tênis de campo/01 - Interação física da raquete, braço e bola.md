# Interação física da raquete, braço e bola no tênis de campo

**Estado:** levantamento ampliado de evidências e caminhos de pesquisa; não seleciona um modelo final.
**Escopo:** cadeia física que alcança a bola, acelera a raquete e transforma o contato em uma devolução. Regras, pontuação e propriedades da bola ficam fora; a rede aparece apenas como contato ambiental a pesquisar separadamente.
**Bola-base:** [[../../pesquisa-bolas/tenis de campo/3. Síntese em uma única bola de tênis]].
**Método:** [[../01 - Modelo de pesquisa por modo de jogo]].

## 1. Objetivo físico e sequência da ação

A raquete transfere movimento do corpo à bola. Para devolver a bola por cima da rede e direcioná-la ao lado adversário, importam o tempo e a posição do encontro, a velocidade e orientação da cabeça da raquete, o estado da bola que chega, o local de impacto na face e o impulso normal/tangencial do encordoamento.

A sequência física a investigar é:

1. deslocar e orientar o corpo para chegar à trajetória;
2. gerar a velocidade da raquete por tronco, ombro, braço, antebraço, punho e pegada;
3. estabelecer o contato bola–cordas, central ou fora do centro;
4. transferir velocidade linear e angular para a bola, com recuo, rotação e vibração da raquete;
5. permitir que a reação chegue à mão e ao braço e influencie a recuperação seguinte.

A pesquisa ainda não fixa quanto o jogador controla diretamente a face, a potência, a direção ou o spin. Também não escolhe entre uma animação de referência, um alvo de pose ou controle por articulações; essas alternativas precisam ser comparadas ao erro de contato e à resposta do conjunto.

## 2. Corpos, estados e contatos

| Parte | Estado relevante | Interação a investigar | Questões em aberto |
|---|---|---|---|
| Bola | Translação, rotação e deformação do dossiê específico | Compressão e atrito tangencial contra as cordas | Como a velocidade de entrada, spin e ângulo condicionam a saída? |
| Encordoamento | Tensão, orientação, rigidez e deformação local | A corda se desloca e retorna durante o contato | Um modelo equivalente de cama elástica serve em toda a face? |
| Aro/raquete | Massa, tensor de inércia, rigidez e modos de vibração | Recoil e vibração dependem do ponto e da direção do impacto | Quais modos são relevantes para o resultado da bola e quais apenas para sensação/retorno? |
| Mão e braço | Pegada, punho, antebraço, cotovelo e ombro | Torque, força e vibração retornam pela pegada e pelas juntas | Como muda a resposta com aperto, gesto e tipo de golpe? |
| Rede/campo | Geometria e resposta ambiental | Interceptam ou redirecionam a trajetória após o golpe | A interação ambiental precisa de seus próprios requisitos e parâmetros |

## 3. Mapa de evidências

| Evidência | Tipo, configuração e observação | Alcance e limite |
|---|---|---|
| Impacto oblíquo raquete–bola | **Experimento e comparação de modelo.** Ghaednia, Cermik e Marghitu registraram a bola antes, durante e depois do impacto a 10.000 quadros/s, variando ângulo e velocidade. Analisaram restituição e coeficiente efetivo de atrito; em baixa velocidade, a restituição normal foi aproximadamente constante entre ângulos, enquanto o atrito efetivo mudou com o ângulo. | Sustenta separar resposta normal e tangencial e não fixar um único atrito efetivo. As condições experimentais são as do aparato e do conjunto estudado; não cobrem qualquer encordoamento, impacto excêntrico ou gesto humano. |
| Impacto excêntrico e rigidez da pegada | **Simulação dinâmica 3D de braço–raquete.** King, Kentel e Mitchell representaram o encordoamento por nove massas e molas e a conexão mão–raquete por três pares torcionais de mola/amortecedor. Variaram a posição do impacto e a rigidez da pegada; torque do punho e movimento da raquete mudaram entre as condições. | Expõe dependências que um impulso central esconde, mas é resultado de simulação e não uma medição populacional de torques ou de parâmetros anatômicos. Serve para formular variáveis a medir, não para escolher ganhos. |
| Impacto por localização em golpes reais | **Medição cinemática e EMG.** Um estudo de forehand usou captura de movimento de bola, raquete e corpo a 2.000 Hz e registrou atividade de músculos flexores/extensores do antebraço. Investigou localização do impacto, comportamento da raquete e precisão do golpe. | Complementa ensaios de bancada com resposta do jogador, mas o protocolo e a população do estudo não autorizam generalizar para outros níveis, golpes ou raquetes. Não fornece todos os parâmetros necessários ao solver. |
| Vibração no cabo e no punho | **Análise modal experimental e modelo aproximado.** Um estudo com jogador de torneio masculino mediu aceleração do cabo e da articulação do punho durante forehands planos, usando identificação modal para descrever a raquete. | Indica que a resposta temporal e vibratória chega ao cabo/punho. Uma única pessoa e um tipo de golpe não representam a variabilidade de pegada e equipamento. |
| Atrito e modos de contato | **Experimentos/modelos de raquete e bola.** Estudos de impactos oblíquos descrevem transições de deslizamento, sobre-rotação e aproximação ao rolamento entre bola e encordoamento. | Esses rótulos descrevem regimes possíveis. Não equivalem a uma lei de Coulomb fixa nem definem em quais condições o jogo muda de regime. |
| Dinâmica do golpe | **Modelo de movimento.** Há modelos do braço e raquete acionados por torques, e modelos empíricos/biomecânicos que relacionam velocidade da raquete, sequência articular e precisão. | Movimento pré-impacto e contato precisam ser tratados como partes relacionadas, mas diferentes. A trajetória de uma raquete prescrita não é evidência de que o braço receberia a mesma reação. |

Fontes: [Ghaednia et al., 2015](https://journals.sagepub.com/doi/10.1177/1754337114567490), [King et al., 2012](https://www.sciencedirect.com/science/article/pii/S002192901200067X), [estudo de localização do impacto, atividade muscular e precisão](https://www.mdpi.com/2504-3900/49/1/89), [vibração de cabo e punho](https://www.jstage.jst.go.jp/article/kikaic1979/59/560/59_560_1001/_article/-char/ja) e [modos de fricção no impacto](https://journals.sagepub.com/doi/10.1243/17543371JSET66).

## 4. O que o protótipo representa hoje

InteractorTool::Racket em src/physics/interactor.rs usa massa efetiva-base de 0,32 kg, fator de restituição anatômica 1,08, atrito 0,82 e restituição tangencial 0,62. O mesmo preset é usado no estudo de tênis de mesa; ele não identifica massa total de uma raquete de campo, tipo/tensão de corda, ponto da face ou aperto do jogador.

ArticulatedStriker descreve um ponto, uma normal, a velocidade do golpeador, massa efetiva, rigidez articular e propriedades do contato. resolve_oblique_impact considera a massa efetiva do interator no impulso, mas atualiza apenas velocidade e rotação da bola. Não há corpo dinâmico para a raquete, resposta do punho/braço, modelo da cama de cordas ou vibração do aro.

Assim, o protótipo pode comparar uma saída de bola com presets escalares, mas não responde ainda a perguntas sobre recuo da raquete, torque no punho ou efeito de diferentes posições na face.

## 5. Famílias de modelo a comparar depois

| Família | O que torna observável | Limite principal | Evidência/dados a obter |
|---|---|---|---|
| Impulso com propriedades efetivas fixas | Velocidade e spin de saída com custo baixo | Esconde ponto na face, tensão, flexibilidade, velocidade da raquete e variação da fricção | Saídas sob uma matriz controlada de ângulos e velocidades |
| Raquete rígida de massa/inércia explícitas | Recuo e rotação por posição de contato; resposta bilateral em corpo rígido | Não representa vibração e deformação da cama de cordas | Massa, centro de massa, tensor, eixo da pegada e medições por posição |
| Massa reduzida localizada por impacto | Aproxima efeito dinâmico do suporte/pegada sem simular todos os segmentos | Representação concentrada; depende do modelo e do ponto de impacto | Identificação modal/inercial e comparação com ensaio de raquete manejada |
| Cama de cordas equivalente complacente | Deformação e retorno do encordoamento com poucos estados | Curva de força, dissipação e direção do impacto podem depender da posição e tensão | Rigidez/dissipação medidas para uma configuração identificada |
| Raquete flexível / modelo modal ou de elementos finitos | Vibração do aro, deformação das cordas e resposta espacial | Custo e necessidade de parâmetros e malhas calibrados | Modos, rigidez, tensão, amortecimento e validação experimental |
| Braço com juntas acionadas por torque | Reação, variação de pegada e relação entre intenção e movimento | Ganhos, limites e massa segmentar precisam ser identificados | Cinemática, força/torque, pegada e diversidade de jogadores |

Nenhuma família está escolhida. Um modelo de contato relativamente simples pode ser adequado para certas perguntas e insuficiente para outras. A pesquisa posterior deve explicitar que erro é tolerável para a experiência de devolver e direcionar a bola antes de aumentar fidelidade de cordas ou de vibração.

## 6. Perguntas de pesquisa e dados que faltam

- Como a resposta de saída depende em conjunto do ângulo, da velocidade relativa, do spin da bola e da posição longitudinal/lateral na face?
- Em quais faixas de incidência a restituição efetiva permanece estável, e onde o impulso tangencial ou a cama de cordas passam a dominar?
- Quanto da reação do punho depende da pegada, do ponto de impacto, da rigidez modal da raquete e do tipo de golpe?
- Que nível de vibração afeta o resultado da bola, e qual só é relevante para sensação, animação ou recuperação do jogador?
- A massa reduzida no ponto de contato aproxima uma raquete na mão em todos os golpes, ou falha quando mudam a orientação e o eixo de rotação?
- Como representar contatos de curta duração sem forçar a raquete a permanecer na trajetória prescrita durante a colisão?
- O contato da bola com a rede precisa ser modelado nesta etapa do produto, ou pode ser investigado em um dossiê ambiental separado?

Faltam dados que cruzem posição de impacto, tensão e tipo de cordas, velocidade, ângulo, spin, aperto e resposta do braço; medições comparáveis do torque no punho; massa e inércia de uma raquete identificada; e limites das amostras e do protocolo de cada estudo. A pesquisa não preenche essas lacunas com os presets genéricos do protótipo.

## 7. Matriz para futuras bancadas

| Caso de investigação | Variáveis de entrada | Saídas a registrar | Evidência comparável |
|---|---|---|---|
| Centro e incidência normal | Velocidade relativa e configuração do encordoamento | Velocidade de saída, compressão e duração do contato | Experimentos de restituição e modelo de cordas |
| Incidência oblíqua e bola girando | Ângulo, spin e velocidade tangencial | Desvio, spin de saída, restituição e escorregamento | Ghaednia et al. e estudos de atrito |
| Impacto fora do centro | Posição nos dois eixos da face | Rotação/recuo da raquete, resposta do punho e precisão | Estudos de localização do impacto e simulação 3D |
| Aperto e resposta do braço | Rigidez/torque de pegada e postura antes do impacto | Torque articular, amplitude de vibração, recuperação | Modelo de braço–raquete e medidas cinemáticas/EMG |
| Rede como contato ambiental | Velocidade, orientação e posição de chegada | Passagem, desvio e resposta do tecido | Pesquisa separada de rede, sem inferir dados por regulamento |

## 8. Registro provisório, sem decisão final

Os estudos de impacto sustentam que ângulo e movimento tangencial afetam a resposta. Os estudos de raquete/ braço indicam que posição na face, distribuição de massa, vibração e pegada podem alterar recoil e carga articular. Parte relevante dessa evidência vem de bancada ou simulação, e não existe uma única tabela de parâmetros que cubra os casos.

A síntese posterior deverá comparar o benefício de cada nível de detalhe com os dados disponíveis e os erros percebidos durante a devolução. Esta pesquisa não escolhe uma biblioteca, um modelo de cordas, um controlador articular nem um nível final de animação.

### Fora deste dossiê

Regras, pontuação, tática e medidas oficiais. A rede e o campo não são parte do contato da raquete; o eventual estudo desses contatos ambientais deve ter seus próprios critérios.

## Referências

- Ghaednia, H.; Cermik, O.; Marghitu, D. B. [Experimental and theoretical study of the oblique impact of a tennis ball with a racket](https://journals.sagepub.com/doi/10.1177/1754337114567490). *Proceedings of the Institution of Mechanical Engineers, Part P*, 2015.
- King, M. A.; Kentel, B. B.; Mitchell, S. R. [The effects of ball impact location and grip tightness on the arm, racquet and ball for one-handed tennis backhand groundstrokes](https://www.sciencedirect.com/science/article/pii/S002192901200067X). *Journal of Biomechanics*, 2012.
- [Influence of Ball Impact Location on Racquet Kinematics, Forearm Muscle Activation and Shot Accuracy during the Forehand Groundstrokes in Tennis](https://www.mdpi.com/2504-3900/49/1/89).
- [Impact forces and torques transmitted to the hand by tennis racquets](https://www.tandfonline.com/doi/full/10.1080/19346182.2010.538398). *Sports Technology*, 2010.
- [Impact vibration of a tennis racket handle and wrist joint](https://www.jstage.jst.go.jp/article/kikaic1979/59/560/59_560_1001/_article/-char/ja).
- Allen, T.; Haake, S.; Goodwill, S. [Effect of friction on tennis ball impacts](https://journals.sagepub.com/doi/10.1243/17543371JSET66). *Proceedings of the Institution of Mechanical Engineers, Part P*, 2010.
- Base física da bola: docs/Pesquisas/pesquisas-estruturadas/pesquisa-bolas/tenis de campo/3. Síntese em uma única bola de tênis.md.
