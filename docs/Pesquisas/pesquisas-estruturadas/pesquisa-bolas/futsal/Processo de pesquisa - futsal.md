  

## 1. Levantamento de características estáticas

Localize regulamentos, fichas técnicas e estudos de bolas de futsal reais identificadas por fabricante, modelo, ano e tamanho.

Para cada bola, registre:

- fabricante/modelo/ano;
    
- tamanho;
    
- massa e tolerância;
    
- circunferência/diâmetro;
    
- pressão recomendada;
    
- construção de baixa restituição;
    
- materiais da cobertura;
    
- painéis e tipo de união;
    
- textura superficial;
    
- camadas internas;
    
- bladder/câmara;
    
- espessuras/densidades quando publicadas;
    
- distribuição de massa;
    
- momento de inércia medido ou calculável.
    

Separe requisitos FIFA/Futsal, especificações de fabricante, medições e valores derivados.

O objetivo é obter dados estáticos de várias bolas reais para posteriormente sintetizar uma única bola representativa para o jogo.

## 2. Levantamento de movimento e comportamento físico

Usando as bolas identificadas anteriormente, localize estudos experimentais sobre impacto, quique, rolamento, atrito, rotação e voo de cada uma das encontradas.

Extraia, quando disponíveis:

- pressão interna usada;
    
- rigidez e curva força–deformação;
    
- deformação durante impacto;
    
- influência da pressão na rigidez;
    
- coeficiente de restituição (COR);
    
- COR em diferentes velocidades e pressões;
    
- altura e velocidade de rebote;
    
- força máxima;
    
- duração do contato;
    
- perda de energia/amortecimento;
    
- sequência de rebotes;
    
- atrito em madeira, PVC, PU, borracha, concreto e outros pisos;
    
- impacto oblíquo;
    
- geração e alteração de spin;
    
- relação entre velocidade tangencial e rotação;
    
- slip/stick;
    
- resistência ao rolamento;
    
- desaceleração durante rolamento;
    
- influência da textura e pressão no rolamento;
    
- CD e efeito Magnus quando existirem dados úteis;
    
- perda de spin durante movimento.
    

Registre velocidade, pressão, superfície e spin necessários para interpretar os dados.

Não trate COR, atrito ou rigidez como constantes universais quando variarem com pressão, velocidade ou superfície.

Priorize fenômenos perceptíveis em chutes, passes, quique, colisões e rolamento.

## 3. Síntese em uma única bola de futsal

Usando todos os dados anteriores, sintetize uma única **bola de futsal representativa com a média realista coerente dos valores obtidos até aqui, de forma que possa servir de base para a criação de um jogo com física convicentemente realista**.

Não reproduza um fabricante específico. Combine criticamente dados de várias bolas reais para obter valores centrais ou típicos.

Não faça média direta entre experimentos incompatíveis. Use curvas ou faixas quando uma propriedade depender da velocidade ou pressão.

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
    
- desaceleração no piso;
    
- CD;
    
- CL/Magnus;
    
- perda de spin.
    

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

Classifique como **BASEADO EM DADOS**, **DERIVADO** ou **APROXIMAÇÃO PARA JOGO**.

O resultado deve ser uma única `FutsalBallPhysics` adequada para simulação em tempo real.

## 4. Funções e variáveis para o motor de física

A partir da `FutsalBallPhysics` sintetizada, proponha as variáveis e funções mínimas para implementar a bola em um jogo indie de física estilo Besiege.

A bola poderá ser chutada, lançada, atingida por objetos, bater em chão, paredes e personagens, quicar, rolar, receber spin e eventualmente ser usada ao ar livre.

Defina variáveis para:

- posição;
    
- velocidade linear;
    
- velocidade angular;
    
- massa;
    
- raio;
    
- momento de inércia;
    
- pressão;
    
- rigidez;
    
- amortecimento;
    
- COR;
    
- atrito estático/cinético;
    
- resistência ao rolamento;
    
- CD;
    
- CL/Magnus;
    
- vento.
    

Proponha funções para:

1. gravidade e movimento linear;
    
2. movimento rotacional;
    
3. colisão normal;
    
4. COR dependente da velocidade;
    
5. influência simplificada da pressão;
    
6. deformação/amortecimento;
    
7. colisão oblíqua;
    
8. atrito e transferência de spin;
    
9. rolamento e desaceleração;
    
10. interação com diferentes pisos;
    
11. drag;
    
12. Magnus;
    
13. perda gradual de spin;
    
14. vento externo.
    

Indique quais cálculos ocorrem continuamente e quais apenas durante colisões.

Use fórmulas simples, pequenas curvas, lookup tables ou pseudocódigo. Evite elementos finitos, CFD ou simulação detalhada das camadas internas.

Priorize principalmente o comportamento característico do futsal: **baixo quique, contato frequente com o piso, rolamento, atrito e resposta a chutes e passes**.