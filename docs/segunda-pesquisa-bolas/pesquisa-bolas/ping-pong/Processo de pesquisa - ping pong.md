  

## 1. Levantamento de características estáticas

Localize regulamentos, fichas técnicas e estudos de bolas de tênis de mesa reais identificadas por fabricante, modelo, lote e material, priorizando bolas competitivas ITTF 40+.

Para cada bola, registre:

- fabricante/modelo/lote;
    
- ABS, outro plástico ou celuloide;
    
- seamed ou seamless;
    
- massa e tolerância;
    
- diâmetro;
    
- espessura da parede medida;
    
- densidade/material;
    
- geometria da emenda;
    
- uniformidade/ovalidade, quando publicada;
    
- distribuição de massa;
    
- momento de inércia medido ou calculável.
    

Separe requisitos ITTF, especificações de fabricante, medições e valores derivados.

Não misture ABS, celuloide, 40 e 40+, seamed e seamless.

O objetivo é criar uma base física de várias bolas reais para posteriormente sintetizar uma única bola representativa para o jogo.

## 2. Levantamento de movimento e comportamento físico

Usando as bolas identificadas anteriormente, localize estudos experimentais sobre deformação, impacto, quique, atrito, rotação e voo de cada modelo

Extraia, quando disponíveis:

- curva força–deformação;
    
- rigidez efetiva;
    
- flambagem ou colapso da casca;
    
- deformação máxima;
    
- recuperação da forma;
    
- COR em função da velocidade;
    
- velocidade incidente e de rebote;
    
- força máxima;
    
- duração do contato;
    
- perda de energia/amortecimento;
    
- impacto bola–mesa;
    
- impacto bola–raquete;
    
- atrito bola–mesa;
    
- atrito bola–borracha;
    
- impacto oblíquo;
    
- slip/stick;
    
- geração, reversão e alteração de spin;
    
- relação entre velocidade tangencial e rotação;
    
- CD em função de velocidade/Reynolds;
    
- CL/Magnus em função do spin;
    
- forças laterais;
    
- torque aerodinâmico;
    
- perda de spin durante o voo;
    
- influência da seam quando perceptível.
    

Registre velocidade, spin, superfície e condições experimentais necessárias para interpretar os resultados.

Não trate COR, atrito, CD ou CL como constantes universais quando variarem com velocidade ou spin.

Priorize fenômenos perceptíveis em lançamentos, impactos, quique e voo.

## 3. Síntese em uma única bola de ping-pong

Usando todos os dados anteriores, sintetize uma única **bola de ping-pong representativa com a média dos valores , de forma que fique coerente, consistente e convicentemente realista para ser usado de base em um jogo indie de simulação de física de esporte com bolas**.

Não reproduza um fabricante específico. Combine criticamente os dados reais para obter valores centrais ou típicos.

Não faça média direta entre experimentos incompatíveis. Quando uma propriedade variar com velocidade ou spin, use uma pequena curva, faixa ou função.

Determine valores finais para:

- massa;
    
- raio;
    
- espessura representativa da parede;
    
- momento de inércia;
    
- rigidez efetiva;
    
- deformação típica;
    
- amortecimento;
    
- COR;
    
- COR em baixa, média e alta velocidade;
    
- duração do contato;
    
- atrito estático;
    
- atrito cinético;
    
- atrito bola–mesa;
    
- atrito bola–borracha;
    
- CD;
    
- CL/Magnus;
    
- spin decay;
    
- efeito simplificado da seam, se necessário.
    

Apresente:

|Parâmetro|Valor recomendado|Unidade|Faixa observada|
|---|---|---|---|
|Massa||kg||
|Raio||m||
|Espessura||mm||
|Inércia||kg·m²||
|Rigidez||N/m||
|COR||||
|Amortecimento||||
|Atrito mesa||||
|Atrito borracha||||
|CD||||
|CL/Magnus||||
|Spin decay||||

Classifique como **BASEADO EM DADOS**, **DERIVADO** ou **APROXIMAÇÃO PARA JOGO**.

O resultado deve ser uma única `PingPongBallPhysics` adequada para simulação em tempo real.

## 4. Funções e variáveis para o motor de física

A partir da `PingPongBallPhysics` sintetizada, proponha as variáveis e funções mínimas para implementar a bola em um jogo indie de física estilo Besiege.

A bola poderá ser lançada, arremessada, chutada, atingida por objetos, bater em mesas, paredes, chão, personagens e outras estruturas, receber muito spin e voar em ambientes fechados ou externos.

Defina variáveis para:

- posição;
    
- velocidade linear;
    
- velocidade angular;
    
- massa;
    
- raio;
    
- momento de inércia;
    
- rigidez;
    
- amortecimento;
    
- COR;
    
- atrito estático/cinético;
    
- CD;
    
- CL/Magnus;
    
- spin decay;
    
- vento.
    

Proponha funções para:

1. gravidade e movimento linear;
    
2. movimento rotacional;
    
3. drag;
    
4. efeito Magnus;
    
5. perda gradual de spin;
    
6. colisão normal;
    
7. COR dependente da velocidade;
    
8. deformação/amortecimento da casca;
    
9. colisão oblíqua;
    
10. atrito e transferência/reversão de spin;
    
11. interação com diferentes superfícies;
    
12. contato com superfícies muito aderentes;
    
13. vento externo.
    

Indique quais cálculos ocorrem continuamente e quais somente durante colisões.

Use fórmulas simples, pequenas curvas, lookup tables ou pseudocódigo. Não use elementos finitos, CFD ou simulação estrutural completa da casca.

Priorize principalmente o comportamento característico da bola: **massa extremamente baixa, forte influência do ar, quique rápido, grande sensibilidade a spin e atrito**.