Localize livros, artigos, documentação técnica e implementações de referência sobre **decaimento da velocidade angular de corpos esféricos**, com foco em bolas usadas em jogos de física em tempo real.

O motor deverá simular bolas com diferentes massas, raios, momentos de inércia e velocidades angulares perdendo spin durante voo, deslizamento, rolamento e contato prolongado com superfícies.

Priorize modelos simples, estáveis, fisicamente coerentes e baratos computacionalmente.

## Velocidade angular e momento angular

Revise a relação entre:

- velocidade angular `ω`;
    
- momento angular `L`;
    
- momento/tensor de inércia `I`;
    
- torque resultante `τ`.
    

Use:

`L = Iω`

e

`τ = dL/dt`

Explique como um torque resistente reduz gradualmente `ω`.

Diferencie esfera com inércia escalar de corpos com tensor de inércia não uniforme.

## Fontes de perda de spin

Separe claramente as principais causas:

1. torque aerodinâmico durante o voo;
    
2. atrito tangencial durante deslizamento;
    
3. torsional/spin friction durante contato;
    
4. resistência ao rolamento;
    
5. dissipação interna da bola, quando relevante.
    

Evite representar todas essas perdas usando um único `spinDecay` arbitrário sem explicar sua origem.

## Spin decay no ar

Pesquise modelos de torque aerodinâmico sobre esferas rotativas.

Inclua:

- rotational drag;
    
- aerodynamic torque;
    
- coeficiente de momento `Cm`;
    
- dependência de velocidade linear;
    
- dependência de `ω`;
    
- dependência de Reynolds;
    
- dependência do spin parameter.
    

Compare modelos simples:

`τ = -Cω`

`τ = -Cω|ω|`

decaimento exponencial:

`ω(t) = ω0 e^(-kt)`

e modelos dependentes da velocidade do ar.

Explique vantagens e limitações de cada aproximação.

Determine quando um modelo exponencial simples é suficiente e quando dados experimentais justificam uma curva mais detalhada.

## Spin decay por contato

Pesquise perda de rotação quando a bola permanece em contato com uma superfície.

Inclua:

- torsional friction;
    
- spin friction;
    
- frictional torque;
    
- rotação em torno da normal de contato;
    
- sidespin durante rolamento.
    

Explique como calcular torque resistente a partir de:

- força normal;
    
- coeficiente de atrito;
    
- raio efetivo da região de contato;
    
- velocidade angular relativa.
    

Diferencie esse fenômeno do atrito responsável pela transição deslizamento → rolamento.

## Rolamento

Integre conceitualmente com o sistema de rolamento já pesquisado.

Explique como uma bola em rolamento pode perder:

- velocidade linear;
    
- componente angular associada ao rolamento;
    
- spin adicional em torno de outros eixos.
    

Não aplique damping angular uniforme se isso destruir a condição de rolamento:

`v ≈ ωR`

Mostre como rolling resistance deve reduzir movimento linear e rotacional de forma coerente.

## Impactos

Pesquise como colisões podem alterar instantaneamente a rotação.

Diferencie:

- **spin decay contínuo**, causado por torque ao longo do tempo;
    
- **mudança impulsiva de spin**, causada por impulso tangencial em uma colisão.
    

Não use spin decay para representar geração ou reversão instantânea de spin durante impacto.

## Dependência do tipo de bola

Investigue por que a taxa de perda de rotação pode variar bastante entre:

- ping-pong;
    
- tênis;
    
- futebol;
    
- vôlei;
    
- baseball/softball;
    
- golfe;
    
- basquete;
    
- boliche.
    

Considere:

- massa;
    
- raio;
    
- momento de inércia;
    
- rugosidade;
    
- feltro;
    
- costuras;
    
- covinhas;
    
- painéis;
    
- velocidade linear;
    
- velocidade angular.
    

O motor deve usar o mesmo modelo geral, mudando apenas parâmetros fornecidos por cada `BallPhysics`.

## Curvas experimentais

Pesquise estudos que forneçam:

- rpm inicial;
    
- rpm após determinado tempo;
    
- `ω(t)`;
    
- torque aerodinâmico;
    
- distância percorrida;
    
- velocidade linear;
    
- condições do ar ou superfície.
    

Explique como estimar um parâmetro de decay a partir desses dados.

Por exemplo, para modelo exponencial:

`ω(t) = ω0 e^(-kt)`

determine como obter `k` a partir de duas medições de `ω`.

## Eixos diferentes de rotação

O sistema deve funcionar em 3D.

Pesquise como tratar:

- topspin;
    
- backspin;
    
- sidespin;
    
- rotação combinada;
    
- spin em torno da normal do contato.
    

Determine quando o torque pode simplesmente atuar contrário ao vetor `ω` e quando componentes diferentes precisam de damping diferente.

## Threshold e repouso

Pesquise:

- angular sleep threshold;
    
- mínimo `ω` para considerar rotação encerrada;
    
- jitter angular;
    
- pequenas rotações residuais;
    
- sleeping de corpos rígidos.
    

Explique como evitar que uma bola continue girando indefinidamente devido a erros numéricos.

## Conservação e dissipação

Mostre como calcular energia cinética rotacional:

`E_rot = 1/2 ωᵀ I ω`

e como verificar se o modelo de spin decay está removendo energia, e não adicionando.

Diferencie dissipação física de damping numérico artificial.

## Arquitetura mínima

No final, proponha parâmetros como:

`SpinDecayProperties`

- aerodynamicSpinDecay;
    
- aerodynamicTorqueCoefficient;
    
- torsionalFriction;
    
- rollingSpinResistance;
    
- angularSleepThreshold;
    
- optionalSpinDecayCurve.
    

E funções como:

- `computeAngularMomentum()`;
    
- `computeAerodynamicSpinTorque()`;
    
- `computeTorsionalFrictionTorque()`;
    
- `computeRollingSpinLoss()`;
    
- `applyAngularTorque()`;
    
- `updateAngularVelocity()`;
    
- `getSpinDecayRate()`;
    
- `checkAngularSleep()`.
    

O sistema deverá permitir que cada `BallPhysics` forneça seus próprios coeficientes, enquanto as mesmas funções são compartilhadas por todas as bolas.

## Resultado esperado

Compare pelo menos três níveis de implementação:

**Nível 1**

- damping exponencial simples de `ω`.
    

**Nível 2**

- torque aerodinâmico no ar;
    
- torsional friction no contato;
    
- rolling resistance separada.
    

**Nível 3**

- curvas experimentais dependentes de velocidade, Reynolds, spin e superfície.
    

Recomende qual nível deve ser usado no motor base e quais refinamentos podem ser opcionais.

Separe claramente:

- **LEI FÍSICA**;
    
- **TORQUE AERODINÂMICO**;
    
- **TORQUE DE CONTATO**;
    
- **PARÂMETRO DA BOLA**;
    
- **PARÂMETRO DA SUPERFÍCIE**;
    
- **APROXIMAÇÃO PARA JOGO**.
    

Não repita em profundidade drag, Magnus, colisão ou rolamento; use esses sistemas apenas como fontes de torque quando necessário.

O objetivo final é criar um sistema genérico de **perda de rotação** que funcione durante voo e contato, sem simplesmente aplicar um damping angular artificial igual para todas as bolas.