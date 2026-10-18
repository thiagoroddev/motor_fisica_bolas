  

## 1. Levantamento de características estáticas

Localize regulamentos, fichas técnicas e estudos de bolas de golfe reais identificadas por fabricante, modelo, ano e construção.

Para cada bola, registre:

- fabricante/modelo/ano;
    
- número de peças/camadas;
    
- massa e tolerância;
    
- diâmetro;
    
- materiais do núcleo, mantas e capa;
    
- raio/espessura das camadas, quando publicados;
    
- densidade ou massa por camada;
    
- dureza/compressão nominal quando documentada;
    
- número de covinhas;
    
- profundidade, diâmetro e geometria das covinhas, quando disponíveis;
    
- padrão de distribuição das covinhas;
    
- distribuição radial de massa;
    
- momento de inércia medido ou calculável.
    

Separe requisitos USGA/R&A, especificações do fabricante, medições e valores derivados.

Não trate uma geometria de covinhas como universal.

O objetivo é criar uma base física de várias bolas reais para posteriormente sintetizar uma única bola de golfe representativa para o jogo.

## 2. Levantamento de movimento e comportamento físico

Usando as bolas identificadas anteriormente, localize estudos experimentais sobre impacto, deformação, quique, rotação, rolamento e aerodinâmica de cada modelo encontrado

Extraia, quando disponíveis:

- curva força–deformação;
    
- rigidez efetiva;
    
- deformação durante impacto;
    
- COR e sua variação com velocidade;
    
- velocidade incidente e de rebote;
    
- força máxima;
    
- duração do contato;
    
- impulso;
    
- perda de energia/amortecimento;
    
- recuperação após impacto;
    
- impacto contra taco/clubface;
    
- velocidade da cabeça do taco e velocidade de saída;
    
- geração de spin;
    
- relação entre loft, velocidade, atrito e spin;
    
- impacto oblíquo;
    
- atrito contra metal, grama, solo e superfícies rígidas;
    
- resistência ao rolamento;
    
- desaceleração em green/grama e superfícies rígidas;
    
- CD em função de velocidade/Reynolds;
    
- drag crisis;
    
- CL/Magnus em função do spin;
    
- spin parameter;
    
- influência das covinhas no arrasto e sustentação;
    
- influência da orientação da bola;
    
- torque aerodinâmico;
    
- redução do spin durante o voo;
    
- trajetória, alcance, altura e desvio lateral.
    

Registre velocidade, spin, superfície e condições experimentais necessárias para interpretar os resultados.

Não trate COR, CD ou CL como constantes universais quando variarem com velocidade ou spin.

Priorize fenômenos perceptíveis em impactos, lançamentos, chutes, quique, rolamento e principalmente voo.

## 3. Síntese em uma única bola de golfe

Usando todos os dados anteriores, sintetize uma única **bola de golfe representativa com a média dos valores, que fique coerente e convincente e realista para ser usado em jogo que simula bolas.
Não reproduza um fabricante específico. Combine criticamente dados de várias bolas reais para obter valores centrais ou típicos.

Não faça média direta de resultados incompatíveis. Quando uma propriedade depender fortemente de velocidade ou spin, use uma pequena curva, faixa ou função.

Determine valores finais para:

- massa;
    
- raio;
    
- momento de inércia;
    
- rigidez efetiva;
    
- deformação típica;
    
- amortecimento;
    
- COR;
    
- COR em baixa, média e alta velocidade;
    
- duração do contato;
    
- atrito estático e cinético;
    
- resistência ao rolamento;
    
- CD;
    
- CL/Magnus;
    
- spin decay;
    
- efeito aerodinâmico representativo das covinhas.
    

Apresente:

|Parâmetro|Valor recomendado|Unidade|Faixa observada|
|---|---|---|---|
|Massa||kg||
|Raio||m||
|Inércia||kg·m²||
|Rigidez||N/m||
|COR||||
|Amortecimento||||
|Atrito||||
|Resistência ao rolamento||||
|CD||||
|CL/Magnus||||
|Spin decay||||
|Efeito das covinhas||||

Classifique como **BASEADO EM DADOS**, **DERIVADO** ou **APROXIMAÇÃO PARA JOGO**.

O resultado deve ser uma única `GolfBallPhysics`, representativa e adequada para simulação em tempo real.

## 4. Funções e variáveis para o motor de física

A partir da `GolfBallPhysics` sintetizada, proponha as variáveis e funções mínimas para implementar a bola em um jogo indie de física estilo Besiege mas de esporte/experimentos com bolas.

A bola poderá ser atingida, lançada, arremessada, chutada, bater contra chão, paredes, objetos e personagens, rolar e voar em ambientes fechados ou externos.

Defina variáveis para:

- posição;
    
- velocidade linear;
    
- velocidade angular;
    
- orientação;
    
- massa;
    
- raio;
    
- momento de inércia;
    
- rigidez;
    
- amortecimento;
    
- COR;
    
- atrito;
    
- resistência ao rolamento;
    
- CD;
    
- CL/Magnus;
    
- spin decay;
    
- fator aerodinâmico das covinhas;
    
- vento.
    

Proponha funções para:

1. gravidade e movimento linear;
    
2. movimento rotacional;
    
3. drag dependente da velocidade;
    
4. drag crisis simplificada;
    
5. efeito Magnus;
    
6. perda gradual de spin;
    
7. efeito simplificado das covinhas;
    
8. colisão normal;
    
9. COR dependente da velocidade;
    
10. deformação/amortecimento;
    
11. colisão oblíqua;
    
12. atrito e geração de spin;
    
13. rolamento e desaceleração;
    
14. interação com diferentes materiais;
    
15. vento em ambientes externos.
    

Indique quais cálculos ocorrem continuamente e quais somente durante colisões.

Use fórmulas simples, pequenas curvas, lookup tables ou pseudocódigo. Não use CFD, elementos finitos nem simulação individual das covinhas.

O objetivo é produzir uma bola convincente em impactos fortes e fracos, quique, rolamento, spin e principalmente voo, com baixo custo computacional.