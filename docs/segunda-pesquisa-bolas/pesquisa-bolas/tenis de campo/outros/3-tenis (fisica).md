Localize dados experimentais e técnicos de bolas de tênis reais que sejam suficientes para criar uma simulação física convincente em um jogo indie estilo Besiege.

O objetivo NÃO é reproduzir cientificamente toda a estrutura interna da bola, mas obter parâmetros úteis para simular lançamento, queda, quique, colisões, contato com quadra e raquete, rotação, deslizamento e voo.

Priorize bolas comerciais bem identificadas, como Wilson, Dunlop, Penn, Slazenger, Head e outros fabricantes relevantes.

Mantenha separados:

- bolas pressurizadas e pressureless;
- Type 1, Type 2, Type 3 e High Altitude, quando pertinente;
- fabricantes e modelos diferentes;
- bolas novas e usadas;
- feltro novo, gasto, molhado ou envelhecido;
- diferentes estados de pressão interna.

Não atribua propriedades de uma bola genérica de tênis a um modelo comercial específico.

Como a bola de tênis é uma casca elastomérica oca coberta por feltro, investigue principalmente a influência de:

- pressão interna;
- deformação da borracha;
- feltro;
- velocidade de impacto;
- superfície.

Extraia principalmente:

- massa;
- diâmetro;
- momento de inércia, se medido ou calculável;
- pressão interna inicial;
- pressão recomendada ou típica;
- perda de pressão ao longo do tempo;
- diferença entre bolas pressurizadas e pressureless;
- rigidez global da bola;
- curva força–deformação, quando disponível;
- influência da pressão sobre a rigidez;
- deformação máxima durante impacto;
- recuperação da forma;
- perda de energia/histerese;
- coeficiente de restituição (COR);
- COR em diferentes velocidades;
- influência da pressão no COR;
- velocidade incidente e velocidade de rebote;
- altura de queda e rebote;
- força máxima, quando disponível;
- duração do contato;
- comportamento de rebotes sucessivos;
- coeficiente de atrito bola–quadra;
- impacto oblíquo contra a quadra;
- velocidade horizontal antes/depois do quique;
- ângulo de entrada e saída;
- spin antes/depois;
- alteração ou reversão de spin;
- slip/grip quando houver dados úteis;
- diferenças relevantes entre hard court, saibro, grama e pisos sintéticos;
- contato bola–raquete;
- velocidade da bola antes e depois do impacto;
- velocidade da raquete;
- duração do contato;
- spin gerado;
- influência das cordas no spin e velocidade de saída;
- coeficiente de arrasto aerodinâmico CD;
- influência da velocidade/Reynolds sobre o arrasto;
- coeficiente de sustentação CL ou dados para efeito Magnus;
- influência do spin na trajetória;
- torque aerodinâmico e redução do spin durante o voo;
- influência do feltro no arrasto e Magnus;
- diferenças aerodinâmicas entre feltro novo e usado;
- efeito de bola seca e molhada quando disponível.

Não é necessário modelar detalhadamente borracha, feltro, adesivos, permeabilidade, modelos hiperelásticos, DMA, séries de Prony ou outros parâmetros constitutivos avançados, exceto quando forem necessários para estimar a resposta global da bola.

Também não é necessário modelar detalhadamente cada corda da raquete. Para o jogo, priorize o efeito resultante do conjunto raquete/cordas sobre:

- velocidade de saída;
- COR;
- ângulo de saída;
- geração de spin;
- amortecimento.

No final, produza uma tabela compacta para implementação em um motor de física:

| Parâmetro            | Valor/faixa | Unidade   | Condição           | Fonte |
| -------------------- | ----------: | --------- | ------------------ | ----- |
| Massa                |             | kg        |                    |       |
| Raio                 |             | m         |                    |       |
| Momento de inércia   |             | kg·m²     |                    |       |
| Pressão interna      |             | kPa / psi |                    |       |
| Perda de pressão     |             | %/tempo   |                    |       |
| Rigidez efetiva      |             | N/m       | pressão            |       |
| COR baixa velocidade |             |           | superfície/pressão |       |
| COR média velocidade |             |           | superfície/pressão |       |
| COR alta velocidade  |             |           | superfície/pressão |       |
| Deformação máxima    |             | mm        |                    |       |
| Tempo de contato     |             | ms        |                    |       |
| Atrito em hard court |             |           |                    |       |
| Atrito em clay       |             |           |                    |       |
| Atrito em grass      |             |           |                    |       |
aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa

