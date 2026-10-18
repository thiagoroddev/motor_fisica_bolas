  

## 1. Levantamento de características estáticas

Localize regulamentos, fichas técnicas e estudos de bolas de futebol de campo reais identificadas por fabricante, modelo, ano e tamanho, priorizando bolas oficiais ou competitivas bem documentadas.

Para cada bola, registre:

- fabricante/modelo/ano;
    
- tamanho;
    
- massa e tolerância;
    
- circunferência/diâmetro;
    
- pressão recomendada;
    
- materiais da cobertura;
    
- número e formato dos painéis;
    
- costuras ou união térmica;
    
- textura superficial;
    
- camadas internas;
    
- bladder/câmara;
    
- espessuras e densidades quando publicadas;
    
- distribuição de massa;
    
- momento de inércia medido ou calculável.
    

Separe requisitos IFAB/FIFA, especificações de fabricante, medições experimentais e valores derivados.

Não misture modelos ou gerações.

O objetivo é criar uma base de características físicas reais de várias bolas para posteriormente sintetizar uma única bola representativa para videogame.

## 2. Levantamento de movimento e comportamento físico

Usando as bolas identificadas anteriormente, localize estudos experimentais sobre comportamento durante movimento, impacto, rotação e voo.

Priorize dados úteis para simulação em tempo real.

Extraia, quando disponíveis:

- pressão interna usada;
    
- curva força–deformação;
    
- rigidez efetiva;
    
- deformação durante impacto;
    
- influência da pressão na rigidez;
    
- coeficiente de restituição (COR);
    
- COR em diferentes velocidades e pressões;
    
- velocidade incidente e de rebote;
    
- força máxima;
    
- duração do contato;
    
- perda de energia/amortecimento;
    
- rebotes sucessivos;
    
- atrito bola–grama;
    
- atrito contra grama sintética, concreto, madeira e superfícies rígidas;
    
- impacto oblíquo;
    
- geração e alteração de spin;
    
- relação entre velocidade tangencial e rotação;
    
- resistência ao rolamento e desaceleração;
    
- coeficiente de arrasto CD em função da velocidade/Reynolds;
    
- drag crisis;
    
- efeito Magnus e coeficiente CL;
    
- influência do spin na trajetória;
    
- torque aerodinâmico e perda de spin;
    
- influência de painéis, costuras e textura sobre CD, CL e estabilidade;
    
- forças laterais e trajetórias instáveis com pouco spin, quando relevantes.
    

Registre velocidade, spin, pressão, superfície e condições necessárias para interpretar os resultados.

Não trate COR, rigidez, CD ou CL como constantes universais quando variarem com velocidade, pressão ou spin.

Priorize fenômenos perceptíveis em chutes, lançamentos, impactos, quique, rolamento e voo.

## 3. Síntese em uma única bola de futebol

Usando todos os dados levantados anteriormente, sintetize uma única **bola de futebol de campo representativa para videogame**.

Não reproduza um fabricante específico. Combine criticamente dados de bolas reais para obter valores centrais ou típicos.

Não faça média direta de experimentos incompatíveis. Quando uma propriedade variar significativamente com velocidade, pressão ou spin, produza uma pequena curva, faixa ou função.

Determine valores finais para:

- massa;
    
- raio;
    
- momento de inércia;
    
- pressão interna;
    
- rigidez efetiva;
    
- deformação típica;
    
- amortecimento;
    
- COR;
    
- COR em baixa, média e alta velocidade;
    
- duração de contato;
    
- atrito estático;
    
- atrito cinético;
    
- resistência ao rolamento;
    
- CD;
    
- CL/Magnus;
    
- perda de spin;
    
- intensidade simplificada de instabilidade aerodinâmica com baixo spin.
    

Apresente:

|Parâmetro|Valor recomendado|Unidade|Faixa observada|
|---|---|---|---|
|Massa||kg||
|Raio||m||
|Inércia||kg·m²||
|Pressão||kPa/bar||
|Rigidez||N/m||
|COR||||
|Amortecimento||||
|Atrito estático||||
|Atrito cinético||||
|Resistência ao rolamento||||
|CD||||
|CL/Magnus||||
|Spin decay||||
|Instabilidade low-spin||||

Classifique cada resultado como **BASEADO EM DADOS**, **DERIVADO** ou **APROXIMAÇÃO PARA JOGO**.

O resultado deve ser uma única `FootballPhysics` representativa e adequada para simulação em tempo real.

## 4. Funções e variáveis para o motor de física

A partir da `FootballPhysics` sintetizada, proponha as variáveis e funções mínimas para implementar a bola em um jogo indie de física estilo Besiege.

A bola poderá ser:

- chutada;
    
- lançada;
    
- arremessada;
    
- atingida por objetos ou personagens;
    
- bater em chão, paredes e estruturas;
    
- quicar;
    
- rolar;
    
- receber diferentes tipos de spin;
    
- voar em ambientes fechados e campo aberto.
    

Defina variáveis para:

- posição;
    
- velocidade linear;
    
- aceleração;
    
- orientação;
    
- velocidade angular;
    
- massa;
    
- raio;
    
- momento de inércia;
    
- pressão interna;
    
- rigidez;
    
- amortecimento;
    
- COR;
    
- atrito estático/cinético;
    
- resistência ao rolamento;
    
- CD;
    
- CL/Magnus;
    
- fator de instabilidade low-spin;
    
- vento.
    

Proponha funções para:

1. gravidade e movimento linear;
    
2. movimento rotacional;
    
3. arrasto aerodinâmico;
    
4. drag variável com velocidade;
    
5. efeito Magnus;
    
6. perda gradual de spin;
    
7. pequena instabilidade aerodinâmica em baixo spin;
    
8. colisão normal;
    
9. COR dependente da velocidade;
    
10. influência simplificada da pressão;
    
11. deformação/amortecimento;
    
12. colisão oblíqua;
    
13. atrito e transferência de spin;
    
14. rolamento e desaceleração;
    
15. interação com diferentes materiais;
    
16. vento em ambientes externos.
    

Indique quais cálculos devem ocorrer continuamente e quais apenas durante colisões.

Use fórmulas simples, pequenas curvas, lookup tables ou pseudocódigo. Não use CFD, elementos finitos ou simulação detalhada dos painéis e camadas.

O objetivo é produzir uma bola convincente em chutes fracos e fortes, curvas, lançamentos, quique, rolamento, colisões e voo, mantendo baixo custo computacional.