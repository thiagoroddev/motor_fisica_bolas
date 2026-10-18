Localize livros, artigos, documentação técnica e implementações de referência sobre **colisão normal entre corpos rígidos**, com foco em esferas usadas em jogos de física em tempo real.

O motor deverá simular bolas com diferentes massas, raios, velocidades e coeficientes de restituição colidindo contra chão, paredes, objetos e outras bolas.

Priorize modelos fisicamente coerentes, estáveis e baratos computacionalmente.

## Detecção geométrica do contato

Pesquise a geometria mínima necessária para:

- esfera–plano;
    
- esfera–esfera;
    
- esfera–caixa/superfície rígida.
    

Determine como calcular:

- ponto de contato;
    
- normal de contato;
    
- profundidade de penetração;
    
- distância entre centros;
    
- velocidade relativa no ponto de contato.
    

Explique como distinguir corpos aproximando-se de corpos já se separando.

## Impulso normal

Derive o cálculo do impulso normal usado em motores de corpos rígidos.

Inclua:

- massa dos dois corpos;
    
- inverse mass;
    
- velocidade relativa;
    
- normal de contato;
    
- coeficiente de restituição;
    
- impulso aplicado a cada corpo;
    
- conservação do momento linear.
    

Mostre o caso:

- bola contra objeto estático;
    
- bola contra corpo móvel;
    
- bola contra outra bola.
    

Explique também como o cálculo muda quando o ponto de contato não está alinhado ao centro de massa e a inércia rotacional passa a contribuir para a massa efetiva do contato.

## Effective mass

Pesquise o conceito de **effective mass / contact mass**.

Mostre como massa, posição do contato e tensor de inércia determinam quanto um corpo responde a um impulso aplicado naquele ponto.

Forneça uma formulação utilizável em um solver 3D genérico.

## Coeficiente de restituição — COR

Pesquise:

- definição física do COR;
    
- relação entre velocidade normal antes e depois da colisão;
    
- intervalo físico típico;
    
- dissipação de energia;
    
- limitações de usar COR constante.
    

Investigue especialmente:

`COR = f(velocidade de impacto)`

porque os dados das bolas do jogo poderão fornecer COR diferente em baixa, média e alta velocidade.

Proponha maneiras simples de representar isso:

- constante;
    
- interpolação linear;
    
- tabela por velocidades;
    
- curva ajustada.
    

Explique como escolher o COR usando a **velocidade normal relativa**, e não simplesmente a velocidade total da bola.

## Threshold de restituição

Pesquise o uso de **restitution velocity threshold** para evitar pequenos quiques infinitos quando a bola está quase parada.

Explique:

- por que aplicar COR em velocidades muito baixas causa jitter;
    
- quando desativar restituição;
    
- como fazer transição suave entre rebote e repouso.
    

## Penetração e correção de posição

Pesquise:

- positional correction;
    
- Baumgarte stabilization;
    
- split impulse;
    
- penetration slop;
    
- bias velocity.
    

Compare formas de corrigir pequenas interpenetrações sem adicionar energia artificial ao sistema.

Priorize soluções adequadas para jogos.

## Colisões sucessivas

Investigue problemas de:

- vários rebotes consecutivos;
    
- perda progressiva de energia;
    
- repouso sobre o chão;
    
- jitter;
    
- objetos que nunca entram em estado de descanso.
    

Explique como COR, threshold, correção de penetração e timestep interagem.

## Colisão esfera–esfera

Dê atenção específica a duas bolas colidindo.

Inclua:

- normal entre centros;
    
- velocidade relativa;
    
- impulso;
    
- distribuição do impulso pelas duas massas;
    
- conservação de momento;
    
- comportamento quando as massas são diferentes.
    

Isso deverá permitir colisões entre diferentes tipos de bolas no jogo.

## Relação com deformação

Explique a diferença entre:

**modelo impulsivo**

- colisão aproximadamente instantânea;
    
- restituição controlada por COR;
    

e

**modelo de contato deformável**

- força aplicada durante determinado tempo;
    
- rigidez e amortecimento;
    
- deformação mensurável.
    

Não desenvolva ainda Hertz ou Hunt–Crossley em profundidade; apenas explique quando um modelo impulsivo deixa de representar adequadamente o impacto.

## Implementação mínima

No final, proponha uma estrutura genérica como:

`Contact`

contendo:

- bodyA;
    
- bodyB;
    
- contactPoint;
    
- contactNormal;
    
- penetrationDepth;
    
- relativeNormalVelocity;
    
- effectiveMass;
    
- restitution;
    
- normalImpulse.
    

E funções como:

- `detectSpherePlaneContact()`;
    
- `detectSphereSphereContact()`;
    
- `computeRelativeVelocity()`;
    
- `computeEffectiveMass()`;
    
- `getRestitution(impactSpeed)`;
    
- `solveNormalImpulse()`;
    
- `applyNormalImpulse()`;
    
- `correctPenetration()`.
    

Forneça equações e pseudocódigo suficientes para implementação.

Separe claramente:

- **LEI FÍSICA** — conservação de momento e definição de restituição;
    
- **MODELO DE CONTATO** — forma escolhida para representar o impacto;
    
- **MÉTODO NUMÉRICO** — solver/correção usada;
    
- **APROXIMAÇÃO PARA JOGO** — simplificações adotadas para estabilidade e desempenho.
    

Não entre ainda em atrito, impulso tangencial, rolamento, drag ou Magnus.

O objetivo final é criar um sistema reutilizável de **colisão normal e rebote** que possa receber os parâmetros de qualquer `BallPhysics`, incluindo COR dependente da velocidade.