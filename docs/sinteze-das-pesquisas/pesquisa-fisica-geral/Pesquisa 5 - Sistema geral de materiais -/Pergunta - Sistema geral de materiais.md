Localize livros, artigos, documentação técnica e implementações de referência sobre **materiais físicos em motores de corpos rígidos**, com foco em contatos entre bolas e superfícies em jogos em tempo real.

O objetivo é criar um sistema genérico em que propriedades da bola e da superfície sejam combinadas durante colisão, deslizamento e rolamento.

Priorize modelos simples, estáveis e baratos computacionalmente.

## Propriedades físicas do material

Pesquise quais propriedades são realmente necessárias para representar superfícies como:

- concreto;
    
- madeira/parquet;
    
- aço;
    
- vidro;
    
- borracha;
    
- PU/PVC;
    
- piso esportivo;
    
- grama;
    
- grama sintética;
    
- terra;
    
- areia;
    
- superfície oleada.
    

Priorize:

- coeficiente de atrito estático;
    
- coeficiente de atrito cinético;
    
- coeficiente de restituição;
    
- resistência ao rolamento;
    
- atrito torsional/spin friction;
    
- rigidez/compliance;
    
- amortecimento;
    
- rugosidade efetiva quando útil.
    

Diferencie propriedades intrínsecas do material de propriedades do **par de contato**.

## Atrito

Pesquise modelos de Coulomb para:

`|F_t| ≤ μ_s N`

e deslizamento com `μ_k`.

Explique:

- static friction;
    
- dynamic friction;
    
- friction cone;
    
- dependência da carga normal;
    
- dependência da velocidade quando relevante;
    
- direção da força de atrito.
    

Determine quais parâmetros devem ficar em `BallPhysics`, quais em `SurfaceMaterial` e quais só podem ser definidos pelo par bola–superfície.

## Restituição

Pesquise como motores combinam restituição entre dois materiais.

Compare regras como:

- mínimo;
    
- máximo;
    
- média;
    
- média geométrica;
    
- multiplicação;
    
- valor definido explicitamente pelo par de materiais.
    

Explique vantagens, limitações e risco de gerar restituição não física.

Considere que a bola poderá fornecer `COR(v)` e a superfície apenas modificar essa resposta.

## Combinação de atrito

Compare regras para combinar:

`μ_ball` e `μ_surface`

incluindo:

- média;
    
- média geométrica;
    
- mínimo;
    
- máximo;
    
- multiplicação.
    

Investigue quais regras são usadas em engines conhecidas e quais produzem comportamento mais previsível para jogos.

Permita também **pair overrides**, por exemplo:

`Basketball × Wood`  
`Football × Grass`  
`BowlingBall × OiledLane`

quando dados experimentais específicos existirem.

## Rigidez e amortecimento

Pesquise como combinar dois corpos deformáveis ou um corpo deformável contra uma superfície rígida.

Inclua:

- stiffness equivalente;
    
- compliance equivalente;
    
- damping equivalente;
    
- contato esfera–superfície.
    

Explique quando a superfície pode ser considerada praticamente rígida e toda deformação atribuída à bola.

Integre com os modelos de contato deformável já pesquisados, sem repetir Hertz/Hunt–Crossley em profundidade.

## Resistência ao rolamento

Determine como representar propriedades da superfície que afetam:

- rolling resistance;
    
- desaceleração;
    
- perda de velocidade angular;
    
- transição para repouso.
    

Compare piso rígido, grama, areia e superfície oleada.

Não use o mesmo coeficiente de rolling resistance para todas as superfícies.

## Superfícies macias

Pesquise aproximações simples para:

- grama;
    
- terra;
    
- areia;
    
- superfícies deformáveis.
    

Determine como representar efeitos perceptíveis usando apenas parâmetros globais, por exemplo:

- maior rollingResistance;
    
- maior damping;
    
- menor restitution;
    
- maior drag tangencial;
    
- limite de afundamento simplificado.
    

Não use FEM ou simulação granular detalhada.

## Superfícies molhadas ou oleadas

Pesquise como um modificador de estado pode alterar um material base.

Exemplo:

`Wood`  
→ `WoodWet`

ou

`BowlingLane`  
→ `BowlingLaneOiled`

Investigue modificadores para:

- atrito estático;
    
- atrito cinético;
    
- rolling resistance;
    
- restituição, quando relevante.
    

Permita que água, óleo ou outros estados alterem propriedades sem exigir um novo solver.

## Arquitetura recomendada

No final, proponha uma estrutura como:

`PhysicsMaterial`

contendo:

- staticFriction;
    
- dynamicFriction;
    
- restitutionModifier;
    
- rollingResistance;
    
- torsionalFriction;
    
- stiffness;
    
- compliance;
    
- damping;
    

e opcionalmente:

- roughness;
    
- softness;
    
- surfaceDrag.
    

Proponha também um:

`MaterialPair`

capaz de armazenar propriedades específicas para combinações conhecidas.

Exemplo:

`MaterialPair(ballMaterial, surfaceMaterial)`

com funções:

- `combineStaticFriction()`;
    
- `combineDynamicFriction()`;
    
- `combineRestitution()`;
    
- `combineStiffness()`;
    
- `combineDamping()`;
    
- `combineRollingResistance()`;
    
- `getContactMaterial()`.
    

## Resultado final

Produza uma tabela recomendada para os principais materiais do jogo contendo valores ou faixas para:

- atrito estático;
    
- atrito cinético;
    
- restituição/modificador;
    
- rolling resistance;
    
- torsional friction;
    
- rigidez/compliance;
    
- damping.
    

Separe claramente:

- **DADO MEDIDO**;
    
- **VALOR DO MATERIAL**;
    
- **PROPRIEDADE DO PAR DE CONTATO**;
    
- **APROXIMAÇÃO PARA JOGO**.
    

O objetivo final é criar um sistema em que qualquer `BallPhysics` possa interagir com qualquer superfície usando o mesmo solver, alterando apenas os parâmetros físicos do contato.