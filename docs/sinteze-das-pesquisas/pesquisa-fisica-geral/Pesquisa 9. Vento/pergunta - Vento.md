Localize livros, artigos, documentação técnica e implementações de referência sobre **modelagem de vento em simulações físicas em tempo real**, com foco em bolas e outros corpos rígidos usados em jogos.

O objetivo é criar um sistema geral de vento que possa interagir com qualquer `BallPhysics` por meio da velocidade relativa do ar, sem criar modelos específicos para cada bola.

Priorize métodos fisicamente coerentes, estáveis e baratos computacionalmente.

## Velocidade relativa ao ar

Use como conceito central:

`v_rel = v_body - v_air`

onde:

- `v_body` = velocidade do corpo;
    
- `v_air` = velocidade local do ar.
    

Explique por que drag, Magnus e outros efeitos aerodinâmicos devem utilizar `v_rel`, e não a velocidade absoluta do objeto.

Analise:

- objeto parado com vento;
    
- objeto movendo-se no mesmo sentido do vento;
    
- movimento contra o vento;
    
- vento lateral;
    
- combinações 3D.
    

## Vento uniforme

Pesquise o caso mais simples:

`windVelocity = constante`

Mostre como um vetor 3D de vento pode representar:

- direção;
    
- intensidade;
    
- componente vertical.
    

Esse deve ser o modelo básico para ambientes externos.

Em ambientes fechados, permita simplesmente:

`windVelocity = (0,0,0)`

## Rajadas

Pesquise modelos simples de **wind gusts**.

Considere variações temporais de:

- intensidade;
    
- direção;
    
- duração.
    

Compare:

- pulsos;
    
- interpolação suave;
    
- ondas senoidais;
    
- ruído filtrado;
    
- processos estocásticos simples.
    

Evite alterações aleatórias bruscas frame a frame.

O vento deve variar de forma contínua para não produzir forças artificiais ou jitter.

## Turbulência simplificada

Pesquise modelos baratos de turbulência para jogos.

Compare:

- Perlin/Simplex noise;
    
- noise de baixa frequência;
    
- soma de frequências;
    
- filtered random noise;
    
- Dryden/Von Kármán apenas como referência quando aplicável.
    

Determine como gerar pequenas variações de velocidade do ar:

`v_air(x,t)`

sem CFD.

Separe:

- vento médio;
    
- rajada;
    
- turbulência pequena.
    

## Campo espacial de vento

Pesquise como representar vento diferente em posições distintas do cenário.

Considere:

- zonas de vento;
    
- volumes;
    
- campos vetoriais simples;
    
- funções analíticas;
    
- grids de baixa resolução.
    

Exemplos:

- vento mais forte em área aberta;
    
- corredor entre prédios;
    
- ventilador;
    
- túnel de vento;
    
- corrente ascendente;
    
- corrente descendente.
    

Proponha uma função:

`getWindVelocity(position, time)`

que devolva o vetor local do ar.

## Vento e obstáculos

Pesquise aproximações simples para o efeito de obstáculos no vento.

Considere:

- bloqueio;
    
- redução de velocidade atrás de paredes;
    
- zonas protegidas;
    
- canalização;
    
- wake simplificado.
    

Não use CFD.

Determine se esses efeitos podem ser representados com:

- wind volumes;
    
- multiplicadores;
    
- zonas direcionais;
    
- campos pré-definidos.
    

## Altura

Pesquise como a velocidade do vento pode variar com altura próximo ao solo.

Inclua de forma simplificada:

- wind shear;
    
- perfil logarítmico;
    
- power-law profile.
    

Determine se isso oferece benefício perceptível para bolas próximas ao solo.

Se não, recomende vento uniforme verticalmente como padrão.

## Rajadas sobre bolas leves e pesadas

Analise por que o mesmo vento produz respostas muito diferentes dependendo de:

- massa;
    
- raio;
    
- área frontal;
    
- `CD`;
    
- velocidade;
    
- momento de inércia.
    

Compare qualitativamente:

- ping-pong;
    
- vôlei;
    
- futebol;
    
- tênis;
    
- baseball;
    
- golfe;
    
- basquete;
    
- boliche.
    

O sistema de vento não deve conter regras por tipo de bola; as diferenças devem surgir dos parâmetros aerodinâmicos e da massa.

## Vento + Drag

Integre conceitualmente com o sistema aerodinâmico anterior.

O fluxo deve ser:

`wind → relativeAirVelocity → CD → dragForce`

Mostre que uma bola parada ainda pode sofrer força aerodinâmica se houver vento.

Não repita toda a teoria de drag; concentre-se na geração de `v_air`.

## Vento + Magnus

Explique como o vento altera também o efeito Magnus porque modifica `v_rel`.

Exemplo:

uma bola com sidespin lançada contra o vento poderá experimentar forças diferentes da mesma bola lançada a favor do vento.

Não use o vento apenas como força lateral adicional independente.

## Vento variável no tempo

Pesquise formas de atualizar:

`wind(t)`

sem depender do framerate.

Use tempo físico contínuo ou `fixed timestep`.

Evite algo como:

`randomWind()` a cada frame.

Proponha interpolação suave entre estados de vento.

## Determinismo

Pesquise como manter vento procedural reproduzível.

Inclua:

- seed;
    
- tempo;
    
- função de noise determinística.
    

Isso é importante para:

- replay;
    
- testes;
    
- multiplayer;
    
- depuração.
    

## Estado atmosférico

Considere uma estrutura:

`AirEnvironment`

contendo:

- airDensity;
    
- airViscosity;
    
- temperature;
    
- atmosphericPressure;
    
- windField.
    

Explique quais propriedades afetam diretamente o vento e quais afetam as forças aerodinâmicas calculadas posteriormente.

Não implemente meteorologia completa.

## Arquitetura mínima

Proponha uma interface:

`WindField`

com:

- baseVelocity;
    
- gustStrength;
    
- gustFrequency;
    
- turbulenceStrength;
    
- turbulenceScale;
    
- seed.
    

E funções como:

- `getBaseWind()`;
    
- `computeGust()`;
    
- `computeTurbulence()`;
    
- `getWindVelocity(position, time)`;
    
- `computeRelativeAirVelocity()`.
    

Permita também implementações como:

- `UniformWindField`;
    
- `ProceduralWindField`;
    
- `VolumeWindField`.
    

## Níveis de complexidade

Compare:

**Nível 1**

- vento uniforme constante.
    

**Nível 2**

- vento base;
    
- rajadas suaves;
    
- pequenas variações temporais.
    

**Nível 3**

- campo espacial;
    
- turbulência;
    
- volumes;
    
- obstáculos simplificados.
    

Recomende qual nível deve fazer parte do motor inicial.

## Resultado final

Proponha uma arquitetura simples em que:

`WorldPhysics`  
→ fornece ambiente;

`WindField`  
→ fornece `v_air`;

`Aerodynamics`  
→ calcula `v_rel`;

`BallPhysics`  
→ fornece `CD`, `CL` e outros parâmetros.

Separe claramente:

- **PARÂMETRO DO AMBIENTE**;
    
- **PARÂMETRO DA BOLA**;
    
- **CAMPO DE VENTO**;
    
- **MODELO AERODINÂMICO**;
    
- **APROXIMAÇÃO PARA JOGO**.
    

Não use CFD nem simulação meteorológica detalhada.

O objetivo final é criar um sistema genérico de vento capaz de afetar desde bolas extremamente leves, como ping-pong, até bolas pesadas, de forma natural a partir das mesmas leis aerodinâmicas.