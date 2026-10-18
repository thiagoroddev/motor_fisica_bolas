Localize livros, artigos, documentação técnica e implementações de referência sobre **combinação de propriedades físicas entre dois materiais em contato**, com foco em motores de corpos rígidos para jogos em tempo real.

O motor deverá permitir que qualquer `BallPhysics` interaja com qualquer `PhysicsMaterial`, produzindo propriedades efetivas de contato para colisão, atrito, deslizamento e rolamento.

Priorize modelos simples, previsíveis, fisicamente plausíveis e baratos computacionalmente.

## Conceito de material efetivo

Pesquise a diferença entre:

- propriedade individual do material;
    
- propriedade do par de materiais;
    
- propriedade efetiva usada pelo solver.
    

Considere:

`BallMaterial + SurfaceMaterial → ContactMaterial`

Explique quais propriedades podem ser combinadas automaticamente e quais normalmente dependem do par específico de contato.

## Combinação de atrito

Pesquise regras usadas para combinar os coeficientes de atrito dos dois corpos.

Compare:

- mínimo;
    
- máximo;
    
- média aritmética;
    
- média geométrica;
    
- multiplicação;
    
- valor definido explicitamente para o par.
    

Aplique a:

- atrito estático;
    
- atrito cinético;
    
- torsional/spin friction.
    

Mostre vantagens e limitações de cada regra.

Determine qual abordagem tende a produzir comportamento mais previsível para bolas interagindo com madeira, concreto, grama, metal, borracha, areia e outras superfícies.

## Combinação de restituição

Pesquise como combinar propriedades de restituição entre bola e superfície.

Considere que a bola pode possuir:

`COR_ball(v)`

enquanto a superfície pode fornecer apenas um modificador de restituição.

Compare possibilidades como:

`e_eff = min(eA,eB)`

`e_eff = max(eA,eB)`

`e_eff = sqrt(eA eB)`

`e_eff = eA × eB`

e pair override experimental.

Explique qual interpretação física cada uma representa e quando pode gerar resultados inadequados.

Considere também COR dependente da velocidade de impacto.

## Rigidez equivalente

Pesquise como combinar rigidez/compliance de dois corpos em contato.

Inclua relações do tipo:

`1/k_eff = 1/kA + 1/kB`

quando apropriadas.

Explique:

- corpos em série;
    
- corpo muito rígido contra corpo deformável;
    
- esfera macia contra piso rígido;
    
- duas bolas deformáveis.
    

Mostre quando pode ser assumido:

`k_eff ≈ k_ball`

por a superfície ser muito mais rígida.

## Amortecimento equivalente

Pesquise formas simples de combinar amortecimento dos dois corpos.

Diferencie:

- damping do material;
    
- dissipação do contato;
    
- COR;
    
- damping do modelo deformável.
    

Evite contar a mesma perda de energia duas vezes.

Explique como impedir que `COR + damping + material damping` provoquem dissipação duplicada.

## Rolling resistance

Pesquise como combinar resistência ao rolamento da bola e da superfície.

Compare:

- máximo;
    
- soma;
    
- média;
    
- multiplicação;
    
- pair-specific coefficient.
    

Explique por que rolling resistance normalmente representa o **par de contato**, e não apenas a bola ou a superfície isoladamente.

## Superfícies especiais

Inclua casos como:

- bola sobre grama;
    
- bola sobre areia;
    
- bola sobre piso esportivo;
    
- bola de boliche sobre pista oleada;
    
- bola molhada sobre madeira;
    
- borracha contra concreto.
    

Explique como modificadores de estado podem alterar o contato sem modificar permanentemente os materiais base.

Por exemplo:

`surfaceState.wetness`

`surfaceState.oilLevel`

`surfaceState.softness`

## Pair overrides

Pesquise sistemas de **material pair override** usados em engines.

A arquitetura deverá permitir:

1. combinação automática por regra geral;
    
2. substituição por valor experimental conhecido.
    

Exemplo:

`Basketball + Wood`

pode utilizar atrito medido diretamente, enquanto uma combinação sem dados específicos usa uma regra automática.

Defina prioridade como:

`PairOverride > CombineRule > Default`

## Dependência da velocidade

Investigue propriedades que podem depender de velocidade:

- COR;
    
- atrito;
    
- rolling resistance;
    
- damping.
    

O sistema deve aceitar:

- constante;
    
- curva;
    
- pequena lookup table.
    

Evite transformar uma propriedade experimental dependente da velocidade em uma constante universal.

## Arquitetura mínima

No final, proponha estruturas como:

`PhysicsMaterial`

com:

- staticFriction;
    
- dynamicFriction;
    
- restitution;
    
- stiffness;
    
- compliance;
    
- damping;
    
- rollingResistance;
    
- torsionalFriction.
    

`MaterialPairOverride`

com:

- materialA;
    
- materialB;
    
- staticFriction;
    
- dynamicFriction;
    
- restitutionCurve;
    
- stiffness;
    
- damping;
    
- rollingResistance;
    
- torsionalFriction.
    

E um resultado:

`ContactProperties`

contendo os valores efetivos usados pelo solver.

Proponha funções como:

- `combineFriction()`;
    
- `combineRestitution()`;
    
- `combineStiffness()`;
    
- `combineCompliance()`;
    
- `combineDamping()`;
    
- `combineRollingResistance()`;
    
- `getPairOverride()`;
    
- `buildContactProperties()`.
    

## Resultado esperado

Compare as principais combine rules em uma tabela:

|Propriedade|Min|Max|Média|Geométrica|Produto|Pair Override|
|---|---|---|---|---|---|---|
|Atrito|||||||
|Restituição|||||||
|Rigidez|||||||
|Damping|||||||
|Rolling resistance|||||||

Recomende uma regra padrão para cada propriedade e explique o motivo.

Separe claramente:

- **PROPRIEDADE DA BOLA**;
    
- **PROPRIEDADE DA SUPERFÍCIE**;
    
- **PROPRIEDADE DO PAR**;
    
- **REGRA DE COMBINAÇÃO**;
    
- **APROXIMAÇÃO PARA JOGO**.
    

O objetivo final é criar um sistema genérico em que qualquer bola possa interagir com qualquer material sem precisar cadastrar manualmente todas as combinações, mas permitindo substituir os valores quando existirem dados experimentais específicos do par.