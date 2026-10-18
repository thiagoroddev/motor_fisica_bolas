  

## 1. Levantamento de características estáticas

Localize regulamentos, fichas técnicas e estudos de bolas de baseball reais identificadas por fabricante, modelo, liga e ano, priorizando MLB/Rawlings, NCAA e outros modelos competitivos bem documentados.

Para cada bola, registre:

- fabricante/modelo/ano;
    
- liga/categoria;
    
- massa e tolerância;
    
- circunferência/diâmetro;
    
- núcleo/pill;
    
- camadas de borracha;
    
- enrolamentos/fios;
    
- cobertura de couro ou material equivalente;
    
- número, altura e geometria das costuras;
    
- espessuras das camadas, quando publicadas;
    
- densidade ou massa das camadas, quando disponível;
    
- distribuição radial de massa;
    
- momento de inércia medido ou calculável;
    
- condição nova/usada quando relevante.
    

A baseball normalmente não é pressurizada; marque pressão interna como NÃO APLICÁVEL.

Separe valores regulamentares, especificações de fabricante, medições e valores derivados.

O objetivo é obter uma base de características reais de diversas baseballs para posteriormente sintetizar uma única bola representativa para o jogo.

## 2. Levantamento de movimento e comportamento físico

Usando as baseballs identificadas anteriormente, localize estudos experimentais sobre seu comportamento em movimento, impacto, colisão, rotação e voo.

Priorize dados úteis para simulação em tempo real.

Extraia, quando disponíveis:

- curva força–deformação;
    
- rigidez efetiva;
    
- deformação durante impacto;
    
- coeficiente de restituição (COR);
    
- variação do COR com velocidade;
    
- velocidade incidente e de rebote;
    
- força máxima;
    
- duração do contato;
    
- impulso;
    
- perda de energia/amortecimento;
    
- recuperação após impacto;
    
- efeito de impactos repetidos;
    
- atrito contra madeira, concreto, metal, terra, grama e outras superfícies;
    
- impacto oblíquo;
    
- alteração e geração de spin;
    
- relação entre velocidade tangencial e rotação;
    
- resistência ao rolamento e desaceleração;
    
- coeficiente de arrasto CD em função da velocidade/Reynolds;
    
- efeito Magnus e coeficiente CL;
    
- influência da rotação;
    
- torque aerodinâmico e perda de spin;
    
- influência das costuras e sua orientação no arrasto e forças laterais;
    
- comportamento aerodinâmico com pouco spin, incluindo efeitos semelhantes a knuckleball quando houver dados relevantes.
    

Registre velocidade, spin, superfície, orientação da costura e condições necessárias para interpretar os resultados.

Não trate COR, CD ou CL como constantes universais quando houver dependência de velocidade, spin ou orientação.

Priorize fenômenos perceptíveis durante lançamentos, arremessos, chutes, impactos e voo.

## 3. Síntese em uma única bola de baseball

Usando todos os dados levantados nas pesquisas anteriores, sintetize uma única **bola de baseball representativa para videogame**.

Não reproduza uma liga ou fabricante específico. Combine criticamente dados de baseballs reais para obter valores centrais ou típicos.

Não faça média direta entre experimentos incompatíveis. Quando uma propriedade variar significativamente com velocidade ou spin, produza uma pequena curva, faixa ou função.

Determine valores finais para:

- massa;
    
- raio;
    
- momento de inércia;
    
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
    
- intensidade simplificada do efeito das costuras.
    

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

Classifique cada resultado como **BASEADO EM DADOS**, **DERIVADO** ou **APROXIMAÇÃO PARA JOGO**.

O resultado deve ser uma única `BaseballPhysics` representativa e adequada para simulação em tempo real.

## 4. Funções e variáveis para o motor de física

A partir da `BaseballPhysics` sintetizada, proponha as variáveis e funções mínimas para implementar a bola em um jogo indie de física estilo Besiege.

A bola poderá ser:

- lançada ou arremessada;
    
- chutada;
    
- atingida por objetos;
    
- bater contra chão, paredes, estruturas e personagens;
    
- rolar;
    
- receber spin;
    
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
    
- rigidez;
    
- amortecimento;
    
- COR;
    
- atrito estático/cinético;
    
- resistência ao rolamento;
    
- CD;
    
- CL/Magnus;
    
- orientação simplificada das costuras;
    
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
    
9. deformação/amortecimento simplificados;
    
10. colisão oblíqua;
    
11. atrito e transferência de spin;
    
12. rolamento e desaceleração;
    
13. interação com diferentes materiais;
    
14. vento em ambientes externos.
    

Indique quais cálculos precisam ocorrer continuamente e quais somente durante colisões.

Para a aerodinâmica das costuras, proponha uma aproximação barata que permita pequenas diferenças de trajetória sem simular fluxo de ar detalhado.

Use funções matemáticas simples, curvas pequenas, lookup tables ou pseudocódigo. Evite elementos finitos, simulação das camadas internas ou CFD.

O objetivo é produzir uma baseball convincente em lançamentos, chutes, impactos, rolamento e voo, e não reproduzir cientificamente toda sua construção.