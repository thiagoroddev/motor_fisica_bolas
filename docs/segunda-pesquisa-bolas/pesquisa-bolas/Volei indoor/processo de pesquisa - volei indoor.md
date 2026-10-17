  

## 1. Levantamento de características estáticas

Localize regulamentos, fichas técnicas e estudos de bolas de vôlei indoor reais identificadas por fabricante, modelo e ano, priorizando Mikasa, Molten e outros modelos competitivos.

Para cada bola, registre:

- fabricante/modelo/ano;
    
- massa e tolerância;
    
- circunferência/diâmetro;
    
- pressão recomendada;
    
- materiais da cobertura;
    
- número/formato dos painéis;
    
- costuras/uniões;
    
- textura;
    
- camadas internas;
    
- bladder/câmara;
    
- espessuras/densidades quando disponíveis;
    
- distribuição de massa;
    
- momento de inércia medido ou calculável.
    

Separe requisitos FIVB, fabricante, medição e valores derivados.

Não use dados de bolas de praia como equivalentes.

O objetivo é formar uma base física de várias bolas reais para posteriormente sintetizar uma única bola representativa.

## 2. Levantamento de movimento e comportamento físico

Usando as bolas identificadas, localize estudos experimentais sobre impacto, deformação, atrito, rotação e aerodinâmica de cada modelo.

Extraia, quando disponíveis:

- pressão interna usada;
    
- curva força–deformação;
    
- rigidez efetiva;
    
- deformação durante impacto;
    
- COR em diferentes velocidades/pressões;
    
- velocidade incidente e de rebote;
    
- força máxima;
    
- duração do contato;
    
- amortecimento/perda de energia;
    
- contato mão–bola;
    
- atrito mão–bola;
    
- impacto contra piso;
    
- impacto oblíquo;
    
- geração/alteração de spin;
    
- atrito contra madeira, PU, PVC e pisos esportivos;
    
- CD em função da velocidade/Reynolds;
    
- CL/Magnus;
    
- influência de painéis, costuras e textura;
    
- forças laterais instáveis;
    
- comportamento de float serve;
    
- spin decay.
    

Não trate COR, rigidez, CD ou CL como constantes universais quando variarem com pressão, velocidade ou spin.

Priorize fenômenos perceptíveis em saque, ataque, lançamento, quique, colisões e voo.

## 3. Síntese em uma única bola de vôlei indoor

Usando todos os dados anteriores, sintetize uma única **bola de vôlei indoor representativa com os valores medios consistentes e coerentes para alimentar dados de um jogo de fisica de bolas indie convicentemente realista**.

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
    
- resistência ao rolamento;
    
- CD;
    
- CL/Magnus;
    
- spin decay;
    
- intensidade simplificada de instabilidade em baixo spin/float serve.
    

Use pequenas curvas ou funções quando necessário.

Apresente tabela com valor recomendado, unidade e faixa observada.

Classifique como **BASEADO EM DADOS**, **DERIVADO** ou **APROXIMAÇÃO PARA JOGO**.

O resultado deve ser uma única `IndoorVolleyballPhysics` representativa.

## 4. Funções e variáveis para o motor de física

A partir da `IndoorVolleyballPhysics`, proponha variáveis e funções mínimas para implementar a bola em um jogo indie estilo Besiege.

A bola poderá ser lançada, arremessada, chutada, atingida, bater em chão, paredes, objetos/personagens e receber diferentes rotações.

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
    
- spin decay.
    

Proponha funções para:

1. gravidade;
    
2. movimento linear/rotacional;
    
3. drag;
    
4. Magnus;
    
5. perda de spin;
    
6. instabilidade de float serve;
    
7. colisão normal;
    
8. COR dependente da velocidade;
    
9. influência da pressão;
    
10. deformação/amortecimento;
    
11. colisão oblíqua;
    
12. atrito e transferência de spin;
    
13. interação com diferentes pisos;
    
14. vento apenas quando usada ao ar livre.
    

Use funções simples, pequenas curvas ou lookup tables. Evite CFD, elementos finitos e simulação detalhada das camadas internas.

Priorize quique, contato, spin, Magnus e comportamento de float serve.