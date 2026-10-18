Localize livros, artigos originais, revisões técnicas e implementações de referência sobre **modelos de contato deformável entre corpos**, com foco em esferas e bolas esportivas usadas em simulação física em tempo real.

O objetivo é entender como representar **deformação, força de contato, duração do impacto e dissipação de energia** sem usar elementos finitos ou simulação detalhada dos materiais internos.

Priorize modelos simples, estáveis e adequados para jogos.

## Contato elástico de Hertz

Pesquise a teoria de contato de Hertz para:

- esfera contra plano;
    
- esfera contra esfera.
    

Extraia:

- relação força–deformação;
    
- expoente da deformação;
    
- rigidez equivalente;
    
- raio equivalente;
    
- módulo elástico equivalente;
    
- hipóteses do modelo;
    
- unidades de cada termo;
    
- limites de validade.
    

Explique a forma geral:

`F = k δ^n`

e em quais situações `n = 3/2` é apropriado.

Mostre como obter `k` para esfera–plano e esfera–esfera quando as propriedades elásticas forem conhecidas.

Explique também por que uma bola esportiva multicamada ou pneumática pode não obedecer exatamente ao contato Hertziano clássico.

## Modelos força–deformação genéricos

Pesquise modelos onde a força normal possa ser representada simplesmente por:

`F_elastic = k δ^n`

com `k` e `n` ajustados a partir de dados experimentais.

Compare:

- mola linear `n = 1`;
    
- Hertz `n = 1.5`;
    
- outros expoentes ajustados experimentalmente.
    

Explique quando vale mais usar uma curva força–deformação medida da própria bola do que tentar calcular `k` a partir de módulo de Young.

## Amortecimento durante o contato

Pesquise como incluir dissipação de energia durante compressão e restituição.

Compare:

- Kelvin–Voigt;
    
- mola + amortecedor linear;
    
- amortecimento dependente da deformação;
    
- Hunt–Crossley;
    
- Lankarani–Nikravesh;
    
- outros modelos simples relevantes.
    

Identifique para cada modelo:

- equação;
    
- significado dos parâmetros;
    
- relação com velocidade de deformação `δ̇`;
    
- dissipação de energia;
    
- comportamento durante compressão e restituição;
    
- possibilidade de gerar força de tração não física;
    
- custo computacional.
    

## Hunt–Crossley

Estude em detalhe o modelo Hunt–Crossley.

Extraia a formulação original e versões usadas posteriormente em dinâmica de contato.

Explique termos como:

- penetração/deformação `δ`;
    
- velocidade de penetração `δ̇`;
    
- rigidez `k`;
    
- expoente `n`;
    
- coeficiente de dissipação/amortecimento.
    

Mostre como a força normal evolui durante:

1. início do contato;
    
2. compressão;
    
3. deformação máxima;
    
4. restituição;
    
5. separação.
    

Explique por que esse modelo pode representar melhor impactos deformáveis do que uma mola linear simples.

## Lankarani–Nikravesh

Pesquise o modelo Lankarani–Nikravesh e sua relação com Hunt–Crossley.

Extraia:

- equação de força;
    
- termo de dissipação;
    
- relação entre amortecimento e coeficiente de restituição;
    
- hipótese de pequenas perdas ou outros limites publicados;
    
- vantagens e limitações.
    

Determine se esse modelo permite utilizar diretamente o `COR` obtido nas pesquisas experimentais das bolas para estimar o termo dissipativo.

## COR versus modelo força–tempo

Explique a relação entre:

- coeficiente de restituição;
    
- rigidez;
    
- amortecimento;
    
- velocidade inicial de impacto;
    
- deformação máxima;
    
- duração do contato;
    
- energia dissipada.
    

Investigue como calibrar um modelo de contato para reproduzir simultaneamente:

- `COR(v)`;
    
- deformação máxima;
    
- tempo de contato.
    

Explique por que ajustar apenas COR pode não reproduzir corretamente a duração e a deformação do impacto.

## Curvas experimentais

Pesquise como utilizar diretamente dados experimentais de:

- força × deformação;
    
- força × tempo;
    
- loading/unloading;
    
- deformação máxima;
    
- duração do contato.
    

Compare três opções para o jogo:

1. modelo analítico;
    
2. curva ajustada;
    
3. pequena lookup table.
    

Explique qual oferece melhor compromisso entre fidelidade, estabilidade e custo.

## Pressão interna

Para bolas pneumáticas, investigue de forma simplificada como a pressão interna altera:

- rigidez efetiva;
    
- deformação máxima;
    
- duração do contato;
    
- COR.
    

Não é necessário simular termodinâmica detalhada do gás.

O objetivo é permitir algo simples como:

`k_eff = f(pressão)`

quando os dados experimentais justificarem.

## Integração do contato

Pesquise cuidados numéricos ao integrar forças de contato muito rígidas:

- timestep;
    
- substepping;
    
- stiffness;
    
- damping;
    
- estabilidade;
    
- explosão numérica;
    
- penetração excessiva.
    

Explique como escolher `dt` ou substeps em função da rigidez e duração típica do contato.

Compare isso com o modelo impulsivo do item anterior.

## Quando usar impulso ou contato deformável

Defina critérios práticos para o motor:

**Impulse model**

- colisões rápidas;
    
- deformação não precisa ser observada;
    
- baixo custo.
    

**Compliant contact**

- deformação relevante;
    
- tempo de contato importante;
    
- múltiplos contatos;
    
- bola muito elástica;
    
- necessidade de força contínua durante o impacto.
    

Sugira se os dois modelos podem coexistir no mesmo motor.

## Modelo mínimo para o jogo

No final, proponha uma interface genérica como:

`ContactMaterial`

com parâmetros possíveis:

- stiffness;
    
- exponent;
    
- damping;
    
- restitutionCurve;
    
- maxDeformation;
    
- contactModel.
    

E funções como:

- `computePenetration()`;
    
- `computePenetrationVelocity()`;
    
- `computeElasticForce()`;
    
- `computeDampingForce()`;
    
- `computeNormalContactForce()`;
    
- `estimateContactDuration()`;
    
- `getStiffnessFromPressure()`;
    
- `calibrateFromCOR()`.
    

Mostre pseudocódigo para pelo menos:

- mola linear amortecida;
    
- Hertz simplificado;
    
- Hunt–Crossley.
    

Separe claramente:

- **TEORIA FÍSICA**;
    
- **MODELO DE CONTATO**;
    
- **PARÂMETRO MEDIDO**;
    
- **PARÂMETRO AJUSTADO**;
    
- **APROXIMAÇÃO PARA JOGO**.
    

Não entre ainda em atrito tangencial, stick/slip, rolamento, drag ou Magnus.

O objetivo final é escolher um modelo de **contato normal deformável simplificado** capaz de usar os dados já levantados de rigidez, COR, deformação e duração de contato das diferentes bolas, mantendo estabilidade e baixo custo computacional.