  

## 1. Levantamento de características estáticas

Localize regulamentos, fichas técnicas e estudos de bolas de basquete reais identificadas por fabricante, modelo e tamanho, priorizando bolas oficiais ou competitivas de marcas como Wilson, Spalding, Molten e outras relevantes.

Para cada bola, registre:

- fabricante/modelo/ano;
    
- tamanho (7, 6, 5 etc.);
    
- uso indoor/outdoor;
    
- massa e tolerância;
    
- circunferência/diâmetro;
    
- pressão recomendada;
    
- materiais da cobertura;
    
- construção da carcaça;
    
- bladder/câmara;
    
- número e geometria dos painéis e canais;
    
- espessuras de camadas, quando publicadas;
    
- densidades/massas por camada, quando disponíveis;
    
- momento de inércia medido ou calculável;
    
- textura/pebbling relevante.
    

Separe claramente valores regulamentares, especificações do fabricante, medições experimentais e valores derivados.

Não misture tamanhos, modelos ou versões indoor/outdoor.

O objetivo é criar uma base de características físicas reais de várias bolas de basquete para posterior síntese em uma única bola representativa para videogame.

## 2. Levantamento de movimento e comportamento físico

Usando os modelos de bolas de basquete identificados anteriormente, localize estudos experimentais que descrevam seu comportamento durante movimento, impacto e contato.

Priorize dados úteis para uma simulação em tempo real.

Extraia, quando disponíveis:

- pressão interna usada no ensaio;
    
- curva força–deformação;
    
- rigidez efetiva;
    
- deformação durante impacto;
    
- coeficiente de restituição (COR);
    
- COR em diferentes velocidades e pressões;
    
- velocidade de impacto e rebote;
    
- altura de queda/rebote;
    
- força máxima;
    
- duração do contato;
    
- perda de energia/amortecimento;
    
- rebotes sucessivos;
    
- atrito estático e cinético;
    
- atrito mão–bola;
    
- atrito bola–quadra;
    
- impacto oblíquo;
    
- alteração e geração de spin;
    
- relação entre movimento tangencial e rotação;
    
- resistência ao rolamento;
    
- desaceleração durante rolamento;
    
- coeficiente de arrasto CD;
    
- efeito Magnus/CL;
    
- redução do spin durante o voo.
    

Considere superfícies como madeira, concreto, borracha e pisos esportivos.

Registre velocidade, pressão, superfície e condições experimentais necessárias para interpretar cada dado.

Não trate COR, rigidez ou atrito como constantes universais quando os estudos mostrarem dependência de velocidade, pressão ou superfície.

Priorize comportamento perceptível no jogo e dispense detalhes constitutivos que não alterem significativamente o movimento da bola.

## 3. Síntese em uma única bola de basquete

Usando todos os dados levantados nas duas pesquisas anteriores, sintetize uma única **bola de basquete representativa para videogame**.

Não reproduza um fabricante específico. Combine criticamente dados de várias bolas reais para obter valores centrais ou típicos.

Não faça média aritmética de resultados obtidos em condições incompatíveis. Quando uma propriedade variar com velocidade, pressão ou superfície, produza uma pequena curva, faixa ou função representativa.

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
    
- duração do contato;
    
- atrito estático;
    
- atrito cinético;
    
- resistência ao rolamento;
    
- CD;
    
- CL/Magnus;
    
- perda de spin.
    

Quando necessário, deixe propriedades de contato dependentes do material da superfície.

Apresente uma tabela:

|Parâmetro|Valor recomendado|Unidade|Faixa observada|
|---|---|---|---|
|Massa||kg||
|Raio||m||
|Inércia||kg·m²||
|Pressão||kPa/psi||
|Rigidez||N/m||
|COR||||
|Amortecimento||||
|Atrito estático||||
|Atrito cinético||||
|Resistência ao rolamento||||
|CD||||
|CL/Magnus||||
|Spin decay||||

Classifique cada valor como **BASEADO EM DADOS**, **DERIVADO** ou **APROXIMAÇÃO PARA JOGO**.

O resultado deve representar uma única `BasketballPhysics`, convincente e barata de simular em tempo real.

## 4. Funções e variáveis para o motor de física

A partir da `BasketballPhysics` sintetizada anteriormente, proponha as variáveis e funções mínimas necessárias para implementar a bola em um jogo indie de física estilo Besiege.

A bola poderá ser:

- lançada;
    
- arremessada;
    
- chutada;
    
- empurrada;
    
- atingida por objetos;
    
- colidida com chão, paredes, estruturas, personagens e outras bolas;
    
- usada em ambientes fechados ou campo aberto.
    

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
    
- vento.
    

Proponha funções simples para:

1. gravidade e movimento linear;
    
2. movimento e torque rotacional;
    
3. resistência do ar;
    
4. efeito Magnus;
    
5. perda gradual de spin;
    
6. colisão normal;
    
7. COR dependente da velocidade;
    
8. deformação/amortecimento simplificados;
    
9. colisão oblíqua;
    
10. atrito e geração/alteração de spin;
    
11. rolamento;
    
12. interação com diferentes materiais;
    
13. influência simplificada da pressão interna.
    

Explique quais cálculos devem ocorrer a cada frame e quais somente durante colisões.

Use fórmulas simples, pseudocódigo ou funções matemáticas leves. Evite elementos finitos, simulação detalhada das camadas internas ou qualquer cálculo cujo custo não resulte em diferença perceptível para o jogador.

O objetivo é obter uma bola de basquete fisicamente convincente, divertida e estável, não uma reprodução científica completa.