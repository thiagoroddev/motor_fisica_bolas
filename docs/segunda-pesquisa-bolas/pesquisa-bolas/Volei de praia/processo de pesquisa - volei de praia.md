  

## 1. Levantamento de características estáticas

Localize regulamentos, fichas técnicas e estudos de bolas de vôlei de praia reais identificadas por fabricante, modelo e ano.

Para cada bola, registre:

- fabricante/modelo/ano;
    
- massa e tolerância;
    
- circunferência/diâmetro;
    
- pressão recomendada;
    
- materiais da cobertura;
    
- número e geometria dos painéis;
    
- costuras/uniões;
    
- textura superficial;
    
- camadas internas;
    
- bladder/câmara;
    
- espessuras/densidades quando publicadas;
    
- distribuição de massa;
    
- momento de inércia medido ou calculável.
    

Separe requisitos FIVB, especificações de fabricante, medições e valores derivados.

Não use dados de bolas indoor como equivalentes.

O objetivo é formar uma base física de várias bolas reais para depois sintetizar uma única bola representativa para videogame.

## 2. Levantamento de movimento e comportamento físico

Usando as bolas identificadas, localize estudos experimentais sobre impacto, deformação, quique, atrito, rotação e voo de cada modelo.

Extraia, quando disponíveis:

- pressão interna usada;
    
- curva força–deformação;
    
- rigidez efetiva;
    
- deformação durante impacto;
    
- COR e variação com velocidade/pressão;
    
- velocidade incidente e de rebote;
    
- força máxima;
    
- duração do contato;
    
- perda de energia/amortecimento;
    
- atrito mão–bola;
    
- atrito contra areia e superfícies rígidas;
    
- impacto oblíquo;
    
- geração/alteração de spin;
    
- resistência ao rolamento na areia, quando houver dados;
    
- CD em função da velocidade/Reynolds;
    
- CL/Magnus;
    
- influência de painéis, costuras e textura;
    
- comportamento com pouco spin;
    
- forças aerodinâmicas instáveis;
    
- perda de spin;
    
- influência de vento;
    
- efeito de água, umidade e areia aderida, quando relevante.
    

Não trate COR, rigidez, CD ou CL como constantes universais quando variarem com pressão, velocidade ou spin.

Priorize fenômenos perceptíveis em saques, ataques, lançamentos, quique, contato com areia e voo externo.

## 3. Síntese em uma única bola de vôlei de praia

Usando todos os dados anteriores, sintetize uma única **bola de vôlei ide praia representativa com os valores medios consistentes e coerentes para alimentar dados de um jogo de fisica de bolas indie convicentemente realista**.

Não reproduza um fabricante específico. Combine criticamente dados reais para obter valores centrais ou típicos.

Determine:

- massa;
    
- raio;
    
- momento de inércia;
    
- pressão interna;
    
- rigidez;
    
- deformação típica;
    
- amortecimento;
    
- COR em baixa/média/alta velocidade;
    
- duração de contato;
    
- atrito;
    
- resistência ao rolamento na areia;
    
- CD;
    
- CL/Magnus;
    
- spin decay;
    
- intensidade simplificada de instabilidade em baixo spin;
    
- sensibilidade ao vento.
    

Use curvas simples quando necessário.

Apresente tabela com valor recomendado, unidade e faixa observada.

Classifique como **BASEADO EM DADOS**, **DERIVADO** ou **APROXIMAÇÃO PARA JOGO**.

O resultado deve ser uma única `BeachVolleyballPhysics` representativa.

## 4. Funções e variáveis para o motor de física

A partir da `BeachVolleyballPhysics`, proponha variáveis e funções mínimas para implementar a bola em um jogo estilo Besiege.

A bola poderá ser lançada, arremessada, chutada, atingida, bater em objetos/personagens, quicar, rolar na areia e voar em ambiente externo.

Defina variáveis para:

- posição;
    
- velocidade linear;
    
- velocidade angular;
    
- massa;
    
- raio;
    
- inércia;
    
- pressão;
    
- rigidez;
    
- amortecimento;
    
- COR;
    
- atrito;
    
- resistência ao rolamento;
    
- CD;
    
- CL/Magnus;
    
- spin decay;
    
- vento.
    

Proponha funções para:

1. gravidade;
    
2. movimento linear/rotacional;
    
3. drag;
    
4. Magnus;
    
5. perda de spin;
    
6. instabilidade em baixo spin;
    
7. vento;
    
8. colisão normal;
    
9. COR dependente da velocidade;
    
10. influência da pressão;
    
11. deformação/amortecimento;
    
12. colisão oblíqua;
    
13. atrito e transferência de spin;
    
14. interação com areia e outros materiais.
    

Use funções simples, curvas pequenas ou lookup tables. Evite CFD e simulação detalhada das camadas internas.

Priorize voo afetado por vento, baixo spin, impacto e interação com areia.