Sim. Para o seu motor geral de `BallPhysics`, o rolamento pode ser tratado sem FEM e sem simular a deformação interna de cada bola. A arquitetura que mais faz sentido é:

**colisão/impacto → deslizamento de Coulomb → stick/rolamento sem escorregar → rolling resistance + spin friction → sleep**.

Isso é coerente com mecânica de corpos rígidos, barato para tempo real e parecido conceitualmente com o que motores como MuJoCo, ODE e Bullet fazem ao separar atrito tangencial, rolling friction e spinning/torsional friction. [MuJoCo Docs](https://mujoco.readthedocs.io/en/stable/computation/?utm_source=chatgpt.com)

---

# 1. Referências mais úteis encontradas

Para construir essa parte do motor, eu usaria estas como referências principais:

|Fonte|Principal utilidade|
|---|---|
|K. L. Johnson, _Contact Mechanics_, caps. 8–9|rolling contact, creep, micro-slip, deformação e rolling resistance|
|Roy Featherstone, _Rigid Body Dynamics Algorithms_|dinâmica 3D e implementação computacional|
|W. J. Stronge, _Impact Mechanics_|transição impacto/atrito/spin|
|Stewart & Trinkle (1996)|corpos rígidos + Coulomb + integração numérica estável|
|Ishkhanyan & Karapetyan (2010)|bola com sliding + spinning + rolling friction|
|Brilliantov & Pöschel (1998)|origem viscoelástica da rolling resistance|
|Persson (2010)|rolling resistance dependente de carga/velocidade|
|MuJoCo|implementação separada de tangential/torsional/rolling friction|
|ODE|`mu`, `rho`, `rho2`, `rhoN` para contato|
|Bullet|`friction`, `rollingFriction`, `spinningFriction`, sleeping|

Johnson distingue rolling, sliding e spin e mostra que, em contatos elásticos reais, pode existir micro-slip mesmo quando macroscopicamente a bola parece estar em pure rolling. [Cambridge University Press](https://www.cambridge.org/core/books/abs/contact-mechanics/rolling-contact-of-elastic-bodies/91A94D19FC953ED1007B6DD2927E8FE5?utm_source=chatgpt.com)

O artigo de Ishkhanyan & Karapetyan é especialmente interessante porque trata explicitamente uma **bola homogênea em plano horizontal considerando simultaneamente sliding, spinning e rolling friction**. [DOI](https://doi.org/10.3103%2FS0025654410020019?utm_source=chatgpt.com)

---

# 2. Cinemática do ponto de contato

## **LEI FÍSICA**

Para qualquer ponto de um corpo rígido:

\[ \boxed{ \mathbf v_P = \mathbf v_{CM} + \boldsymbol\omega\times\mathbf r } \]

onde:

- \(\mathbf v_{CM}\): velocidade do centro de massa;
- \(\boldsymbol\omega\): velocidade angular;
- \(\mathbf r\): vetor do centro de massa até o ponto;
- \(\mathbf v_P\): velocidade daquele ponto.

Para o ponto de contato de uma esfera:

\[ \mathbf r=-R\mathbf n \]

onde \(\mathbf n\) é a normal da superfície.

Então:

\[ \boxed{ \mathbf v_c = \mathbf v + \boldsymbol\omega\times(-R\mathbf n) } \]

ou:

\[ \boxed{ \mathbf v_c= \mathbf v+R(\mathbf n\times\boldsymbol\omega) } \]

Para uma superfície estacionária, a condição de rolamento sem deslizamento é:

\[ \boxed{ \mathbf v_{c,t}=0 } \]

isto é, a componente tangencial da velocidade do ponto de contato deve ser zero.

A relação escalar conhecida:

\[ \boxed{v=\omega R} \]

é apenas um caso particular 2D. [OpenStax](https://openstax.org/books/university-physics-volume-1/pages/11-1-rolling-motion?utm_source=chatgpt.com)

---

# 3. Velocidade relativa no contato

Para dois corpos A e B:

\[ \mathbf v_{cA} = \mathbf v_A+ \boldsymbol\omega_A\times\mathbf r_A \]\[ \mathbf v_{cB} = \mathbf v_B+ \boldsymbol\omega_B\times\mathbf r_B \]

A velocidade relativa:

\[ \boxed{ \mathbf v_{rel} = \mathbf v_{cA}-\mathbf v_{cB} } \]

Com normal \(\mathbf n\):

\[ \mathbf v_n = (\mathbf v_{rel}\cdot\mathbf n)\mathbf n \]

e:

\[ \boxed{ \mathbf v_t = \mathbf v_{rel}-\mathbf v_n } \]

`v_t` é uma das variáveis mais importantes de todo o motor.

### Interpretação

Se:

\[ |\mathbf v_t|>0 \]

as superfícies estão deslizando.

Se:

\[ |\mathbf v_t|\approx0 \]

não há deslizamento macroscópico.

Portanto:

```
isSliding = length(relativeTangentialVelocity) > slidingThreshold
```

Para implementação real:

```
Vec3 computeContactVelocity(
    Vec3 linearVelocity,
    Vec3 angularVelocity,
    Vec3 r
) {
    return linearVelocity + cross(angularVelocity, r);
}
```

e:

```
Vec3 relativeVelocity =
    contactVelocityA - contactVelocityB;

Vec3 normalVelocity =
    dot(relativeVelocity, normal) * normal;

Vec3 tangentialVelocity =
    relativeVelocity - normalVelocity;
```

---

# 4. Pure rolling

## **LEI FÍSICA**

Rolamento sem escorregamento significa:

\[ \boxed{ \mathbf v_t=0 } \]

Para uma superfície parada:

\[ \mathbf v + \boldsymbol\omega\times(-R\mathbf n)=0 \]

na direção tangencial.

Reorganizando:

\[ \boxed{ \mathbf v_t = -R(\mathbf n\times\boldsymbol\omega) } \]

ou equivalentemente:

\[ \boxed{ \boldsymbol\omega_{roll} = \frac{\mathbf n\times\mathbf v_t}{R} } \]

Essa última expressão vai ser extremamente útil no seu motor.

### Atenção à terminologia

Há dois conceitos que você pode separar:

```
rollingWithoutSlip:
    tangentialContactVelocity ≈ 0
```

e:

```
pureRollingWithoutSpin:
    tangentialContactVelocity ≈ 0
    AND
    angularVelocityAroundNormal ≈ 0
```

Uma bola pode estar rolando perfeitamente para frente e ainda ter:

\[ \omega_n=\boldsymbol\omega\cdot\mathbf n \]

ou seja, spin vertical.

Johnson chama atenção exatamente para essa distinção entre rolling, sliding e spin. [Cambridge University Press](https://www.cambridge.org/core/books/abs/contact-mechanics/rolling-contact-of-elastic-bodies/91A94D19FC953ED1007B6DD2927E8FE5?utm_source=chatgpt.com)

---

# 5. Deslizamento → rolamento

Aqui está uma das partes mais importantes para o jogo.

Imagine uma bola avançando para a direita mas sem rotação.

Inicialmente:

\[ v>0 \]\[ \omega=0 \]

Então o ponto inferior também está avançando:

\[ u=v-R\omega \]

portanto:

\[ u=v \]

e existe deslizamento.

---

# 6. Modelo escalar 2D da transição

Defina uma velocidade de escorregamento assinada:

\[ \boxed{ u=v-R\omega } \]

com \(\omega\) definido positivo no sentido de rolamento para frente.

## **MODELO DE ATRITO**

Durante sliding:

\[ F_f=-\mu_kN\,\operatorname{sgn}(u) \]

Em plano horizontal:

\[ N=mg \]

portanto:

\[ \boxed{ \dot v = -\mu_k g\,\operatorname{sgn}(u) } \]

O atrito também gera torque:

\[ \tau=RF_f \]

em magnitude.

Logo:

\[ \boxed{ \dot\omega = \frac{\mu_kmgR}{I} \operatorname{sgn}(u) } \]

usando nossa convenção de sinal para \(\omega\).

Portanto o atrito altera **simultaneamente**:

\[ v \]

e:

\[ \omega \]

até:

\[ \boxed{ v-R\omega=0 } \]

Exatamente aí começa rolling without slipping.

---

# 7. Usando \(I=kmR^2\)

Escreva:

\[ I=kmR^2 \]

Então:

\[ \dot\omega = \frac{\mu_k g}{kR}\operatorname{sgn}(u) \]

e:

\[ \dot u = \dot v-R\dot\omega \]

resultando em:

\[ \boxed{ \dot u = -\mu_k g \left(1+\frac1k\right) \operatorname{sgn}(u) } \]

Portanto o tempo até atingir rolling é:

\[ \boxed{ t_{roll} = \frac{|v_0-R\omega_0|} {\mu_k g(1+1/k)} } \]

Essa é uma equação excelente para validar sua simulação.

---

# 8. Velocidade final após slide → roll

No instante em que:

\[ v_f=R\omega_f \]

obtém-se:

\[ \boxed{ v_f= \frac{v_0+kR\omega_0}{1+k} } \]

e:

\[ \boxed{ \omega_f= \frac{v_0+kR\omega_0} {(1+k)R} } \]

---

# 9. Exemplo: esfera maciça

Para esfera homogênea:

\[ I=\frac25mR^2 \]

logo:

\[ k=\frac25 \]

Sem spin inicial:

\[ \omega_0=0 \]

portanto:

\[ v_f= \frac{v_0}{1+2/5} \]\[ \boxed{ v_f=\frac57v_0 } \]

e:

\[ \boxed{ \omega_f=\frac{5v_0}{7R} } \]

Ou seja: parte da energia translacional foi dissipada como calor durante sliding e parte foi transferida para rotação.

---

# 10. Bola sem spin

Inicial:

\[ v_0>0 \]\[ \omega_0=0 \]

portanto:

\[ u_0>0 \]

O atrito:

- reduz \(v\);
- aumenta \(\omega\);
- reduz \(u=v-R\omega\).

Até:

\[ u=0 \]

Visualmente:

```
v ↓
ω ↑
slip ↓
----------------
v = Rω
rolling
```

---

# 11. Topspin

Considere:

\[ R\omega>v \]

A parte inferior da bola está tentando se mover para trás em relação ao chão:

\[ u=v-R\omega<0 \]

Agora o atrito aponta para frente.

Consequência:

```
v ↑
ω ↓
```

até:

\[ v=R\omega \]

Esse é um detalhe muito legal para o seu jogo: **o atrito não necessariamente diminui a velocidade translacional da bola**.

Ele sempre tenta diminuir o movimento relativo do contato.

---

# 12. Backspin

Com backspin:

\[ \omega<0 \]

logo:

\[ v-R\omega \]

fica ainda maior.

O atrito aponta para trás.

Então:

```
v ↓
ω sobe em direção ao sentido de rolamento
```

Se o backspin for suficientemente intenso, a bola pode:

1. avançar;
2. desacelerar;
3. parar;
4. começar a voltar.

Pela expressão anterior, a direção final é determinada por:

\[ v_0+kR\omega_0 \]

Se:

\[ v_0+kR\omega_0<0 \]

o rolling final será para trás.

É o princípio físico por trás de movimentos do tipo "draw" em bilhar.

---

# 13. Sidespin

Aqui precisamos separar dois casos.

## Spin sobre a normal

Em um chão horizontal:

\[ \boldsymbol\omega_{spin} = (\boldsymbol\omega\cdot\mathbf n)\mathbf n \]

Esse spin não produz velocidade de contato no modelo de **ponto ideal** porque:

\[ \boldsymbol\omega_{spin}\times(-R\mathbf n)=0 \]

Portanto Coulomb tangencial sozinho não consegue reduzi-lo.

Precisamos de:

> **torsional friction / spin friction**

MuJoCo modela explicitamente esse grau de liberdade e associa o torque à existência de uma área de contato finita. [GitHub](https://github.com/google-deepmind/mujoco/blob/main/doc/computation/index.rst?utm_source=chatgpt.com)

---

# 14. Componente lateral de \(\omega\)

Uma componente angular paralela ao chão pode, por outro lado, produzir deslizamento lateral porque:

\[ \boldsymbol\omega\times\mathbf r \]

pode ter uma componente dentro do plano.

Por isso você não deve implementar rolling apenas comparando:

```
speed == omega * radius
```

Use:

\[ \boxed{ \mathbf v_{contact,t} } \]

em 3D.

---

# 15. Atrito estático durante rolling

## **LEI FÍSICA**

Atrito estático **não significa que há sempre uma força de atrito**.

Imagine uma bola perfeitamente rígida:

- plano perfeitamente horizontal;
- velocidade constante;
- rolling sem slip;
- nenhuma outra força horizontal.

Então:

\[ F_s=0 \]

é perfeitamente possível.

Já numa rampa, o atrito estático pode ser necessário para produzir a aceleração angular.

OpenStax apresenta exatamente esse caso no rolamento em plano inclinado. [OpenStax](https://openstax.org/books/university-physics-volume-1/pages/11-1-rolling-motion?utm_source=chatgpt.com)

---

# 16. Static friction × dynamic friction × rolling resistance

São três fenômenos diferentes.

### Static friction

Impõe:

\[ \mathbf v_t=0 \]

até o limite:

\[ \boxed{ |F_t|\leq\mu_sN } \]

Não precisa dissipar energia no modelo ideal.

---

### Dynamic friction

Existe quando há sliding:

\[ \boxed{ F_t=\mu_kN } \]

oposto à velocidade relativa.

Dissipa energia.

---

### Rolling resistance

Pode existir mesmo quando:

\[ \mathbf v_t=0 \]

É causada principalmente por fenômenos como:

- deformação;
- histerese;
- micro-slip;
- rugosidade;
- perdas viscoelásticas;
- deformação do substrato.

Johnson e trabalhos de Brilliantov/Pöschel e Persson tratam justamente dessas origens. [Cambridge University Press](https://www.cambridge.org/core/books/abs/contact-mechanics/rolling-contact-of-inelastic-bodies/15CE59A18C70DCC4908CEFCB65AE2F10?utm_source=chatgpt.com)

Portanto:

> **não modele rolling resistance como `dynamicFriction * alguma_coisa`.**

---

# 17. Modelo simples de rolling resistance

## **APROXIMAÇÃO PARA JOGO**

Uma opção muito prática:

\[ \boxed{ F_{rr}=C_{rr}N } \]

onde:

- \(F_{rr}\): N;
- \(N\): N;
- \(C_{rr}\): adimensional.

Essa força representa uma força equivalente que retira energia do rolling.

Uma formulação equivalente em torque:

\[ \boxed{ \tau_{rr}=C_{rr}NR } \]

com:

\[ [\tau]=N\,m \]

---

# 18. Duas convenções diferentes

Aqui existe uma armadilha importante.

Algumas fontes usam um coeficiente **adimensional**:

\[ C_{rr} \]

com:

\[ F_{rr}=C_{rr}N \]

Outras usam um coeficiente com dimensão de comprimento:

\[ b_{rr}\quad[m] \]

com:

\[ \boxed{ \tau_{rr}=Nb_{rr} } \]

e consequentemente:

\[ F_{rr}=\frac{Nb_{rr}}R \]

As duas convenções relacionam-se por:

\[ \boxed{ b_{rr}=C_{rr}R } \]

Modelos e experimentos de rolling resistance frequentemente expressam diretamente um momento resistente proporcional à força normal; trabalhos experimentais também mostram que a dependência com \(N\) pode deixar de ser perfeitamente linear. [PubMed Central (PMC)](https://pmc.ncbi.nlm.nih.gov/articles/PMC8999603/?utm_source=chatgpt.com)

Curiosamente, MuJoCo usa coeficientes de rolling e torsional friction **com unidade de comprimento**. [GitHub](https://github.com/google-deepmind/mujoco/blob/main/doc/computation/index.rst?utm_source=chatgpt.com)

---

# 19. Origem física da rolling resistance

Em materiais deformáveis, a distribuição de pressão do contato não fica perfeitamente simétrica.

A força normal resultante pode ficar ligeiramente deslocada em relação à vertical passando pelo centro.

Isso cria um torque contrário ao rolling.

É por isso que:

```
bola perfeitamente rígida
+
superfície perfeitamente rígida
+
pure rolling
```

idealmente poderia rolar indefinidamente.

Mas uma bola real não faz isso.

Brilliantov & Pöschel derivaram rolling friction de uma esfera viscoelástica a partir das propriedades elásticas e viscosas do material. [arXiv](https://arxiv.org/abs/cond-mat/9802007?utm_source=chatgpt.com)

---

# 20. Dependência da velocidade

Rolling resistance real não precisa ser constante.

Para materiais viscoelásticos:

\[ C_{rr}=C_{rr}(v) \]

pode ocorrer.

Resultados teóricos e numéricos mostram dependência da velocidade, carga e propriedades viscoelásticas. [ScienceDirect](https://www.sciencedirect.com/science/article/pii/S0032591010006182?utm_source=chatgpt.com)

## **APROXIMAÇÃO PARA JOGO**

Uma função simples:

\[ \boxed{ C_{rr}(v)=C_0+C_1|v| } \]

ou:

\[ C_{rr}(v)=C_0+C_1|v|+C_2v^2 \]

Mas eu só usaria isso em superfícies onde faça diferença.

Para a maioria:

```
Crr constante
```

é suficiente.

---

# 21. Como não inverter a bola artificialmente

Este problema aparece muito em motores caseiros.

Não faça simplesmente:

```
velocity -= resistance * dt;
```

porque eventualmente:

```
+0.001
→
-0.003
```

e a bola começa a voltar.

Faça:

```
float dv = rollingAcceleration * dt;

dv = min(dv, speed);

speed -= dv;
```

ou matematicamente:

\[ \boxed{ \Delta v= \min(a_{rr}\Delta t,\ |v|) } \]

Assim:

\[ v\rightarrow0 \]

mas nunca atravessa zero somente por causa da resistência.

---

# 22. Rolling resistance consistente com rotação

Uma bola em pure rolling possui energia:

\[ E= \frac12mv^2+ \frac12I\omega^2 \]

e:

\[ \omega=\frac vR \]

portanto:

\[ E= \frac12 \left( m+\frac I{R^2} \right)v^2 \]

Defina:

\[ \boxed{ m_{roll,eff} = m+\frac I{R^2} } \]

Então uma resistência equivalente:

\[ F_{rr} \]

produz:

\[ \boxed{ a_{rr} = \frac{F_{rr}} {m+I/R^2} } \]

Se:

\[ I=kmR^2 \]

temos:

\[ \boxed{ a_{rr} = \frac{C_{rr}N} {m(1+k)} } \]

Em plano horizontal:

\[ N=mg \]

logo:

\[ \boxed{ a_{rr} = \frac{C_{rr}g} {1+k} } \]

Isso é melhor do que diminuir `linearVelocity` e `angularVelocity` independentemente.

---

# 23. Como atualizar \(v\) e \(\omega\)

## **APROXIMAÇÃO PARA JOGO**

Depois que a bola já está identificada como rolling:

```
direction = normalize(tangentialCenterVelocity);

dv = min(speed, rollingAcceleration * dt);

newSpeed = speed - dv;

linearVelocity =
    direction * newSpeed;
```

Depois restaure a condição de rolling:

\[ \boxed{ \boldsymbol\omega_{roll} = \frac{\mathbf n\times\mathbf v}{R} } \]

Preserve separadamente o spin normal:

\[ \omega_n= \boldsymbol\omega\cdot\mathbf n \]

Então:

```
omegaSpin = dot(angularVelocity, normal) * normal;

omegaRoll =
    cross(normal, tangentialVelocity) / radius;

angularVelocity =
    omegaRoll + omegaSpin;
```

Essa é uma aproximação excelente para bolas esféricas homogêneas.

---

# 24. Método ainda mais físico

Se o seu solver de contatos já é bom:

1. aplique um torque de rolling resistance;
2. deixe o atrito estático do solver manter `v = ωR`.

Por exemplo:

\[ \boxed{ \boldsymbol\tau_{rr} = -\tau_{max} \frac{\boldsymbol\omega_{roll}} {|\boldsymbol\omega_{roll}|} } \]

onde:

\[ \tau_{max}=C_{rr}NR \]

Então o solver gera automaticamente a força tangencial necessária para manter rolling.

Esse modelo é mais genérico para tensor de inércia completo.

---

# 25. Spin friction / torsional friction

Defina:

\[ \omega_n= \boldsymbol\omega\cdot\mathbf n \]

Esse é o spin em torno da normal.

Uma aproximação:

\[ \boxed{ \tau_{spin,max}=b_{spin}N } \]

onde:

\[ [b_{spin}]=m \]

Assim:

\[ [\tau]=Nm \]

A direção:

\[ \boxed{ \boldsymbol\tau_{spin} = -\tau_{spin,max} \operatorname{sgn}(\omega_n)\mathbf n } \]

MuJoCo usa exatamente a ideia de um coeficiente torsional com dimensão de comprimento associado ao tamanho efetivo da área de contato. [MuJoCo Docs](https://mujoco.readthedocs.io/en/stable/computation/?utm_source=chatgpt.com)

---

# 26. Não inverter o spin

Mesmo problema da velocidade linear.

Calcule:

\[ \Delta L=\tau\,\Delta t \]

mas limite o impulso angular ao necessário para zerar o spin.

Para inércia escalar:

\[ \Delta\omega = \frac{\tau\Delta t}{I} \]

então:

\[ \boxed{ |\Delta\omega| \leq|\omega_n| } \]

---

# 27. Implementação genérica do torsional friction

Com tensor completo:

\[ \mathbf I^{-1} \]

Defina:

\[ k_n= \mathbf n^T\mathbf I^{-1}\mathbf n \]

O impulso angular necessário para zerar o spin é:

\[ \boxed{ \lambda_{req} = -\frac{\omega_n}{k_n} } \]

O limite:

\[ |\lambda| \leq b_{spin}N\Delta t \]

Então:

\[ \boxed{ \Delta\boldsymbol\omega = \mathbf I^{-1} (\lambda\mathbf n) } \]

Isso funciona muito bem numericamente.

---

# 28. Superfícies

A superfície não deve apenas ter um:

```
friction = 0.5
```

Sugiro:

```
interface SurfacePhysics {
    staticFriction: number;
    dynamicFriction: number;

    rollingResistance: number;

    torsionalFriction: number;

    compliance: number;

    anisotropy?: Vec2;

    terrainType?: SurfaceType;
}
```

---

# 29. Madeira

Tende a apresentar:

- baixa/moderada compliance;
- rolling resistance relativamente pequena em bola dura;
- friction dependente do acabamento;
- possível direção preferencial do piso;
- comportamento bem diferente molhado/encerado/oleado.

Para quadras e pistas esportivas, não trate toda madeira como igual.

---

# 30. Concreto

Em geral:

- alta rigidez;
- baixa compliance;
- rugosidade potencialmente elevada;
- sliding friction relativamente forte dependendo da bola;
- rolling resistance de bolas duras relativamente pequena, mas rugosidade produz vibração/perdas.

---

# 31. Metal

Metal duro + bola dura:

- compliance muito baixa;
- rolling resistance potencialmente muito pequena;
- sliding friction depende fortemente de acabamento, oxidação etc.;
- excelente caso onde rolling resistance não deve ser derivada simplesmente de `dynamicFriction`.

---

# 32. Borracha

Pode ter:

- alta aderência;
- maior compliance;
- elevada histerese;
- rolling resistance maior;
- torsional friction maior.

É justamente o tipo de sistema onde a dissipação viscoelástica pode dominar. [PubMed](https://pubmed.ncbi.nlm.nih.gov/21107881/?utm_source=chatgpt.com)

---

# 33. Piso esportivo

Pode ter várias camadas:

```
coating
PU/PVC/borracha
madeira
underlayment
estrutura
```

Portanto:

> propriedade superficial e resposta do piso composto não são necessariamente a mesma coisa.

Para o jogo você pode condensar isso em:

```
friction
compliance
rollingResistance
```

---

# 34. Grama

Sugiro tratar como:

- grande rolling resistance;
- compliance;
- irregularidade;
- anisotropia;
- pequena variação aleatória da normal.

Uma bola não precisa afundar explicitamente para parecer que está na grama.

Você pode representar boa parte do comportamento apenas aumentando:

```
rollingResistance
compliance
```

e adicionando pequenas perturbações da normal.

---

# 35. Terra

Precisa de valores maiores para:

- rollingResistance;
- compliance;
- sliding friction.

Além de dependência opcional de umidade.

---

# 36. Areia

Areia merece uma categoria especial.

Em meios granulares, a resistência decorre da movimentação/plasticidade dos grãos e pode ser muito maior que rolling resistance de uma superfície sólida. Experimentos encontraram componentes importantes quase independentes da velocidade, acompanhadas por componentes dependentes dela. [PubMed Central (PMC)](https://pmc.ncbi.nlm.nih.gov/articles/PMC5719625/?utm_source=chatgpt.com)

## **APROXIMAÇÃO PARA JOGO**

Em vez de DEM:

```
high rollingResistance
+
high compliance
+
extra longitudinal resistance
+
optional sinkDepth
```

já dará um resultado convincente.

---

# 37. Superfície oleada

Óleo modifica principalmente:

```
staticFriction
dynamicFriction
torsionalFriction
```

e pode introduzir dependência de velocidade.

No boliche isso é crítico: a região com óleo mantém a bola em sliding por mais tempo; quando a tração aumenta, ela começa a migrar para rolling. Simulações modernas de boliche reproduzem explicitamente essas fases. [AIP Publishing](https://pubs.aip.org/aip/adv/article/15/4/045222/3344017/Using-physics-simulations-to-find-targeting?utm_source=chatgpt.com)

Contato lubrificado também pode apresentar rolling e sliding friction fisicamente distintos. [Sage Journals](https://journals.sagepub.com/doi/10.1243/13506501JET90?utm_source=chatgpt.com)

---

# 38. O que pertence à bola?

## **PARÂMETRO DA BOLA**

```
mass
radius

centerOfMassOffset

inertiaTensor

coverCompliance

surfaceRoughness

rollingLossFactor      // opcional
torsionalLossFactor    // opcional
```

E propriedades usadas para gerar pares:

```
frictionClass
coverMaterial
```

---

# 39. O que pertence à superfície?

## **PARÂMETRO DA SUPERFÍCIE**

```
surfaceFrictionClass

roughness

compliance

rollingLossFactor

torsionalLossFactor

anisotropy

terrainDeformation
```

---

# 40. O que na verdade pertence ao PAR bola-superfície?

Fisicamente, coeficiente de atrito não é uma propriedade pura de um único corpo.

É uma propriedade do par:

```
borracha + madeira
borracha + concreto
plástico + madeira
uretano + óleo + pista
```

Por isso eu criaria:

```
interface ContactMaterialPair {
    staticFriction: number;
    dynamicFriction: number;

    rollingResistance: number;

    torsionalFriction: number;

    compliance: number;
}
```

---

# 41. Como combinar materiais

Não existe uma lei física universal dizendo:

\[ \mu_{pair}=\frac{\mu_A+\mu_B}{2} \]

PhysX inclusive documenta que não existe uma combinação física inerente e fornece modos:

- average;
- minimum;
- multiply;
- maximum. [GitHub](https://github.com/NVIDIAGameWorks/PhysX/blob/4.1/physx/include/PxMaterial.h?utm_source=chatgpt.com)

MuJoCo adota outra estratégia: prioridade de material ou máximo dos coeficientes. [MuJoCo Docs](https://mujoco.readthedocs.io/en/stable/modeling.html?highlight=urdf&utm_source=chatgpt.com)

## Minha sugestão

Primeiro:

```
pair override
```

Exemplo:

```
"basketball-rubber-floor":
    μs = ...
    μd = ...
```

Se não existir:

```
fallback combine rule
```

como média ou média geométrica.

Mas marque isso como:

> **APROXIMAÇÃO PARA JOGO**, não lei física.

---

# 42. Compliance

Se você estiver usando uma compliance linear simplificada:

\[ \delta=\delta_A+\delta_B \]

então:

\[ \boxed{ c_{eff}=c_A+c_B } \]

Se armazenar rigidez:

\[ \boxed{ \frac1{k_{eff}} = \frac1{k_A} + \frac1{k_B} } \]

Para contato Hertziano real existe a formulação através do módulo efetivo, mas isso pertence mais ao seu módulo de contato deformável do que ao sistema de rolling.

---

# 43. Plano inclinado

Agora vem uma validação importante do motor.

Para uma esfera descendo uma rampa:

Componente da gravidade paralela:

\[ \boxed{ F_g=mg\sin\theta } \]

Normal:

\[ \boxed{ N=mg\cos\theta } \]

Para rolling sem slip:

\[ mg\sin\theta-f=ma \]

e:

\[ fR=I\alpha \]

com:

\[ a=\alpha R \]

Então:

\[ \boxed{ a= \frac{mg\sin\theta} {m+I/R^2} } \]

ou:

\[ \boxed{ a= \frac{g\sin\theta} {1+I/(mR^2)} } \]

Essa é exatamente a relação clássica usada para comparar corpos com diferentes momentos de inércia. [OpenStax](https://openstax.org/books/university-physics-volume-1/pages/11-1-rolling-motion?utm_source=chatgpt.com)

---

# 44. Usando \(I=kmR^2\)

\[ \boxed{ a= \frac{g\sin\theta}{1+k} } \]

Portanto diferentes bolas descem a mesma rampa com acelerações diferentes se a distribuição de massa for diferente.

Por exemplo:

### esfera maciça

\[ k=\frac25 \]\[ \boxed{ a=\frac57g\sin\theta } \]

### casca esférica fina

\[ k=\frac23 \]\[ \boxed{ a=\frac35g\sin\theta } \]

A esfera com menor momento de inércia relativo acelera mais.

---

# 45. Atrito exigido na rampa

A força necessária para manter rolling é:

\[ \boxed{ f_s= \frac{k}{1+k}mg\sin\theta } \]

O rolling sem slip só é possível se:

\[ f_s\leq\mu_sN \]

Portanto:

\[ \boxed{ \mu_s \geq \frac{k}{1+k}\tan\theta } \]

Se isso falhar:

```
rolling constraint quebra
→
sliding
```

É exatamente a transição que seu solver deve permitir.

---

# 46. Bola não homogênea

Agora entramos no caso da bola de boliche.

Uma esfera geométrica não precisa ser uma esfera dinamicamente simétrica.

Ela pode ter:

```
Ixx != Iyy != Izz
```

e:

```
centerOfMass != geometricCenter
```

Bolas de boliche reais são um ótimo exemplo: trabalhos clássicos mostram que posição do centro de massa, condição da pista e componentes da velocidade angular influenciam significativamente o movimento e o hook. [EurekaMag](https://eurekamag.com/research/086/183/086183965.php?utm_source=chatgpt.com)

---

# 47. Centro de massa deslocado

Se:

\[ \mathbf d_{COM}\neq0 \]

o vetor até o contato deixa de ser simplesmente:

\[ -R\mathbf n \]

quando medido a partir do COM.

Você precisa usar:

\[ \boxed{ \mathbf r= \mathbf p_{contact}-\mathbf p_{COM} } \]

Consequentemente:

\[ \boldsymbol\tau = \mathbf r\times\mathbf F \]

muda continuamente conforme a orientação da bola muda.

Um COM excêntrico pode provocar modulação da velocidade e comportamento de rolling bem diferente de uma esfera homogênea. [ScienceDirect](https://www.sciencedirect.com/science/article/pii/S0141635911000389?utm_source=chatgpt.com)

---

# 48. Inércia escalar ou tensor?

## Pode usar inércia escalar se:

```
COM ≈ centro geométrico

Ixx ≈ Iyy ≈ Izz

bola efetivamente isotrópica
```

Então:

\[ \boxed{ \mathbf I=I\mathbf 1 } \]

e:

\[ \boldsymbol\alpha = \frac{\boldsymbol\tau}{I} \]

Serve muito bem para:

- futebol;
- basquete;
- vôlei;
- tênis;
- ping-pong;
- baseball aproximada;
- softball;
- Super Ball.

---

# 49. Use tensor completo quando

```
Ixx != Iyy
Iyy != Izz

COM deslocado

núcleo assimétrico

orientação do corpo deve afetar dinâmica
```

Exemplo perfeito:

```
bowling ball
```

Então:

\[ \boxed{ \mathbf I_{world} = \mathbf R\, \mathbf I_{body}\, \mathbf R^T } \]

e:

\[ \boxed{ \dot{\boldsymbol\omega} = \mathbf I^{-1} \left[ \boldsymbol\tau - \boldsymbol\omega\times (\mathbf I\boldsymbol\omega) \right] } \]

Não use apenas:

\[ \alpha=\tau/I \]

nesse caso.

---

# 50. Rolling resistance com tensor completo

Para uma bola rolando na direção:

\[ \hat{\mathbf v} \]

o eixo aproximado de rolling é:

\[ \boxed{ \mathbf a= \mathbf n\times\hat{\mathbf v} } \]

O momento efetivo ao redor desse eixo pode ser aproximado por:

\[ \boxed{ I_{eff} = \mathbf a^T \mathbf I_{world} \mathbf a } \]

Então, para a versão simplificada:

\[ m_{eff} = m+\frac{I_{eff}}{R^2} \]

Isso já permite que uma bola de boliche se comporte diferentemente dependendo da orientação de seus eixos principais.

---

# 51. Implementação por impulso para sliding

Essa é provavelmente a solução que eu adotaria no seu motor.

Considere a direção do sliding:

\[ \mathbf t= \frac{\mathbf v_t} {|\mathbf v_t|} \]

Para corpo A:

\[ \mathbf q_A= \mathbf r_A\times\mathbf t \]

e equivalente para B.

A massa efetiva tangencial é:

\[ \boxed{ K_t= m_A^{-1} + m_B^{-1} + \mathbf q_A^T\mathbf I_A^{-1}\mathbf q_A + \mathbf q_B^T\mathbf I_B^{-1}\mathbf q_B } \]

O impulso necessário para zerar o sliding:

\[ \boxed{ j_{cancel} = -\frac{\mathbf v_{rel}\cdot\mathbf t} {K_t} } \]

---

# 52. Limite de Coulomb

Durante o timestep:

\[ \boxed{ |j_t|\leq\mu J_n } \]

onde:

\[ J_n \]

é o impulso normal.

Se o impulso necessário é menor que o permitido:

```
slip → stick
```

Caso contrário:

```
continua sliding
```

Por exemplo:

```
float jCancel =
    -dot(relativeVelocity, tangent)
    / tangentEffectiveMass;

float jMax =
    dynamicFriction * normalImpulse;

float jt =
    clamp(jCancel, -jMax, jMax);
```

Depois:

```
Vec3 impulse = jt * tangent;

applyImpulse(ballA,  impulse, rA);
applyImpulse(ballB, -impulse, rB);
```

Isso atualiza automaticamente:

```
linear velocity
+
angular velocity
```

porque:

\[ \Delta\mathbf v= \frac{\mathbf J}{m} \]

e:

\[ \boxed{ \Delta\boldsymbol\omega = \mathbf I^{-1} (\mathbf r\times\mathbf J) } \]

Stewart & Trinkle é uma das referências clássicas para time stepping envolvendo corpos rígidos, impacto inelástico e atrito de Coulomb. [Wiley Online Library](https://onlinelibrary.wiley.com/doi/10.1002/%28SICI%291097-0207%2819960815%2939%3A15%3C2673%3A%3AAID-NME972%3E3.0.CO%3B2-I?utm_source=chatgpt.com)

---

# 53. Detectando slide → roll sem overshoot

Um erro comum:

```
u = +0.002
friction step
u = -0.003
friction step
u = +0.002
...
```

Isso produz jitter.

Faça:

```
if (abs(jCancel) <= dynamicFriction * normalImpulse) {
    // podemos chegar exatamente a zero neste step
    jt = jCancel;
    state = Rolling;
}
else {
    jt = -sign(slidingSpeed)
       * dynamicFriction
       * normalImpulse;
}
```

Depois, nos frames seguintes, use o limite de atrito estático para **manter**:

\[ \mathbf v_t=0 \]

---

# 54. Rolling threshold

## **APROXIMAÇÃO PARA JOGO**

Nunca faça:

```
if (vContact == Vec3(0))
```

Use:

```
bool isPureRolling(Contact c) {
    return length(c.relativeTangentialVelocity)
           < rollingVelocityThreshold;
}
```

Por exemplo, pense em algo da ordem de:

```
centímetros por segundo
```

e calibre visualmente.

Não é uma constante física universal.

---

# 55. Repouso e sleeping

Motores reais explicitamente têm mecanismos de sleeping.

PhysX usa um limite baseado em energia cinética normalizada pela massa e um contador de tempo; quando dormindo, velocidade linear e angular ficam zeradas. [NVIDIA Omniverse](https://nvidia-omniverse.github.io/PhysX/physx/5.5.1/docs/RigidBodyDynamics.html?utm_source=chatgpt.com)

Bullet armazena separadamente:

```
linearSleepingThreshold
angularSleepingThreshold
```

e também possui damping adicional voltado para eliminar jitter residual. [GitHub](https://github.com/bulletphysics/bullet3/blob/master/src/BulletDynamics/Dynamics/btRigidBody.h?utm_source=chatgpt.com)

---

# 56. Métrica melhor para bolas

Em vez de comparar só:

\[ |\omega| \]

use também a velocidade superficial equivalente:

\[ \boxed{ v_{\omega}=R|\omega| } \]

Assim uma bola de ping-pong e uma bola de boliche podem usar thresholds em unidades comparáveis.

Sugestão:

```
linearSpeed
surfaceAngularSpeed = R * |ω|
contactSlipSpeed
```

---

# 57. Estado candidato a sleep

## **APROXIMAÇÃO PARA JOGO**

Algo como:

```
candidate =
    hasStableContact &&
    linearSpeed < linearSleepThreshold &&
    radius * angularSpeed < surfaceSleepThreshold &&
    contactSlipSpeed < slipSleepThreshold &&
    abs(normalVelocity) < normalSleepThreshold;
```

Se permanecer assim por:

```
sleepTime
```

então:

```
linearVelocity = 0;
angularVelocity = 0;
sleeping = true;
```

---

# 58. Use tempo, não um único frame

Por exemplo:

```
if (candidate) {
    sleepTimer += dt;
} else {
    sleepTimer = 0;
}

if (sleepTimer >= minimumSleepTime) {
    sleep();
}
```

Isso evita:

```
rolando
↓
um frame lento
↓
sleep instantâneo
```

---

# 59. Histerese no sleep

Use limites diferentes para dormir e acordar.

Exemplo conceitual:

```
sleep abaixo de V1
wake acima de V2
```

com:

\[ V_2>V_1 \]

Assim o objeto não fica:

```
sleep
wake
sleep
wake
```

perto do threshold.

---

# 60. Não durma uma bola que deveria descer uma rampa

Antes de sleep, verifique também:

```
external force
external torque
gravity along surface
contact stability
```

Se:

\[ mg\sin\theta \]

for suficiente para vencer os mecanismos que a segurariam, a bola deve continuar acordada.

Ou use uma condição genérica:

```
predictedAcceleration < sleepAccelerationThreshold
```

---

# 61. Fluxo completo depois de uma colisão

O seu motor pode trabalhar assim:

```
IMPACTO
   ↓
solver normal
   ↓
v' e ω'
   ↓
velocidade relativa tangencial
   ↓
SLIDING?
   ├── sim → kinetic friction
   │          ↓
   │       altera v
   │          +
   │       altera ω
   │          ↓
   │       slip diminui
   │
   └── não
          ↓
      STATIC CONTACT
          ↓
      rolling without slip
          ↓
      rolling resistance
          +
      torsional friction
          ↓
      velocidades pequenas
          ↓
        SLEEP
```

---

# 62. Colisão oblíqua

Você não precisa modificar o solver normal.

Suponha que a colisão anterior produziu:

```
linearVelocity
angularVelocity
contactPoint
contactNormal
```

O resultado pode sair com:

\[ \mathbf v_t\neq0 \]

e:

\[ \boldsymbol\omega\neq0 \]

Isso significa que a bola atingiu o chão com:

```
translation
+
spin
+
sliding
```

Nos frames seguintes o módulo de contato resolve:

```
sliding
→
rolling
```

---

# 63. Muito importante: não aplique rolling resistance no impacto

Rolling resistance é principalmente um fenômeno de **contato persistente**.

Não faça:

```
N = peakImpactForce
Frr = Crr * N
```

durante um impacto rápido.

Você pode gerar uma resistência gigantesca e absurda.

Use rolling resistance quando:

```
persistentContact == true
normalVelocity ≈ 0
```

e use:

```
normalForce
```

ou o impulso normal de suporte do timestep:

\[ N\approx\frac{J_n}{\Delta t} \]

Depois que a fase impulsiva do impacto terminou.

---

# 64. Modelo mínimo de dados

Eu faria aproximadamente isto:

```
interface BallRigidBody {
    position: Vec3;

    linearVelocity: Vec3;
    angularVelocity: Vec3;

    orientation: Quaternion;

    mass: number;
    inverseMass: number;

    radius: number;

    centerOfMassOffset: Vec3;

    inertiaBody: Mat3;
    inertiaWorld: Mat3;
    inverseInertiaWorld: Mat3;
}
```

Contato:

```
interface BallContact {
    contactPoint: Vec3;
    contactNormal: Vec3;

    normalForce: number;
    normalImpulse: number;

    relativeVelocity: Vec3;
    relativeTangentialVelocity: Vec3;

    persistent: boolean;
    contactTime: number;
}
```

Material:

```
interface ContactPhysics {
    staticFriction: number;
    dynamicFriction: number;

    rollingResistance: number; // Crr

    torsionalFriction: number; // b_spin [m]

    compliance: number;
}
```

---

# 65. `computeContactVelocity()`

```
Vec3 computeContactVelocity(
    Vec3 linearVelocity,
    Vec3 angularVelocity,
    Vec3 centerOfMass,
    Vec3 contactPoint
) {
    Vec3 r =
        contactPoint - centerOfMass;

    return linearVelocity
         + cross(angularVelocity, r);
}
```

---

# 66. `computeRelativeTangentialVelocity()`

```
Vec3 computeRelativeTangentialVelocity(
    Vec3 contactVelocityA,
    Vec3 contactVelocityB,
    Vec3 normal
) {
    Vec3 relative =
        contactVelocityA
      - contactVelocityB;

    Vec3 normalPart =
        dot(relative, normal) * normal;

    return relative - normalPart;
}
```

---

# 67. `isSliding()`

```
bool isSliding(
    Vec3 relativeTangentialVelocity
) {
    return length(relativeTangentialVelocity)
           > slidingThreshold;
}
```

---

# 68. `isPureRolling()`

```
bool isPureRolling(Contact c) {
    return c.persistent
        && length(
             c.relativeTangentialVelocity
           ) < rollingThreshold;
}
```

Se quiser pure rolling **sem spin**:

```
bool isStrictPureRolling(
    Contact c,
    Vec3 omega
) {
    float spin =
        dot(omega, c.normal);

    return isPureRolling(c)
        && abs(spin) < spinThreshold;
}
```

---

# 69. `applySlidingFriction()`

Forma conceitual:

```
void applySlidingFriction(
    Ball& ball,
    Contact& c,
    float dt
) {
    Vec3 vt =
        c.relativeTangentialVelocity;

    float slip =
        length(vt);

    if (slip <= rollingThreshold)
        return;

    Vec3 t = vt / slip;

    Vec3 r =
        c.contactPoint
      - ball.centerOfMass();

    Vec3 q =
        cross(r, t);

    float invEffectiveMass =
        ball.inverseMass
      + dot(
          q,
          ball.inverseInertiaWorld * q
        );

    float jCancel =
        -dot(vt, t)
        / invEffectiveMass;

    float jLimit =
        c.dynamicFriction
      * c.normalImpulse;

    float j =
        clamp(
            jCancel,
            -jLimit,
            jLimit
        );

    Vec3 impulse = j * t;

    ball.linearVelocity +=
        impulse * ball.inverseMass;

    ball.angularVelocity +=
        ball.inverseInertiaWorld
        * cross(r, impulse);
}
```

Para bola contra outro corpo dinâmico, inclua também os termos de B.

---

# 70. `applyFrictionTorque()`

O torque devido à força tangencial já aparece automaticamente se você aplicar o impulso no ponto:

\[ \boxed{ \mathbf J_\tau= \mathbf r\times\mathbf J_t } \]

Portanto não aplique novamente:

```
friction impulse
+
manual friction torque
```

ou você contará a mesma física duas vezes.

---

# 71. `applyRollingResistance()`

Versão indie simples:

```
void applyRollingResistance(
    Ball& ball,
    Contact& c,
    float dt
) {
    if (!isPureRolling(c))
        return;

    Vec3 n = c.normal;

    Vec3 v =
        projectOnPlane(
            ball.linearVelocity,
            n
        );

    float speed = length(v);

    if (speed <= 0)
        return;

    Vec3 dir = v / speed;

    Vec3 rollAxis =
        normalize(cross(n, dir));

    float Ieff =
        dot(
            rollAxis,
            ball.inertiaWorld
            * rollAxis
        );

    float meff =
        ball.mass
        + Ieff
          / (ball.radius * ball.radius);

    float Frr =
        c.rollingResistance
        * c.normalForce;

    float arr =
        Frr / meff;

    float dv =
        min(speed, arr * dt);

    float newSpeed =
        speed - dv;

    Vec3 newV =
        dir * newSpeed;

    float spin =
        dot(
            ball.angularVelocity,
            n
        );

    Vec3 omegaRoll =
        cross(n, newV)
        / ball.radius;

    ball.linearVelocity =
        newV;

    ball.angularVelocity =
        omegaRoll
        + spin * n;
}
```

Essa versão assume superfície parada e persistent contact.

---

# 72. `applyTorsionalFriction()`

```
void applyTorsionalFriction(
    Ball& ball,
    Contact& c,
    float dt
) {
    Vec3 n = c.normal;

    float spin =
        dot(
            ball.angularVelocity,
            n
        );

    if (abs(spin) < spinThreshold)
        return;

    float angularInvMass =
        dot(
            n,
            ball.inverseInertiaWorld * n
        );

    float impulseToStop =
        -spin / angularInvMass;

    float maxTorque =
        c.torsionalFriction
        * c.normalForce;

    float maxAngularImpulse =
        maxTorque * dt;

    float angularImpulse =
        clamp(
            impulseToStop,
            -maxAngularImpulse,
             maxAngularImpulse
        );

    ball.angularVelocity +=
        ball.inverseInertiaWorld
        * (angularImpulse * n);
}
```

Observe que ele para em zero sem inverter.

---

# 73. `updateSlideToRollTransition()`

```
void updateSlideToRollTransition(
    Ball& ball,
    Contact& contact,
    float dt
) {
    updateContactVelocities(
        ball,
        contact
    );

    if (
        length(
            contact.relativeTangentialVelocity
        ) > rollingThreshold
    ) {
        applySlidingFriction(
            ball,
            contact,
            dt
        );
    }

    updateContactVelocities(
        ball,
        contact
    );

    if (isPureRolling(contact)) {
        applyRollingResistance(
            ball,
            contact,
            dt
        );
    }

    applyTorsionalFriction(
        ball,
        contact,
        dt
    );
}
```

---

# 74. `checkSleepState()`

```
void checkSleepState(
    Ball& ball,
    Contact& c,
    float dt
) {
    float linear =
        length(ball.linearVelocity);

    float angularSurfaceSpeed =
        ball.radius
        * length(ball.angularVelocity);

    float slip =
        length(
            c.relativeTangentialVelocity
        );

    bool slow =
        linear < linearSleepThreshold
        &&
        angularSurfaceSpeed
            < angularSleepThreshold
        &&
        slip < slipSleepThreshold;

    bool stable =
        c.persistent
        &&
        predictedAcceleration
            < accelerationSleepThreshold;

    if (slow && stable) {
        ball.sleepTimer += dt;
    }
    else {
        ball.sleepTimer = 0;
    }

    if (
        ball.sleepTimer
        >= minimumSleepTime
    ) {
        ball.linearVelocity = Vec3(0);
        ball.angularVelocity = Vec3(0);

        ball.sleeping = true;
    }
}
```

---

# 75. Estado que eu usaria

Você poderia até representar explicitamente:

```
enum ContactMotionState {
    Airborne,
    Impacting,
    Sliding,
    Rolling,
    SpinningRolling,
    Resting
}
```

Por exemplo:

```
Airborne
   ↓
Impacting
   ↓
Sliding
   ↓
Rolling
   ↓
Resting
```

ou:

```
Sliding
   ↓
SpinningRolling
   ↓
Rolling
```

Isso facilita debug absurdamente.

---

# 76. Debug visual que vale muito a pena

Mostre em debug:

```
verde  = pure rolling
vermelho = sliding
azul = spin normal
cinza = sleeping
```

E desenhe:

```
contact normal
linear velocity
angular velocity axis
relativeTangentialVelocity
friction impulse
rolling resistance
```

Quando uma bola estiver se comportando errado, você vai descobrir em segundos se o problema é:

```
μ
I
R
ω
contact normal
slip
rolling resistance
```

---

# 77. Como os motores de referência fazem

### MuJoCo

O contato pode ter até cinco componentes de atrito:

```
tangent 1
tangent 2
torsional
rolling 1
rolling 2
```

E `condim = 6` permite resistência a todos esses movimentos relativos. Rolling friction é explicitamente usado para impedir uma esfera de continuar rolando indefinidamente. [GitHub](https://github.com/google-deepmind/mujoco/blob/main/doc/computation/index.rst?utm_source=chatgpt.com)

### ODE

Expõe:

```
mu
mu2
rho
rho2
rhoN
```

onde:

- `mu/mu2`: sliding;
- `rho/rho2`: rolling;
- `rhoN`: rotação em torno da normal. [Ode](https://www.ode.org/wiki/index.php?title=Manual&utm_source=chatgpt.com)

### Bullet

`btRigidBody` possui:

```
m_friction
m_rollingFriction
m_spinningFriction
```

e o próprio código comenta que rolling friction serve para impedir formas arredondadas de rolarem para sempre; `spinningFriction` atua como atrito torsional ao redor da normal. [GitHub](https://github.com/bulletphysics/bullet3/blob/master/src/BulletDynamics/Dynamics/btRigidBody.h?utm_source=chatgpt.com)

O solver do Bullet cria inclusive constraints específicas para spinning e rolling friction. [GitHub](https://github.com/bulletphysics/bullet3/blob/master/src/BulletDynamics/ConstraintSolver/btSequentialImpulseConstraintSolverMt.cpp?utm_source=chatgpt.com)

Isso confirma que a separação que estamos fazendo é uma arquitetura muito boa para o seu caso.

---

# 78. Modelo final recomendado para todas as `BallPhysics`

Eu fecharia o motor geral com estas variáveis:

```
// rigid body
position
orientation

linearVelocity
angularVelocity

mass
inverseMass

radius

centerOfMassOffset

inertiaTensorBody
inertiaTensorWorld
inverseInertiaTensorWorld

// contact
contactPoint
contactNormal

relativeContactVelocity
relativeTangentialVelocity

normalImpulse
normalForce

// material pair
staticFriction
dynamicFriction

rollingResistance
torsionalFriction

compliance

// numerical
slidingThreshold
rollingThreshold

linearSleepThreshold
angularSleepThreshold
sleepTime
```

---

# 79. Funções mínimas

```
computeContactVelocity()

computeRelativeContactVelocity()

computeRelativeTangentialVelocity()

isSliding()

applySlidingFriction()

applyStaticFrictionConstraint()

applyFrictionTorque()

isPureRolling()

applyRollingResistance()

applyTorsionalFriction()

updateSlideToRollTransition()

checkSleepState()
```

Para bolas não homogêneas:

```
updateWorldInertiaTensor()
```

também é obrigatória.

---

# 80. Separação final das responsabilidades

## **LEI FÍSICA**

```
v_contact = v_cm + ω × r

v_relative =
    v_contactA - v_contactB

v_t =
    v_relative
    - dot(v_relative,n)n

rolling without slip:
v_t = 0

F = ma

τ = r × F

L = Iω

ωdot =
I^-1(τ - ω × Iω)

incline:
a =
g sinθ /
(1 + I/(mR²))
```

---

## **MODELO DE ATRITO/ROLAMENTO**

```
|F_static| <= μs N

F_dynamic =
-μd N normalize(v_t)

Frr = Crr N

ou

τrr = brr N

τspin = bspin N
```

---

## **PARÂMETRO DA BOLA**

```
mass
radius

COM

inertia tensor

cover compliance
roughness/material class
```

---

## **PARÂMETRO DA SUPERFÍCIE**

```
material class
roughness
compliance

terrain deformation
anisotropy
lubrication/oil
```

---

## **PARÂMETRO DO PAR**

Eu colocaria aqui:

```
staticFriction
dynamicFriction

rollingResistance
torsionalFriction

effectiveCompliance
```

Isso é mais correto que fingir que esses coeficientes pertencem exclusivamente à bola.

---

## **APROXIMAÇÃO PARA JOGO**

```
rolling threshold

sliding threshold

velocity clamping

spin clamping

sleep thresholds

sleep timer

simple constant Crr

surface presets

optional velocity-dependent Crr

snap muito pequeno de slip → rolling
```

---

# 81. Arquitetura que eu adotaria no seu jogo

Para o seu caso — indie, estilo Besiege, várias bolas esportivas e experimentos — eu **não criaria um modelo de rolling diferente para cada bola**.

Criaria:

```
RigidBodySolver
       │
       ├── NormalContactSolver
       │
       ├── TangentialFrictionSolver
       │
       ├── RollingSolver
       │       ├── slide → roll
       │       ├── rolling resistance
       │       └── torsional friction
       │
       └── SleepSolver
```

E então cada:

```
BasketballPhysics
FootballPhysics
BaseballPhysics
BowlingBallPhysics
GolfBallPhysics
TennisBallPhysics
...
```

fornece apenas os parâmetros:

```
mass
radius
inertia
COM
μs
μd
Crr
torsional friction
compliance
```

O **mesmo código** resolve todas elas.

Essa divisão é especialmente boa porque depois você pode melhorar o solver geral — por exemplo, trocar `Crr` constante por uma curva dependente da velocidade — e automaticamente todas as bolas se beneficiam.

**Minha dica:** para a primeira versão, implemente só quatro regimes observáveis: `Sliding`, `Rolling`, `SpinningRolling` e `Sleeping`. Use `relativeTangentialVelocity` como a variável central da transição. Isso já vai produzir uma diferença enorme entre bola chutada sem spin, topspin, backspin, bola de boliche no óleo e uma bola rolando lentamente até parar, sem tornar o motor pesado. [Wiley Online Library](https://onlinelibrary.wiley.com/doi/10.1002/%28SICI%291097-0207%2819960815%2939%3A15%3C2673%3A%3AAID-NME972%3E3.0.CO%3B2-I?utm_source=chatgpt.com)