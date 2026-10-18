  

## 1. Levantamento de características estáticas

Localize regulamentos, fichas técnicas e estudos de bolas de tênis reais identificadas por fabricante, modelo, tipo e estado.

Para cada bola, registre:

- fabricante/modelo;
    
- tipo ITF, quando aplicável;
    
- pressurizada ou pressureless;
    
- massa e tolerância;
    
- diâmetro;
    
- pressão interna, quando publicada;
    
- material e espessura da casca de borracha;
    
- material do feltro;
    
- espessura/massa do feltro, quando disponível;
    
- condição do feltro: novo, usado, gasto ou molhado;
    
- densidade ou distribuição de massa;
    
- momento de inércia medido ou calculável.
    

Separe requisitos ITF, especificações do fabricante, medições e valores derivados.

Não misture bolas pressurizadas, pressureless, tipos diferentes ou estados de feltro incompatíveis.

O objetivo é formar uma base física de várias bolas reais para posteriormente sintetizar uma única bola de tênis representativa para o jogo.

## 2. Levantamento de movimento e comportamento físico

Usando as bolas identificadas anteriormente, localize estudos experimentais sobre compressão, impacto, quique, atrito, rotação, voo e perda de pressão de cada modelo encontrado

Extraia, quando disponíveis:

- pressão interna usada;
    
- perda de pressão com o tempo;
    
- curva força–deformação;
    
- rigidez efetiva;
    
- deformação durante impacto;
    
- recuperação da forma;
    
- histerese/perda de energia;
    
- COR em função da velocidade;
    
- velocidade incidente e de rebote;
    
- altura de queda e rebote;
    
- força máxima;
    
- duração do contato;
    
- impacto bola–quadra;
    
- impacto bola–raquete;
    
- atrito bola–quadra;
    
- impacto oblíquo;
    
- alteração/reversão de spin;
    
- relação entre velocidade tangencial e rotação;
    
- diferenças entre hard court, saibro, grama e pisos sintéticos;
    
- resistência ao rolamento/deslizamento, quando publicada;
    
- CD em função da velocidade/Reynolds;
    
- CL/Magnus em função do spin;
    
- influência do feltro no arrasto;
    
- influência de feltro novo/usado ou seco/molhado;
    
- torque aerodinâmico;
    
- perda de spin durante o voo.
    

Registre velocidade, spin, pressão, superfície e estado do feltro necessários para interpretar os resultados.

Não trate COR, rigidez, atrito, CD ou CL como constantes universais quando variarem com velocidade, pressão ou spin.

Priorize fenômenos perceptíveis em lançamentos, chutes, impactos, quique e voo.

## 3. Síntese em uma única bola de tênis

Usando todos os dados anteriores, sintetize uma única **bola de tênis representativa com valores médios coerentes consistentes para alimentar a base de dado de um jogo indie que irá simular a fisica de bolas de forma convicentemente realista.

Não reproduza um fabricante específico. Combine criticamente os dados reais para obter valores centrais ou típicos.

Evite médias diretas entre bolas pressurizadas e pressureless ou entre condições incompatíveis. Escolha um comportamento representativo de uma bola de tênis competitiva moderna.

Quando uma propriedade variar com velocidade, pressão ou spin, use uma pequena curva, faixa ou função.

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
    
- spin decay;
    
- efeito aerodinâmico representativo do feltro.
    

Apresente:

|Parâmetro|Valor recomendado|Unidade|Faixa observada|
|---|---|---|---|
|Massa||kg||
|Raio||m||
|Inércia||kg·m²||
|Pressão||kPa||
|Rigidez||N/m||
|COR||||
|Amortecimento||||
|Atrito estático||||
|Atrito cinético||||
|Resistência ao rolamento||||
|CD||||
|CL/Magnus||||
|Spin decay||||
|Efeito do feltro||||

Classifique cada valor como **BASEADO EM DADOS**, **DERIVADO** ou **APROXIMAÇÃO PARA JOGO**.

O resultado deve ser uma única `TennisBallPhysics` representativa e adequada para simulação em tempo real.

## 4. Funções e variáveis para o motor de física

A partir da `TennisBallPhysics` sintetizada, proponha as variáveis e funções mínimas para implementar a bola em um jogo indie de física estilo Besiege.

A bola poderá ser:

- lançada;
    
- arremessada;
    
- chutada;
    
- atingida por objetos;
    
- bater em chão, paredes, estruturas e personagens;
    
- quicar;
    
- rolar/deslizar;
    
- receber topspin, backspin ou sidespin;
    
- voar em ambientes fechados e campo aberto.
    

Defina variáveis para:

- posição;
    
- velocidade linear;
    
- velocidade angular;
    
- orientação;
    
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
    
- spin decay;
    
- fator aerodinâmico do feltro;
    
- vento.
    

Proponha funções para:

1. gravidade e movimento linear;
    
2. movimento rotacional;
    
3. drag;
    
4. efeito Magnus;
    
5. perda gradual de spin;
    
6. colisão normal;
    
7. COR dependente da velocidade;
    
8. influência simplificada da pressão;
    
9. deformação/amortecimento;
    
10. colisão oblíqua;
    
11. atrito e alteração/reversão de spin;
    
12. rolamento/deslizamento;
    
13. interação com diferentes materiais;
    
14. vento externo.
    

Indique quais cálculos ocorrem continuamente e quais somente durante colisões.

Use fórmulas simples, pequenas curvas, lookup tables ou pseudocódigo. Evite CFD, elementos finitos ou simulação detalhada da borracha e do feltro.

Priorize principalmente o comportamento característico da bola de tênis: **quique elástico, forte influência do spin, arrasto significativo pelo feltro e mudança de trajetória pelo efeito Magnus**.