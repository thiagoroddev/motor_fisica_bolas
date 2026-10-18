  

## 1. Levantamento de características estáticas

Localize regulamentos, fichas técnicas e estudos de bolas de softbol reais identificadas por fabricante, modelo, ano, tamanho e categoria.

Priorize bolas competitivas bem documentadas de fastpitch, slowpitch e categorias oficiais quando houver dados.

Para cada bola, registre:

- fabricante/modelo/ano;
    
- categoria/uso;
    
- diâmetro ou circunferência;
    
- massa e tolerância;
    
- tamanho nominal;
    
- núcleo;
    
- materiais internos;
    
- cobertura;
    
- costuras;
    
- altura/geometria da seam;
    
- dureza ou compressão nominal, quando publicada;
    
- espessuras/densidades de camadas, quando disponíveis;
    
- distribuição de massa;
    
- momento de inércia medido ou calculável.
    

Separe requisitos regulamentares, especificações do fabricante, medições e valores derivados.

Não misture fastpitch, slowpitch, tamanhos ou construções diferentes sem identificar claramente.

O objetivo é criar uma base física de várias softballs reais para posteriormente sintetizar uma única bola representativa para videogame.

## 2. Levantamento de movimento e comportamento físico

Usando as softballs identificadas anteriormente, localize estudos experimentais sobre deformação, impacto, quique, rotação, atrito, rolamento e voo de cada modelo.

Extraia, quando disponíveis:

- curva força–deformação;
    
- rigidez efetiva;
    
- deformação durante impacto;
    
- COR em função da velocidade;
    
- velocidade incidente e de rebote;
    
- força máxima;
    
- duração do contato;
    
- impulso;
    
- perda de energia/amortecimento;
    
- recuperação após impacto;
    
- efeito de impactos repetidos;
    
- impacto contra taco;
    
- velocidade de saída;
    
- geração de spin;
    
- impacto oblíquo;
    
- atrito contra madeira, metal, terra, grama e superfícies rígidas;
    
- transferência entre velocidade tangencial e rotação;
    
- resistência ao rolamento;
    
- desaceleração;
    
- CD em função da velocidade/Reynolds;
    
- efeito Magnus/CL;
    
- influência do spin;
    
- torque aerodinâmico;
    
- perda de spin;
    
- influência das costuras na aerodinâmica e estabilidade da trajetória.
    

Registre velocidade, spin, superfície, orientação da costura e condições relevantes.

Não trate COR, CD ou CL como constantes universais quando variarem com velocidade ou spin.

Priorize comportamento perceptível em arremessos, chutes, impactos, quique, rolamento e voo.

## 3. Síntese em uma única bola de softbol

Usando todos os dados anteriores, sintetize uma única bola de  softbol representativa com valores médios coerentes consistentes para alimentar a base de dado de um jogo indie que irá simular a fisica de bolas de forma convicentemente realista

Não reproduza um fabricante específico. Combine criticamente os dados reais para obter valores centrais ou típicos.

Evite médias diretas entre ensaios incompatíveis. Quando uma propriedade depender de velocidade ou spin, use uma pequena curva, faixa ou função.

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
    
- atrito estático;
    
- atrito cinético;
    
- resistência ao rolamento;
    
- CD;
    
- CL/Magnus;
    
- spin decay;
    
- efeito simplificado das costuras.
    

Apresente:

|Parâmetro|Valor recomendado|Unidade|Faixa observada|
|---|---|---|---|
|Massa||kg||
|Raio||m||
|Inércia||kg·m²||
|Rigidez||N/m||
|COR||||
|Amortecimento||||
|Atrito estático||||
|Atrito cinético||||
|Resistência ao rolamento||||
|CD||||
|CL/Magnus||||
|Spin decay||||
|Efeito das costuras||||

Classifique como **BASEADO EM DADOS**, **DERIVADO** ou **APROXIMAÇÃO PARA JOGO**.

O resultado deve ser uma única `SoftballPhysics` representativa e adequada para simulação em tempo real.

## 4. Funções e variáveis para o motor de física

A partir da `SoftballPhysics` sintetizada, proponha as variáveis e funções mínimas para implementar a bola em um jogo indie de física estilo Besiege.

A bola poderá ser:

- lançada ou arremessada;
    
- chutada;
    
- atingida por objetos;
    
- bater contra chão, paredes, estruturas e personagens;
    
- quicar;
    
- rolar;
    
- receber spin;
    
- voar em ambientes fechados ou externos.
    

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
    
- atrito estático/cinético;
    
- resistência ao rolamento;
    
- CD;
    
- CL/Magnus;
    
- fator simplificado das costuras;
    
- vento.
    

Proponha funções para:

1. gravidade e movimento linear;
    
2. movimento rotacional;
    
3. arrasto aerodinâmico;
    
4. efeito Magnus;
    
5. perda gradual de spin;
    
6. efeito aerodinâmico simplificado das costuras;
    
7. colisão normal;
    
8. COR dependente da velocidade;
    
9. deformação/amortecimento;
    
10. colisão oblíqua;
    
11. atrito e transferência de spin;
    
12. rolamento e desaceleração;
    
13. interação com diferentes materiais;
    
14. vento externo.
    

Indique quais cálculos ocorrem continuamente e quais somente durante colisões.

Use fórmulas simples, pequenas curvas, lookup tables ou pseudocódigo. Não use CFD, elementos finitos ou simulação detalhada da estrutura interna.

O objetivo é produzir uma softball convincente em arremessos, chutes, impactos, rolamento e voo, com baixo custo computacional.