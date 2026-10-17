  

## 1. Levantamento de características estáticas

Localize fichas técnicas, patentes, estudos experimentais e produtos comerciais de bolas-pula/Super Ball maciças, preferencialmente entre 2 e 6 cm de diâmetro.

Para cada amostra, registre:

- fabricante/modelo;
    
- diâmetro;
    
- massa;
    
- densidade;
    
- composição/material;
    
- construção homogênea ou em camadas;
    
- dureza Shore;
    
- módulo elástico, quando medido;
    
- outras propriedades mecânicas relevantes;
    
- distribuição de massa;
    
- momento de inércia medido ou calculável.
    

Mantenha tamanhos diferentes separados e não transfira automaticamente propriedades entre materiais ou fabricantes.

Separe valores de fabricante, medições experimentais, patentes e valores derivados.

O objetivo é formar uma base de bolas reais de alta elasticidade para posteriormente sintetizar uma única Super Ball representativa para videogame.

## 2. Levantamento de movimento e comportamento físico

Usando as bolas identificadas anteriormente, localize estudos experimentais sobre compressão, impacto, quique, atrito, rotação e rolamento.

Extraia, quando disponíveis:

- curva força–deformação;
    
- rigidez efetiva;
    
- deformação máxima;
    
- recuperação após compressão;
    
- histerese e energia dissipada;
    
- COR em função da velocidade de impacto;
    
- velocidade incidente e de rebote;
    
- altura de queda e rebote;
    
- força máxima;
    
- duração do contato;
    
- impulso;
    
- influência da temperatura;
    
- impacto em concreto, madeira, metal, borracha e outras superfícies;
    
- impactos sucessivos;
    
- impacto oblíquo;
    
- atrito estático e cinético;
    
- geração e alteração de spin;
    
- relação entre velocidade tangencial e rotação;
    
- resistência ao rolamento;
    
- desaceleração durante rolamento;
    
- drag aerodinâmico apenas quando houver dados úteis.
    

Registre velocidade, temperatura, superfície e condições relevantes de cada ensaio.

Não trate COR ou rigidez como constantes universais quando os dados mostrarem dependência de velocidade, temperatura ou deformação.

Priorize comportamento perceptível em quedas, lançamentos, chutes e colisões violentas.

## 3. Síntese em uma única Super Ball

Usando os dados levantados anteriormente, sintetize uma única **Super Ball representativa para videogame**.

Não reproduza um produto específico. Combine criticamente dados de diferentes bolas de alta elasticidade para obter valores centrais ou típicos.

Não faça média direta entre materiais, tamanhos ou condições incompatíveis. Quando COR ou rigidez variarem com velocidade, use uma pequena curva ou função.

Determine valores finais para:

- massa;
    
- raio;
    
- densidade;
    
- momento de inércia;
    
- rigidez efetiva;
    
- deformação típica;
    
- deformação máxima segura;
    
- amortecimento/histerese;
    
- COR;
    
- COR em baixa, média e alta velocidade;
    
- duração de contato;
    
- atrito estático;
    
- atrito cinético;
    
- resistência ao rolamento;
    
- perda de spin;
    
- drag, se relevante.
    

Apresente:

|Parâmetro|Valor recomendado|Unidade|Faixa observada|
|---|---|---|---|
|Massa||kg||
|Raio||m||
|Densidade||kg/m³||
|Inércia||kg·m²||
|Rigidez||N/m||
|COR||||
|Amortecimento||||
|Deformação máxima||mm||
|Atrito estático||||
|Atrito cinético||||
|Resistência ao rolamento||||
|Spin decay||||
|CD||||

Classifique como **BASEADO EM DADOS**, **DERIVADO** ou **APROXIMAÇÃO PARA JOGO**.

O resultado deve ser uma única `SuperBallPhysics`, extremamente elástica, mas estável para simulação em tempo real.

## 4. Funções e variáveis para o motor de física

A partir da `SuperBallPhysics` sintetizada, proponha as variáveis e funções mínimas para implementar a bola em um jogo indie de física estilo Besiege.

A bola poderá ser:

- largada de alturas diferentes;
    
- lançada;
    
- arremessada;
    
- chutada;
    
- disparada em alta velocidade;
    
- colidida contra paredes, chão, teto, objetos e personagens;
    
- usada em sequências rápidas de múltiplos impactos;
    
- receber spin e rolar.
    

Defina variáveis para:

- posição;
    
- velocidade linear;
    
- velocidade angular;
    
- massa;
    
- raio;
    
- momento de inércia;
    
- rigidez;
    
- deformação;
    
- amortecimento;
    
- COR;
    
- atrito estático/cinético;
    
- resistência ao rolamento;
    
- spin decay;
    
- CD, se necessário.
    

Proponha funções para:

1. gravidade e movimento linear;
    
2. movimento rotacional;
    
3. colisão normal;
    
4. COR dependente da velocidade;
    
5. mola/amortecedor simplificado para deformação;
    
6. limite de compressão;
    
7. recuperação da forma;
    
8. impacto oblíquo;
    
9. atrito e transferência de spin;
    
10. múltiplos rebotes sucessivos;
    
11. rolamento e desaceleração;
    
12. interação com materiais diferentes;
    
13. drag apenas quando sua influência for perceptível.
    

Indique quais cálculos precisam ocorrer continuamente e quais apenas durante colisões.

Use fórmulas simples, pequenas curvas, lookup tables ou pseudocódigo. Evite FEM ou simulação volumétrica detalhada do elastômero.

Priorize a característica principal da bola: **quiques muito altos, grande conservação de energia, deformação rápida e comportamento caótico/divertido em colisões múltiplas**.