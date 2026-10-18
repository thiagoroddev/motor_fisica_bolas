Localize livros, artigos, documentação técnica e implementações de referência sobre **Continuous Collision Detection (CCD)** para corpos rígidos em alta velocidade, com foco em esferas usadas em jogos de física em tempo real.

O motor deverá impedir que bolas pequenas ou muito rápidas atravessem paredes, chão, objetos ou outras bolas entre dois timesteps.

Priorize métodos simples, robustos e baratos computacionalmente.

## Problema de tunneling

Explique o problema de **tunneling** em detecção discreta.

Considere:

`posição atual → integração → posição seguinte`

Se a bola atravessar completamente um objeto entre esses dois estados, a colisão pode nunca ser detectada.

Relacione o risco com:

- velocidade;
    
- raio da bola;
    
- espessura do obstáculo;
    
- tamanho do timestep;
    
- movimento do outro corpo.
    

Mostre critérios simples para detectar quando CCD é necessário.

## Detecção discreta versus contínua

Compare:

**Discrete Collision Detection**

- testa sobreposição apenas no estado atual;
    
- baixo custo;
    
- suficiente para objetos lentos.
    

**Continuous Collision Detection**

- considera o movimento durante todo o timestep;
    
- procura o instante da colisão;
    
- maior robustez para objetos rápidos.
    

Explique quando cada abordagem deve ser usada.

## Swept sphere

Dê atenção especial a **swept sphere**, por ser adequada às bolas do projeto.

Pesquise como representar uma esfera movendo-se de:

`x0 → x1`

durante `dt`.

Mostre como o movimento gera um volume varrido semelhante a uma cápsula.

Investigue testes contra:

- plano;
    
- esfera;
    
- AABB;
    
- OBB;
    
- triângulo;
    
- malha estática.
    

Priorize casos úteis para cenários de jogos.

## Time of Impact — TOI

Pesquise o conceito de:

`TOI ∈ [0,1]`

ou tempo real dentro do timestep.

Determine como encontrar o primeiro instante em que dois objetos entram em contato.

Para esfera–plano, derive uma solução analítica simples.

Para esfera–esfera, mostre como o problema pode ser reduzido ao movimento relativo e resolvido por uma equação quadrática.

Explique como obter:

- tempo de impacto;
    
- posição no impacto;
    
- normal;
    
- ponto de contato;
    
- velocidade relativa.
    

## Movimento relativo

Pesquise como transformar colisão entre dois corpos móveis em movimento relativo:

`v_rel = vA - vB`

Isso deverá permitir CCD entre:

- bola e objeto estático;
    
- bola e objeto móvel;
    
- bola e bola.
    

Explique como o raio combinado é usado no caso esfera–esfera.

## Sphere cast

Pesquise o conceito de:

`sphere cast`

ou swept sphere query.

Compare com:

- raycast;
    
- shape cast;
    
- capsule cast.
    

Explique por que um raycast do centro da bola não representa corretamente uma esfera com raio finito.

## Conservative advancement

Pesquise **conservative advancement** para CCD.

Explique:

- cálculo iterativo da distância;
    
- avanço seguro;
    
- estimativa de TOI;
    
- tolerância;
    
- limite de iterações.
    

Determine quando esse método vale a pena comparado às soluções analíticas para esferas.

## Speculative contacts

Pesquise **speculative contacts** como alternativa ou complemento ao CCD baseado em TOI.

Explique como o motor pode criar antecipadamente um contato quando prevê que dois corpos irão colidir dentro do próximo timestep.

Compare:

- vantagens;
    
- custo;
    
- robustez;
    
- falsos contatos;
    
- efeito sobre objetos deslizando próximos a superfícies.
    

## Substepping

Compare CCD com simplesmente aumentar o número de substeps.

Exemplo:

`dt → dt/2 → dt/4`

Explique:

- quando substepping resolve o problema;
    
- aumento de custo;
    
- quando ainda pode ocorrer tunneling;
    
- quando CCD seletivo é superior.
    

## CCD seletivo

Pesquise estratégias em que CCD só é ativado quando necessário.

Proponha critérios baseados em:

- deslocamento previsto;
    
- raio;
    
- tamanho do collider;
    
- velocidade relativa.
    

Exemplo conceitual:

`|v| dt > αR`

→ ativar CCD.

Explique como escolher `α` sem criar custo excessivo.

## Broad phase para objetos rápidos

Pesquise como expandir volumes de colisão usando o movimento previsto.

Inclua:

- swept AABB;
    
- fat AABB;
    
- temporal bounding volume.
    

Explique como obter candidatos potenciais sem testar CCD contra todos os objetos do cenário.

## Narrow phase contínua

Após encontrar candidatos, determine como calcular TOI apenas para os pares relevantes.

Priorize:

- sphere–plane;
    
- sphere–sphere;
    
- sphere–box;
    
- sphere–triangle.
    

Explique quais casos possuem solução analítica simples e quais podem exigir aproximação iterativa.

## Resolução após o TOI

Pesquise o fluxo correto:

1. integrar até `TOI`;
    
2. posicionar corpos no instante de contato;
    
3. resolver impulso/contato;
    
4. calcular tempo restante;
    
5. continuar integração.
    

Explique como evitar:

- objetos presos;
    
- repetição infinita do mesmo TOI;
    
- múltiplos impactos dentro do mesmo frame;
    
- ganho artificial de energia.
    

## Múltiplas colisões em um timestep

Considere casos como:

`bola → chão → parede`

dentro do mesmo timestep.

Pesquise:

- processamento sequencial de TOI;
    
- limite máximo de eventos CCD;
    
- remaining time;
    
- tolerância temporal;
    
- fallback para substeps.
    

Proponha uma estratégia adequada para jogos.

## CCD e corpos deformáveis simplificados

Explique como CCD geométrico pode detectar o instante inicial do contato, enquanto o modelo de:

- COR;
    
- impulso;
    
- Hertz;
    
- Hunt–Crossley;
    

resolve a resposta depois do impacto.

Não misture detecção contínua com o modelo físico de restituição.

## CCD e rotação

Determine quando a rotação do objeto precisa ser considerada na detecção contínua.

Para uma esfera perfeita, a orientação não altera sua geometria.

Explique por que isso simplifica bastante o CCD das bolas.

Considere separadamente obstáculos rotativos quando necessário.

## Precisão numérica

Pesquise:

- floating-point tolerance;
    
- epsilon espacial;
    
- epsilon temporal;
    
- TOI mínimo;
    
- penetration tolerance.
    

Explique como evitar:

- contatos duplicados;
    
- impacto repetido em `t = 0`;
    
- jitter;
    
- loops infinitos.
    

## Performance

Compare o custo aproximado de:

1. detecção discreta;
    
2. substepping global;
    
3. CCD para todos;
    
4. CCD apenas para corpos rápidos.
    

Recomende uma estratégia escalável para muitas bolas simultâneas.

## Arquitetura mínima

Proponha parâmetros como:

`CCDSettings`

- enabled;
    
- velocityThreshold;
    
- sweptDistanceThreshold;
    
- toiTolerance;
    
- maxTOIIterations;
    
- maxCCDImpactsPerStep.
    

E funções como:

- `needsCCD()`;
    
- `computeSweptAABB()`;
    
- `spherePlaneTOI()`;
    
- `sphereSphereTOI()`;
    
- `sphereBoxTOI()`;
    
- `sphereTriangleTOI()`;
    
- `findEarliestTOI()`;
    
- `advanceToTOI()`;
    
- `resolveTOIContact()`;
    
- `integrateRemainingTime()`.
    

## Resultado esperado

Compare pelo menos:

**Nível 1**

- discrete collision;
    
- substeps ocasionais.
    

**Nível 2**

- swept sphere;
    
- TOI analítico;
    
- CCD seletivo.
    

**Nível 3**

- conservative advancement;
    
- speculative contacts;
    
- múltiplos eventos TOI.
    

Recomende o nível adequado para o motor inicial.

Separe claramente:

- **DETECÇÃO DE COLISÃO**;
    
- **TIME OF IMPACT**;
    
- **RESPOSTA DE COLISÃO**;
    
- **MÉTODO NUMÉRICO**;
    
- **APROXIMAÇÃO PARA JOGO**.
    

Não repita em profundidade COR, atrito ou contato deformável. O CCD deve apenas descobrir **se, onde e quando** a colisão acontece.

O objetivo final é criar um sistema capaz de impedir tunneling em bolas rápidas, mantendo o custo baixo através de **CCD seletivo e swept sphere**.