# Decaimento de spin em bolas — base física para um motor genérico

A literatura converge para uma arquitetura bem clara: **não trate `spinDecay` como um único damping angular aplicado à bola inteira**. O ideal é pensar na perda de rotação como resultado de torques diferentes dependendo do estado da bola:

\[ \boxed{ \tau_{\text{total}} = \tau_{\text{aero}} + \tau_{\text{torsional}} + \tau_{\text{rolling}} + \tau_{\text{outros}} } \]

Enquanto **deslizamento e impactos** devem continuar sendo tratados pelo solver de contato, porque podem tanto **reduzir quanto gerar spin**.

Para o seu jogo, eu usaria o **Nível 2 como modelo-base**: torque aerodinâmico simples durante voo + torsional friction no contato + rolling resistance separada. Curvas experimentais entram depois como refinamento por bola.

---

# 1. Fontes de referência localizadas

|Fonte|Tipo|Principal uso|
|---|---|---|
|Ian Millington — _Game Physics Engine Development_, 2ª ed.|Livro|dinâmica rotacional, tensor de inércia, impulsos e contatos para jogos|
|Roy Featherstone — _Rigid Body Dynamics Algorithms_|Livro|dinâmica de corpos rígidos e formulação matemática robusta|
|James & Haake — _The Spin Decay of Sports Balls in Flight_ (2008)|Artigo/capítulo experimental|spin decay de tênis, futebol e outras bolas; dependência de velocidade, spin, rugosidade e inércia|
|Haake, Goodwill & Carré|Artigo experimental|influência da rugosidade/feltro/dimples na aerodinâmica de bolas|
|Alan Nathan — _Effect of Spin-Down on Flight of a Baseball_|Nota técnica|modelos de torque, golf/baseball e relação \(C_M\)-spin|
|Smits & Smith|Artigo experimental|golf ball spin decay em túnel de vento|
|Tavares et al.|Medições experimentais|golf ball spin decay por radar|
|Brilliantov & Pöschel|Artigo teórico|rolling resistance por deformação viscoelástica|
|Gazebo/ODE|Implementação|torsional friction de contato Hertziano|
|MuJoCo|Implementação|separação sliding/torsional/rolling friction|
|Itasca PFC|Implementação|torque de rolling resistance|
|Jolt / Box2D|Implementação|damping angular exponencial como aproximação numérica|
|PhysX|Implementação|sleeping baseado em energia/estado do rigid body|

Millington e Featherstone são boas referências gerais para a estrutura `ω → L → τ → atualização de ω`, impulsos e tensores de inércia. [Elsevier Shop](https://shop.elsevier.com/books/game-physics-engine-development/millington/978-0-12-381976-5?utm_source=chatgpt.com)

Para bolas esportivas especificamente, James & Haake mediram diretamente perda de spin em voo e encontraram forte relação entre spin decay, velocidade da bola, spin inicial, rugosidade e momento de inércia. [Shura](https://shura.shu.ac.uk/2132/)

---

# 2. LEI FÍSICA — velocidade angular, momento angular e torque

Para uma esfera cuja distribuição de massa seja isotrópica:

\[ \mathbf L = I\boldsymbol\omega \]

onde:

- \(\mathbf L\): momento angular `[kg·m²/s]`;
- \(I\): momento de inércia `[kg·m²]`;
- \(\boldsymbol\omega\): velocidade angular `[rad/s]`.

A relação fundamental é:

\[ \boldsymbol\tau = \frac{d\mathbf L}{dt} \]

Portanto, para uma esfera isotrópica com \(I\) constante:

\[ \boxed{ \dot{\boldsymbol\omega} = \frac{\boldsymbol\tau}{I} } \]

Um torque oposto à rotação produz:

\[ \boldsymbol\tau\cdot\boldsymbol\omega < 0 \]

e consequentemente retira energia rotacional.

A relação torque–momento angular é a forma rotacional da segunda lei de Newton. [OpenStax](https://openstax.org/books/university-physics-volume-1/pages/11-summary?utm_source=chatgpt.com)

---

## Esfera isotrópica

Você pode representar:

\[ I=\kappa mR^2 \]

Exemplos ideais:

\[ \kappa=\frac25 \]

para esfera maciça homogênea;

\[ \kappa=\frac23 \]

para casca esférica fina.

Mas uma bola esportiva real não precisa obedecer exatamente a nenhum desses valores.

Por isso, em `BallPhysics`, eu usaria:

```
inertiaFactor: number; // κ
```

ou diretamente:

```
momentOfInertia: number;
```

quando houver dado experimental.

---

# 3. Corpo com tensor de inércia

Para uma esfera perfeitamente simétrica:

\[ \mathbf I = I \begin{bmatrix} 1&0&0\\ 0&1&0\\ 0&0&1 \end{bmatrix} \]

e então:

\[ \mathbf L \parallel \boldsymbol\omega \]

Isso simplifica enormemente o motor.

Mas para uma bola com distribuição interna assimétrica ou outro corpo rígido:

\[ \boxed{ \mathbf L=\mathbf I\boldsymbol\omega } \]

e \(\mathbf L\) pode não estar paralelo a \(\boldsymbol\omega\).

No referencial do corpo, a equação completa de Euler é:

\[ \boxed{ \mathbf I\dot{\boldsymbol\omega} + \boldsymbol\omega \times (\mathbf I\boldsymbol\omega) = \boldsymbol\tau } \]

Por isso, se seu jogo for realmente centrado em bolas aproximadamente esféricas, vale muito a pena permitir uma otimização:

```
isIsotropicSphere: boolean;
scalarInertia: number;
```

e recorrer ao tensor apenas quando necessário.

---

# 4. As cinco fontes diferentes de "spin decay"

É aqui que eu dividiria definitivamente o motor.

## 4.1 Torque aerodinâmico

Atua enquanto há movimento relativo bola–ar.

É um **TORQUE AERODINÂMICO**.

---

## 4.2 Atrito durante deslizamento

Quando o ponto de contato está escorregando:

\[ \mathbf v_t \neq 0 \]

o atrito tangencial produz simultaneamente:

\[ \Delta\mathbf v \]

e:

\[ \Delta\boldsymbol\omega \]

Esse efeito **não é simplesmente spin decay**.

Uma bola deslizando com pouca rotação pode ter seu spin **aumentado** pelo atrito até atingir rolling.

O exemplo clássico de uma bola de boliche deslizando e posteriormente rolando mostra exatamente isso. [Feynman Lectures](https://www.feynmanlectures.caltech.edu/info/solutions/bowling_ball_rolling_sol_2.pdf?utm_source=chatgpt.com)

---

## 4.3 Torsional/spin friction

É a resistência à rotação **em torno da normal do contato**.

Exemplo:

uma bola apoiada no chão girando como um pião.

Mesmo que:

\[ \mathbf v_t=0 \]

ela ainda pode ter:

\[ \boldsymbol\omega\cdot\mathbf n\neq0 \]

e portanto precisa existir um torque resistente adicional.

Gazebo/ODE implementam explicitamente isso como **torsional friction**, porque um contato pontual convencional pode deixar uma esfera girando indefinidamente em torno da normal. [get.gazebosim.org](https://get.gazebosim.org/tutorials?cat=physics&tut=torsional_friction)

---

## 4.4 Rolling resistance

Uma bola em rolling puro também desacelera.

Isso acontece por:

- deformação da bola;
- deformação da superfície;
- histerese;
- rugosidade;
- microescorregamento;
- não esfericidade;
- perdas internas durante a deformação.

MuJoCo e Itasca/PFC tratam rolling friction/resistance separadamente da torsional friction. [MuJoCo Docs](https://mujoco.readthedocs.io/en/latest/computation.html?utm_source=chatgpt.com)

---

## 4.5 Dissipação interna

Aqui existe uma sutileza importante.

Se a bola estiver completamente isolada no espaço:

\[ \boldsymbol\tau_{\text{ext}}=0 \]

então:

\[ \frac{d\mathbf L}{dt}=0 \]

Logo, **dissipação interna não pode simplesmente apagar momento angular do corpo inteiro**.

Pode dissipar energia de deformação, vibração, wobble e movimentos internos, mas não destruir o momento angular total sem torque externo.

Para seu motor, portanto, eu evitaria algo como:

```
internalSpinDecay = 0.07;
```

aplicado permanentemente.

A histerese interna da bola aparece muito mais naturalmente dentro de:

- colisões;
- contato deformável;
- rolling resistance.

---

# 5. TORQUE AERODINÂMICO — modelo geral

Uma forma muito útil é escrever:

\[ q=\frac12\rho U^2 \]

onde:

- \(\rho\): densidade do ar;
- \(U\): velocidade da bola relativa ao ar.

Área frontal:

\[ A=\pi R^2 \]

Então:

\[ \boxed{ \boldsymbol\tau_{\text{aero}} = -qAR\,C_M(Re,S) \frac{\boldsymbol\omega}{|\boldsymbol\omega|} } \]

onde \(C_M\) é um **coeficiente de momento aerodinâmico**.

Defina:

\[ Re=\frac{\rho U(2R)}{\mu} \]

e o spin parameter:

\[ \boxed{ S=\frac{R|\omega|}{U} } \]

O torque pode, portanto, depender de:

\[ C_M=C_M(Re,S,\text{roughness},\ldots) \]

James & Haake observaram experimentalmente que a perda de spin das bolas estudadas se relacionava aproximadamente com o produto entre velocidade translacional e spin, enquanto rugosidade, inércia e regime de escoamento alteravam o resultado. [ResearchGate](https://www.researchgate.net/publication/227123425_The_Engineering_of_Sport_7)

---

# 6. Por que aparece um decaimento aproximadamente exponencial?

Experimentos com bolas de golfe motivaram uma aproximação do tipo:

\[ C_M \approx \beta S \]

Substituindo:

\[ S=\frac{R\omega}{U} \]

na equação do torque:

\[ \tau = -\frac12\rho U^2 A R \left( \beta\frac{R\omega}{U} \right) \]

portanto:

\[ \tau = -\frac12 \rho A\beta R^2 U\omega \]

Como:

\[ I\dot\omega=\tau \]

então:

\[ \boxed{ \dot\omega=-k(U)\omega } \]

com:

\[ \boxed{ k(U) = \frac{\rho A\beta R^2}{2I}U } \]

Se \(U\) permanecer aproximadamente constante:

\[ \boxed{ \omega(t)=\omega_0e^{-kt} } \]

É justamente por isso que o damping exponencial não é necessariamente "errado": em determinadas condições ele aparece como simplificação de um torque aerodinâmico mais físico.

Nathan mostra essa ligação usando resultados de golf ball spin-down e discute sua aplicação ao baseball. [Física do Beisebol](https://baseball.physics.illinois.edu/spindown.pdf)

---

# 7. Cuidado com a convenção de \(C_M\)

Há um detalhe técnico importante para evitar bug futuro.

Uma convenção comum é:

\[ \tau=qARC_M \]

com:

\[ q=\frac12\rho U^2 \]

Entretanto, a formulação reproduzida por Nathan a partir de Tavares usa uma convenção equivalente escrita como:

\[ \tau=\rho U^2ARC_M \]

sem o \(1/2\).

Então o valor numérico de \(C_M\) muda conforme a definição.

**PARÂMETRO DA BOLA:** nunca copie um `Cm` de artigo para seu JSON sem guardar também qual convenção foi usada. [Física do Beisebol](https://baseball.physics.illinois.edu/spindown.pdf)

Eu colocaria algo como:

```
aeroMomentConvention: "dynamicPressure" | "rhoU2";
```

ou, melhor ainda, converteria todos os dados na importação para uma única convenção interna.

---

# 8. Modelos simples de torque aerodinâmico

## Modelo A — torque linear em ω

\[ \boxed{ \boldsymbol\tau=-C_1\boldsymbol\omega } \]

Logo:

\[ \dot{\boldsymbol\omega} = -\frac{C_1}{I}\boldsymbol\omega \]

e:

\[ \boxed{ \boldsymbol\omega(t) = \boldsymbol\omega_0e^{-kt} } \]

onde:

\[ k=\frac{C_1}{I} \]

### Vantagens

- extremamente barato;
- estável;
- fácil de calibrar;
- independente do frame rate se usar a solução exponencial exata.

### Problema

Não sabe nada sobre:

- velocidade da bola;
- Reynolds;
- rugosidade;
- spin parameter;
- vento.

É **APROXIMAÇÃO PARA JOGO**.

---

# 9. Torque quadrático em ω

Outra possibilidade:

\[ \boxed{ \boldsymbol\tau = -C_2 |\boldsymbol\omega| \boldsymbol\omega } \]

para o módulo:

\[ I\dot\omega=-C_2\omega^2 \]

e:

\[ \boxed{ \omega(t) = \frac{\omega_0} {1+\frac{C_2}{I}|\omega_0|t} } \]

Aqui o spin alto desaparece proporcionalmente mais rápido.

Pode ser útil empiricamente se os dados mostrarem isso.

Mas continua ignorando a velocidade translacional do ar.

---

# 10. Modelo dependente da velocidade do ar

Para uma bola esportiva eu prefiro, mesmo no motor simples:

\[ \boxed{ \dot{\boldsymbol\omega} = -k_{\text{ref}} \frac{U}{U_{\text{ref}}} \boldsymbol\omega } \]

É quase tão barato quanto um damping convencional.

Porém agora:

- bola rápida perde spin mais rapidamente;
- bola parada não recebe artificialmente o mesmo torque;
- vento entra naturalmente por \(U=|\mathbf v-\mathbf v_{\text{air}}|\).

Esse modelo é uma simplificação muito razoável da relação experimental \(U\omega\) observada em estudos de sports-ball spin decay. [ResearchGate](https://www.researchgate.net/publication/227123425_The_Engineering_of_Sport_7)

---

# 11. Modelo completo com \(C_M(Re,S)\)

Para o seu futuro **Nível 3**:

\[ \boxed{ C_M=f(Re,S) } \]

e:

\[ \boldsymbol\tau_{\text{aero}} = -qAR f(Re,S) \hat{\boldsymbol\omega} \]

Você pode armazenar `f()` como:

```
SpinMomentCurve {
  reynolds: number[];
  spinParameters: number[];
  values: number[][];
}
```

e fazer interpolação bilinear.

Não precisa resolver CFD.

É só uma LUT.

---

# 12. E quando a bola praticamente não possui velocidade linear?

O spin parameter:

\[ S=\frac{R\omega}{U} \]

explode quando:

\[ U\rightarrow0 \]

Então nunca faça simplesmente:

```
spinParameter = radius * omega / airSpeed;
```

sem tratamento.

Use algo como:

```
if (airSpeed > minAirSpeed) {
    // translating sphere model
} else {
    // pure rotational aerodynamic drag
}
```

No limite de Reynolds muito baixo, uma esfera girando em fluido viscoso possui o torque clássico de Stokes:

\[ \boxed{ \tau=-8\pi\mu R^3\omega } \]

que é linear em \(\omega\).

Isso é uma solução de creeping flow e **não deve ser usada como modelo quantitativo para uma bola esportiva rápida no ar**, mas é um ótimo exemplo físico de como aparece o torque linear. [ScienceDirect](https://www.sciencedirect.com/science/article/abs/pii/S0045793008001175?utm_source=chatgpt.com)

---

# 13. TORQUE DE CONTATO — torsional friction

Agora imagine uma bola apoiada no chão girando verticalmente.

Calcule a velocidade angular relativa:

\[ \boldsymbol\omega_{rel} = \boldsymbol\omega_A-\boldsymbol\omega_B \]

Para chão estático:

\[ \boldsymbol\omega_B=0 \]

Extraia a componente em torno da normal:

\[ \boxed{ \boldsymbol\omega_{\text{spin}} = (\boldsymbol\omega_{rel}\cdot\mathbf n)\mathbf n } \]

Esse é o spin que a **torsional friction** deve combater.

---

# 14. Magnitude máxima do torque torsional

Para uma distribuição de pressão Hertziana circular:

\[ \boxed{ T_{\max} = \frac{3\pi}{16} \mu_tNa } \]

onde:

- \(\mu_t\): coeficiente efetivo de torsional friction;
- \(N\): força normal;
- \(a\): raio efetivo da região de contato.

Como:

\[ \frac{3\pi}{16}\approx0.589 \]

temos aproximadamente:

\[ T_{\max}\approx0.589\,\mu_tNa \]

Essa é justamente a formulação usada como referência na documentação de torsional friction do Gazebo. [get.gazebosim.org](https://get.gazebosim.org/tutorials?cat=physics&tut=torsional_friction)

---

# 15. Raio da região de contato

Para contato Hertziano você pode obter:

\[ a = \left( \frac{3NR^*}{4E^*} \right)^{1/3} \]

se já possuir:

- rigidez;
- módulo equivalente;
- carga normal.

Ou, se seu solver já conhece uma profundidade de contato \(\delta\), existe a aproximação geométrica:

\[ a\sim\sqrt{R\delta} \]

usada em implementações práticas. [get.gazebosim.org](https://get.gazebosim.org/tutorials?cat=physics&tut=torsional_friction)

Assim, quanto maior a área de contato:

\[ a\uparrow \Rightarrow T_{\max}\uparrow \]

Isso faz sentido para bolas deformáveis como:

- tênis;
- basquete;
- futebol;
- vôlei.

---

# 16. Modelo barato para torsional friction

Você poderia usar:

\[ \boxed{ \boldsymbol\tau_t = -T_{\max} \frac{\boldsymbol\omega_{\text{spin}}} {|\boldsymbol\omega_{\text{spin}}|} } \]

Mas existe um problema próximo de:

\[ \omega_{\text{spin}}=0 \]

O sinal pode ficar alternando a cada frame.

Use regularização.

Por exemplo:

\[ \boldsymbol\tau_t = -T_{\max} \tanh \left( \frac{|\omega_{\text{spin}}|} {\omega_\epsilon} \right) \hat{\boldsymbol\omega}_{\text{spin}} \]

ou um clamp linear simples.

**APROXIMAÇÃO PARA JOGO**, mas muito estável.

---

# 17. Evite reversão numérica do spin

Imagine:

\[ \omega=0.01 \]

e seu torque em um frame seria suficiente para produzir:

\[ \Delta\omega=-0.02 \]

A simulação passaria para:

\[ \omega=-0.01 \]

O próximo frame inverte novamente.

Jitter.

Para um torque puramente resistente, limite o impulso angular para não atravessar zero:

\[ \boxed{ |\Delta L| \leq I|\omega_{\text{component}}| } \]

No caso escalar:

\[ |\tau|\Delta t \leq I|\omega| \]

Assim o torque pode parar a rotação em zero, mas não criar rotação no sentido contrário.

---

# 18. Isso é diferente do atrito tangencial

A velocidade do ponto de contato é:

\[ \mathbf v_c = \mathbf v + \boldsymbol\omega\times\mathbf r \]

Para dois corpos:

\[ \mathbf v_{rel} = (\mathbf v_A+\boldsymbol\omega_A\times\mathbf r_A) - (\mathbf v_B+\boldsymbol\omega_B\times\mathbf r_B) \]

Extraindo a tangente:

\[ \boxed{ \mathbf v_t = \mathbf v_{rel} - (\mathbf v_{rel}\cdot\mathbf n)\mathbf n } \]

Se:

\[ |\mathbf v_t|>0 \]

o atrito convencional atua.

Mas torsional friction depende de:

\[ \omega_{rel}\cdot n \]

São fenômenos diferentes.

MuJoCo separa precisamente:

- sliding friction;
- torsional friction;
- rolling friction. [MuJoCo Docs](https://mujoco.readthedocs.io/en/latest/computation.html?utm_source=chatgpt.com)

---

# 19. Rolamento — não aplique damping angular isolado

Esse ponto é especialmente importante para seu motor.

Para rolling puro:

\[ \boxed{ v\approx\omega R } \]

Se você executar:

```
omega *= 0.98;
```

mas deixar:

```
velocity
```

inalterada, agora:

\[ v\neq\omega R \]

Você artificialmente transformou rolling em sliding.

---

# 20. Como rolling resistance deve agir

O modelo conceitualmente correto é:

1. produzir um momento resistente;
2. o contato estático/no-slip mantém a restrição;
3. força tangencial e torque ajustam conjuntamente \(v\) e \(\omega\).

Uma implementação de referência usada no PFC limita o momento de rolling resistance por algo da forma:

\[ \boxed{ M_{rr,\max} = \mu_r R_{\text{eff}}N } \]

onde:

\[ \frac1{R_{\text{eff}}} = \frac1{R_1}+\frac1{R_2} \]

Para esfera contra plano:

\[ R_{\text{eff}}\approx R \]

O modelo é explicitamente separado da resistência a twisting. [docs.itascacg.com](https://docs.itascacg.com/itasca950/common/contactmodel/rrlinear/doc/manual/cmrrlinear.html)

---

# 21. Relação coerente entre desaceleração linear e angular

Considere uma esfera já em rolling:

\[ v=R\omega \]

Se um momento de rolling resistance \(M_r\) atuar, a combinação das equações translacional, rotacional e da restrição no-slip produz:

\[ \boxed{ |a| = \frac{M_rR} {I+mR^2} } \]

e:

\[ \boxed{ |\dot\omega| = \frac{|a|}{R} } \]

Portanto:

\[ \frac{dv}{dt} = R\frac{d\omega}{dt} \]

e a condição de rolling permanece preservada.

Isso é muito melhor que diminuir somente `angularVelocity`.

---

# 22. Decomponha o spin durante contato em 3D

Para uma normal:

\[ \mathbf n \]

defina:

\[ \boxed{ \boldsymbol\omega_{\text{twist}} = (\boldsymbol\omega_{rel}\cdot n)n } \]

e:

\[ \boxed{ \boldsymbol\omega_{\text{roll}} = \boldsymbol\omega_{rel} - \boldsymbol\omega_{\text{twist}} } \]

Então:

### Em torno da normal

\[ \omega_{\text{twist}} \]

→ torsional friction.

### Em torno dos eixos tangentes

\[ \omega_{\text{roll}} \]

→ rolling resistance.

### Movimento tangencial do ponto de contato

\[ v_t \]

→ sliding/static friction.

Essa decomposição é uma excelente base genérica para qualquer bola.

---

# 23. Impactos — mudança de spin não é spin decay

Durante uma colisão, aparece um **impulso**:

\[ \mathbf J \]

e não apenas uma força integrada continuamente.

O impulso tangencial produz um impulso angular:

\[ \boxed{ \Delta\mathbf L = \mathbf r\times\mathbf J_t } \]

Então:

\[ \boxed{ \boldsymbol\omega^+ = \boldsymbol\omega^- + \mathbf I^{-1} (\mathbf r\times\mathbf J_t) } \]

Esse efeito pode:

- aumentar spin;
- diminuir spin;
- criar spin;
- inverter spin;
- trocar topspin por backspin.

Isso pertence ao solver de colisão/atrito impulsivo, não ao sistema de `spinDecay`.

Millington trata justamente a conexão entre impulsos, torque impulsivo e resolução de colisões. [Routledge](https://www.routledge.com/Game-Physics-Engine-Development-How-to-Build-a-Robust-Commercial-Grade/Millington/p/book/9780123819765?utm_source=chatgpt.com)

---

# 24. Uma bola com backspin pode sair com mais ou menos spin

Suponha uma bola chegando:

\[ v_x>0 \]

com backspin.

No contato, a velocidade tangencial relativa depende simultaneamente de:

\[ v_x \]

e:

\[ R\omega \]

O atrito tenta reduzir:

\[ v_t \]

para zero.

Isso pode exigir:

\[ v\downarrow \]

enquanto:

\[ |\omega|\uparrow \]

ou o contrário.

Ou seja:

> **fricção dissipa energia total, mas não necessariamente energia rotacional.**

Esse detalhe é muito importante para seus testes de conservação.

---

# 25. Energia cinética rotacional

A forma geral é:

\[ \boxed{ E_{rot} = \frac12 \boldsymbol\omega^T \mathbf I \boldsymbol\omega } \]

Para esfera isotrópica:

\[ E_{rot} = \frac12I\omega^2 \]

Para um torque dissipativo isolado:

\[ \boxed{ P=\boldsymbol\tau\cdot\boldsymbol\omega } \]

deve satisfazer:

\[ P\leq0 \]

---

# 26. Teste de sanidade extremamente útil

Para torque aerodinâmico:

```
dot(torqueAero, angularVelocity) <= 0
```

Para torsional friction:

```
dot(torsionalTorque, relativeTwistOmega) <= 0
```

Para rolling resistance:

```
dot(rollingTorque, relativeRollingOmega) <= 0
```

Se aparecer positivo sem outro mecanismo fornecendo energia, provavelmente existe erro de sinal.

---

# 27. Mas cuidado ao testar atrito de deslizamento

Durante sliding:

\[ E_{rot} \]

pode subir.

Então não teste apenas:

```
rotationalEnergyAfter <= rotationalEnergyBefore
```

O teste correto considera energia translacional + rotacional:

\[ E_k = \frac12mv^2 + \frac12\omega^TI\omega \]

e, mais rigorosamente, a potência dissipada no contato:

\[ \boxed{ P_c = \mathbf F_t\cdot\mathbf v_t + \boldsymbol\tau_{twist}\cdot\boldsymbol\omega_{twist} + \boldsymbol\tau_{roll}\cdot\boldsymbol\omega_{roll} } \]

que deve ser:

\[ P_c\leq0 \]

para contato puramente dissipativo.

---

# 28. Dependência do tipo de bola

Não existe um único `spinDecay = 0.05` que seja razoável para todas elas.

A estrutura geral pode ser igual, mas os parâmetros mudam muito.

|Bola|Principal característica para spin decay|Consequência no modelo|
|---|---|---|
|Ping-pong|massa e inércia extremamente pequenas|torques aerodinâmicos produzem grandes acelerações angulares|
|Tênis|feltro/nap muito rugoso|forte cisalhamento aerodinâmico e dependência do estado do feltro|
|Futebol|painéis, costuras e transição de camada limite|`Cm` pode mudar muito com Reynolds|
|Vôlei|baixa massa, painéis e costuras|aero relevante; calibrar por modelo|
|Baseball|costuras + massa relativamente alta|spin-down durante um voo normal tende a ser modesto|
|Softball|costuras grandes e raio maior|parâmetros próprios; não copiar baseball|
|Golfe|dimples|um dos casos com melhores dados de spin decay|
|Basquete|grande, texturizada e com canais|voo + contato; poucos dados específicos de spin-down|
|Boliche|enorme massa/inércia|contato com pista domina; aero quase irrelevante|

---

# 29. Tênis é um ótimo exemplo

James & Haake compararam diferentes bolas e encontraram forte influência da superfície.

O estudo relata que bolas de tênis apresentavam spin decay muito maior que bolas de golfe, atribuído principalmente ao feltro e à fricção viscosa da superfície; uma bola de tênis gasta também apresentou comportamento diferente da nova. [ResearchGate](https://www.researchgate.net/publication/227123425_The_Engineering_of_Sport_7)

Isso significa que:

```
TennisBallPhysics.spinDecay
```

não deveria depender apenas de:

```
mass
radius
```

mas também de algo equivalente a:

```
aeroSpinMomentCurve
surfaceRoughnessState
```

se você chegar ao Nível 3.

---

# 30. Futebol

No experimento de James & Haake, a bola de futebol apresentou forte perda de spin nas condições de baixa velocidade ensaiadas.

Os autores relacionaram isso ao regime aerodinâmico e indicaram que, em velocidades maiores, a transição da camada limite pode mudar significativamente o comportamento. [ResearchGate](https://www.researchgate.net/publication/227123425_The_Engineering_of_Sport_7)

Isso é um bom alerta:

> um `k` medido a 7 m/s não deve necessariamente ser aplicado a uma bola voando a 30 m/s.

---

# 31. Golfe

Golf balls são particularmente importantes porque existem medições históricas de spin-down.

Nathan resume resultados de Smits & Smith e Tavares, mostrando que o torque pode ser aproximado em certos regimes por um coeficiente de momento aproximadamente proporcional ao spin parameter. Os valores citados levam a constantes de tempo da ordem de dezenas de segundos, dependendo da formulação e condição experimental. [Física do Beisebol](https://baseball.physics.illinois.edu/spindown.pdf)

James & Haake também destacam que:

- profundidade das covinhas;
- momento de inércia;

influenciam spin decay. [ResearchGate](https://www.researchgate.net/publication/227123425_The_Engineering_of_Sport_7)

---

# 32. Baseball

Baseball tem costuras aerodinamicamente importantes, mas também possui:

- massa relativamente alta;
- momento de inércia considerável;
- duração de voo curta.

Nathan concluiu que o spin-down aerodinâmico altera pouco uma trajetória típica de baseball quando comparado à duração total do voo. Uma atualização técnica de 2026 do autor continua estimando uma escala de spin decay na ordem de dezenas de segundos a velocidades de baseball, bem maior que a duração normal da trajetória. [Física do Beisebol](https://baseball.physics.illinois.edu/spindown.pdf)

Isso é perfeito para seu motor:

```
mesmo modelo físico
+
coeficiente pequeno
```

em vez de eliminar o sistema para baseball.

---

# 33. Ping-pong

Aqui aparece o extremo contrário.

O momento de inércia é minúsculo:

\[ I\propto mR^2 \]

Assim, para o mesmo torque:

\[ \dot\omega=\frac{\tau}{I} \]

pode ser enorme.

Além disso, table-tennis balls trabalham em regimes aerodinâmicos nos quais Reynolds e spin parameter mudam bastante durante a trajetória. Estudos aerodinâmicos de tênis de mesa tratam explicitamente esses regimes. [J-STAGE](https://www.jstage.jst.go.jp/article/jsmemecj/2016/0/2016_J2340102/_article/-char/en?utm_source=chatgpt.com)

Eu não achei uma base experimental tão rica de curvas completas \(\omega(t)\) quanto existe para golf/tennis, então para ping-pong eu usaria o modelo geral e calibraria experimentalmente.

---

# 34. Boliche é um caso especial

Durante boa parte da trajetória:

- a bola pode estar deslizando;
- o atrito aumenta sua rotação;
- depois chega a rolling;
- rolling resistance passa a dominar.

Portanto, falar apenas em "spin decay da bola de boliche" pode ser enganoso.

Ela pode fazer:

\[ |\omega|\uparrow \]

enquanto:

\[ v\downarrow \]

durante a transição skid → roll.

Esse comportamento é consequência direta das equações de atrito translacional/rotacional. [Feynman Lectures](https://www.feynmanlectures.caltech.edu/info/solutions/bowling_ball_rolling_sol_2.pdf?utm_source=chatgpt.com)

No boliche, `aerodynamicSpinDecay` deve ser quase irrelevante comparado ao contato pista–bola.

---

# 35. Por que massa, raio e inércia importam tanto?

Usando:

\[ C_M\approx\beta S \]

obtivemos:

\[ k = \frac{\rho A\beta R^2U}{2I} \]

Como:

\[ A=\pi R^2 \]

e:

\[ I=\kappa mR^2 \]

temos aproximadamente:

\[ \boxed{ k \propto \frac{\rho\pi\beta R^2U} {\kappa m} } \]

Portanto, mantendo a aerodinâmica semelhante:

- menor massa → maior decay;
- maior área/massa → maior decay;
- menor inércia → maior decay;
- maior velocidade → maior decay.

Mas atenção:

\[ \beta \]

não é universal.

Ele muda com:

- feltro;
- costuras;
- dimples;
- painéis;
- Reynolds;
- spin parameter.

---

# 36. CURVAS EXPERIMENTAIS — obter `k` de duas medições

Se assumir:

\[ \omega(t)=\omega_0e^{-kt} \]

e possuir duas medições:

\[ \omega_0 \]

em \(t_0\) e:

\[ \omega_1 \]

em \(t_1\), temos:

\[ \frac{\omega_1}{\omega_0} = e^{-k(t_1-t_0)} \]

aplicando log:

\[ \ln \left( \frac{|\omega_1|} {|\omega_0|} \right) = -k\Delta t \]

logo:

\[ \boxed{ k = \frac{ \ln(|\omega_0|/|\omega_1|) }{ t_1-t_0 } } \]

Unidade:

\[ [k]=s^{-1} \]

---

# 37. Exemplo

Suponha:

```
ω0 = 3000 rpm
ω1 = 2400 rpm
Δt = 2 s
```

Então:

\[ k = \frac{\ln(3000/2400)}2 \]\[ k\approx0.1116~s^{-1} \]

Não precisa converter RPM para rad/s nesse cálculo porque a unidade cancela na razão.

Depois:

\[ \omega(t) = \omega_0e^{-0.1116t} \]

---

# 38. Constante de tempo

Defina:

\[ \boxed{ \tau_s=\frac1k } \]

Após:

\[ t=\tau_s \]

resta:

\[ e^{-1}\approx36.8\% \]

do spin original.

A meia-vida é:

\[ \boxed{ t_{1/2} = \frac{\ln2}{k} } \]

Essas duas grandezas são muito intuitivas para validar seus parâmetros.

---

# 39. Se os dados forem dados por distância

Se o artigo disser:

```
3000 rpm no lançamento
2500 rpm após 40 m
velocidade média ≈ 20 m/s
```

aproxime:

\[ \Delta t \approx \frac{d}{U} \]

Logo:

\[ \Delta t\approx2s \]

e então use a mesma fórmula.

Se a velocidade variar muito, é melhor integrar:

\[ \boxed{ s_{air} = \int U(t)\,dt } \]

Para:

\[ \dot\omega=-aU(t)\omega \]

temos:

\[ \boxed{ \omega(t) = \omega_0 e^{-a\int Udt} } \]

e:

\[ \boxed{ a= \frac{ \ln(|\omega_0|/|\omega_1|) }{ \int Udt } } \]

---

# 40. Com muitas medições

Se o modelo for exponencial:

\[ \omega=\omega_0e^{-kt} \]

então:

\[ \ln|\omega| = \ln|\omega_0|-kt \]

Faça regressão linear de:

```
ln(|ω|)
```

contra:

```
t
```

A inclinação será:

\[ -k \]

Isso é bem melhor que pegar só duas medidas.

---

# 41. Obtendo diretamente \(C_M\) de experimentos

Se possuir:

\[ \dot\omega \]

experimental e usar:

\[ \tau=qARC_M \]

então:

\[ I|\dot\omega| = qARC_M \]

logo:

\[ \boxed{ C_M = \frac{I|\dot\omega|} {qAR} } \]

Faça isso para várias combinações:

\[ (Re,S) \]

e você pode construir diretamente:

```
Cm(Re, S)
```

para sua bola.

Esse seria um ótimo caminho para o **Nível 3**.

---

# 42. Eixos diferentes — topspin, backspin e sidespin

Não crie três sistemas separados.

Mantenha:

```
angularVelocity: Vec3;
```

Por exemplo, dado um referencial construído pela direção do movimento:

- eixo lateral → topspin/backspin;
- eixo vertical → sidespin;
- eixo paralelo à velocidade → gyrospin.

Fisicamente continua sendo apenas:

\[ \boldsymbol\omega \]

---

# 43. Torque aerodinâmico isotrópico

Para uma bola aproximadamente esférica e aerodinamicamente isotrópica:

\[ \boxed{ \boldsymbol\tau_{\text{aero}} = -T \hat{\boldsymbol\omega} } \]

funciona muito bem.

Todas as componentes caem na mesma proporção.

Resultado:

\[ \boldsymbol\omega(t) = e^{-kt}\boldsymbol\omega_0 \]

A direção do eixo de rotação permanece aproximadamente constante.

---

# 44. Quando não usar damping isotrópico

Pode ser necessário separar componentes se a bola possuir:

- centro de massa deslocado;
- geometria não esférica;
- costuras com orientação importante;
- painéis assimétricos;
- eixo preferencial;
- fluxo aerodinâmico dependente da orientação.

Nesse caso você pode decompor:

\[ \boldsymbol\omega_\parallel = (\boldsymbol\omega\cdot\hat U)\hat U \]

e:

\[ \boldsymbol\omega_\perp = \boldsymbol\omega-\boldsymbol\omega_\parallel \]

e possuir:

```
CmParallel
CmPerpendicular
```

Mas eu **não colocaria isso no motor-base** sem dados justificando.

---

# 45. Torsional spin é diferente de sidespin aerodinâmico

Isso pode confundir.

Durante voo:

```
sidespin
```

é definido em relação à direção da trajetória.

Durante contato:

```
torsional spin
```

é definido em relação à normal:

\[ \omega_n=\omega\cdot n \]

Portanto eles não são necessariamente a mesma componente.

O referencial relevante muda conforme o fenômeno físico.

---

# 46. Threshold angular e sleeping

Mesmo com damping físico, perto de zero aparecem:

- erros de ponto flutuante;
- pequenos impulsos de contato;
- penetrações;
- jitter;
- torques minúsculos.

Se não houver sleeping, a bola pode continuar com:

```
ω = 0.000001 rad/s
```

eternamente.

Engines reais solucionam isso usando sleeping e thresholds. PhysX, por exemplo, usa um critério relacionado à energia/atividade do rigid body mantido por determinado período antes de colocar o objeto para dormir. [NVIDIA Omniverse](https://nvidia-omniverse.github.io/PhysX/physx/5.3.0/docs/RigidBodyDynamics.html?utm_source=chatgpt.com)

---

# 47. Não use apenas `if (ω < threshold) ω=0`

Isso pode produzir:

- bola no ar parando de girar subitamente;
- diferenças visíveis de frame;
- perda de spin quando ainda existe movimento significativo.

Prefira algo do tipo:

```
stableContact
AND
linearKineticEnergy < threshold
AND
rotationalKineticEnergy < threshold
AND
|ω| < angularThreshold
AND
timeBelowThreshold > sleepTime
```

Então:

```
velocity = Vec3.zero();
angularVelocity = Vec3.zero();
sleeping = true;
```

---

# 48. `angularSleepThreshold` ainda é útil

Sim.

Mas como **critério secundário**, não como modelo físico.

Por exemplo:

```
angularSleepThreshold = 0.05; // rad/s
sleepDelay = 0.5;             // s
```

São parâmetros de simulação.

Não parâmetros materiais.

Classifique-os como:

> **APROXIMAÇÃO PARA JOGO / NUMÉRICO**

e não como propriedade física da bola.

---

# 49. Damping numérico versus dissipação física

Jolt documenta `angularDamping` como um damping simples independente dos contatos, essencialmente uma aproximação exponencial e não um modelo completo da origem física das perdas. Box2D também descreve damping por uma equação diferencial do tipo \(dv/dt=-cv\). [Jrouwe](https://jrouwe.github.io/JoltPhysics/?utm_source=chatgpt.com)

Isso não significa que damping seja ruim.

Significa apenas que:

```
angularDamping
```

de uma engine é diferente de:

```
aerodynamicSpinTorque
torsionalFriction
rollingResistance
```

---

# 50. Uma arquitetura melhor para seu motor

Eu separaria em três níveis de propriedade.

## PARÂMETRO DA BOLA

```
interface BallSpinProperties {
  inertiaFactor: number;

  aerodynamicSpinDecay?: number;
  aerodynamicReferenceSpeed?: number;

  aerodynamicTorqueCoefficient?: number;

  spinMomentCurve?: SpinMomentCurve;
}
```

---

## PARÂMETRO DA SUPERFÍCIE

```
interface SurfaceSpinProperties {
  torsionalFriction: number;
  rollingResistance: number;

  contactCompliance?: number;
  effectiveElasticModulus?: number;
}
```

---

## PARÂMETRO DO PAR DE MATERIAIS

Idealmente:

```
interface ContactSpinProperties {
  torsionalFriction: number;
  rollingResistance: number;
  effectiveContactRadius: number;
}
```

Porque "atrito bola–superfície" não pertence exclusivamente nem à bola nem ao piso.

Isso combina diretamente com o sistema `BallMaterial + SurfaceMaterial → ContactMaterial` que você está pesquisando.

---

# 51. `SpinDecayProperties` mínimo

Mantendo os nomes que você sugeriu:

```
interface SpinDecayProperties {
  // fallback simples no ar [1/s]
  aerodynamicSpinDecay: number;

  // usado pelo modelo aerodinâmico físico
  aerodynamicTorqueCoefficient?: number;

  // velocidade usada para calibrar o fallback
  aerodynamicReferenceSpeed?: number;

  // parâmetro próprio da bola / contato
  torsionalFriction?: number;

  // rolling resistance própria da combinação
  rollingSpinResistance?: number;

  // somente sleeping numérico [rad/s]
  angularSleepThreshold: number;

  // Nível 3
  optionalSpinDecayCurve?: SpinDecayCurve;
}
```

Mas conceitualmente eu moveria:

```
torsionalFriction
rollingSpinResistance
```

para `ContactMaterial`, porque dependem fortemente do par bola–piso.

---

# 52. Funções mínimas

```
computeAngularMomentum(
  body: RigidBody
): Vec3
```

Calcula:

\[ L=I_{world}\omega \]

---

```
computeAerodynamicSpinTorque(
  ball: BallPhysics,
  air: AirState
): Vec3
```

Calcula:

\[ \tau_{aero} \]

usando o modelo Nível 1, 2 ou 3.

---

```
computeTorsionalFrictionTorque(
  contact: ContactState
): Vec3
```

Usa:

\[ \omega_{twist} \]

e:

\[ T_{\max}=\xi\mu_tNa \]

---

```
computeRollingSpinLoss(
  contact: ContactState
): Vec3
```

Trata apenas a componente tangencial de rotação associada ao rolling.

---

```
applyAngularTorque(
  body: RigidBody,
  torque: Vec3,
  dt: number
): void
```

Aplica:

\[ \Delta L=\tau\Delta t \]

---

```
updateAngularVelocity(
  body: RigidBody
): void
```

Para tensor:

\[ \omega=I_{world}^{-1}L \]

---

```
getSpinDecayRate(
  ball: BallPhysics,
  state: SpinState
): number
```

Pode retornar:

\[ k_{\text{eff}} \]

como diagnóstico ou fallback.

---

```
checkAngularSleep(
  body: RigidBody,
  contacts: Contact[]
): boolean
```

Usa energia + threshold + tempo de estabilidade.

---

# 53. Fluxo por frame que eu usaria

```
RigidBody state
      │
      ▼
calcular Iworld e L
      │
      ├── bola no ar
      │      │
      │      └── computeAerodynamicSpinTorque()
      │
      ├── contatos
      │      │
      │      ├── solver normal
      │      ├── sliding/static friction
      │      ├── torsional friction
      │      └── rolling resistance
      │
      ├── impactos
      │      │
      │      └── aplicar impulso angular ΔL = r × J
      │
      ▼
somar torques contínuos
      │
      ▼
L += τ dt
      │
      ▼
ω = I⁻¹ L
      │
      ▼
integrar orientação
      │
      ▼
sleep check
```

Essa separação evita misturar fenômenos que possuem escalas de tempo totalmente diferentes.

---

# 54. Nível 1 — damping exponencial simples

Modelo:

\[ \boxed{ \omega_{new} = \omega_{old}e^{-k\Delta t} } \]

Não use:

```
omega *= 1 - k * dt;
```

se puder evitar.

A forma exponencial exata é:

- estável;
- independente do frame rate para \(k\) constante;
- nunca muda o sinal de \(\omega\).

### Bom para

- protótipo;
- objetos pouco importantes;
- LOD físico;
- fallback quando não existem dados.

### Ruim para

- boliche;
- transição slide→roll;
- contato prolongado;
- bolas com comportamento aerodinâmico muito diferente;
- comparação esportiva quantitativa.

---

# 55. Nível 2 — minha recomendação para o jogo

## No ar

Use:

\[ C_M\approx\beta S \]

ou a forma barata equivalente:

\[ \boxed{ k(U) = k_{ref} \frac{U}{U_{ref}} } \]

e:

\[ \dot\omega=-k(U)\omega \]

---

## Deslizamento

Deixe o solver de Coulomb alterar:

\[ v \]

e:

\[ \omega \]

através de força/impulso tangencial.

---

## Spin sobre a normal

Use:

\[ \boxed{ T_{spin,\max} = \xi\mu_tNa } \]

---

## Rolamento

Use:

\[ \boxed{ M_{rr} \leq \mu_rNR_{\text{eff}} } \]

e permita que o constraint de rolling/no-slip mantenha:

\[ v\approx R\omega \]

---

## Repouso

Energy threshold + sleep timer.

Esse modelo continua sendo barato: são vetores, produtos escalares, alguns clamps e no máximo uma interpolação simples.

---

# 56. Nível 3 — curvas experimentais

Aqui você troca:

```
beta = constant
```

por:

```
Cm = lookup(reynolds, spinParameter)
```

E pode eventualmente ter:

```
Cm = lookup(
  reynolds,
  spinParameter,
  surfaceState
);
```

Exemplo para tênis:

```
surfaceState:
  newFelt
  wornFelt
```

Para golfe:

```
dimpleGeometry
```

Para futebol:

```
panelGeometry
roughness
```

No contato:

```
torsionalFriction = f(normalLoad, spinRate)
rollingResistance = f(speed, normalLoad, surface)
```

Não é necessário para um indie comum, mas sua arquitetura já pode permitir essas curvas sem obrigá-las.

---

# 57. Comparação dos três níveis

|Característica|Nível 1|Nível 2|Nível 3|
|---|---|---|---|
|`ω *= exp(-k dt)`|✅|opcional|fallback|
|velocidade do ar|❌|✅|✅|
|Reynolds|❌|opcional|✅|
|spin parameter|❌|simplificado|✅|
|dados por bola|`k`|poucos coeficientes|curvas|
|torsional friction|❌|✅|✅|
|rolling resistance|❌|✅|✅|
|slide→roll físico|solver separado|✅|✅|
|dependência da superfície|quase nenhuma|✅|✅ detalhada|
|custo|mínimo|muito baixo|baixo/moderado|
|fidelidade|baixa|**boa**|alta|
|recomendação|fallback|**motor-base**|refinamento|

---

# 58. Classificação final dos parâmetros

|Propriedade|Classificação|
|---|---|
|\(L=I\omega\)|**LEI FÍSICA**|
|\(\tau=dL/dt\)|**LEI FÍSICA**|
|\(E_{rot}=\frac12\omega^TI\omega\)|**LEI FÍSICA**|
|\(q=\frac12\rho U^2\)|**LEI FÍSICA / aerodinâmica**|
|`Cm(Re,S)`|**TORQUE AERODINÂMICO / parâmetro experimental da bola**|
|`aerodynamicSpinDecay`|**APROXIMAÇÃO PARA JOGO**|
|massa|**PARÂMETRO DA BOLA**|
|raio|**PARÂMETRO DA BOLA**|
|momento de inércia|**PARÂMETRO DA BOLA**|
|rugosidade/feltro/dimples|**PARÂMETRO DA BOLA**|
|`torsionalFriction`|**PARÂMETRO DO CONTATO**|
|`contactPatchRadius`|**TORQUE DE CONTATO**|
|`rollingResistance`|**PARÂMETRO DO CONTATO/SUPERFÍCIE**|
|`angularSleepThreshold`|**APROXIMAÇÃO PARA JOGO**|
|tangential collision impulse|**COLISÃO**, não spin decay|
|`angularDamping` universal|**DAMPING NUMÉRICO**, não material físico|

---

# 59. Modelo-base que eu colocaria no seu motor

Para uma bola no ar:

\[ \boxed{ \mathbf U = \mathbf v-\mathbf v_{air} } \]\[ U=|\mathbf U| \]\[ Re=\frac{2\rho RU}{\mu} \]\[ S=\frac{R|\omega|}{U} \]

Depois:

### versão simples

\[ k(U)=k_{ref}\frac{U}{U_{ref}} \]\[ \boxed{ \boldsymbol\tau_{aero} = -I\,k(U)\boldsymbol\omega } \]

ou, se houver curva:

\[ \boxed{ \boldsymbol\tau_{aero} = -\frac12\rho U^2AR C_M(Re,S) \hat\omega } \]

---

Durante contato:

\[ \boxed{ \omega_{twist} = (\omega_{rel}\cdot n)n } \]\[ \boxed{ \omega_{roll} = \omega_{rel}-\omega_{twist} } \]

e use sistemas independentes para:

```
v_t             → sliding/static friction
ω_twist         → torsional friction
ω_roll          → rolling resistance
```

Esse é praticamente o mesmo conceito usado por engines que possuem dimensões separadas de friction no contato. [MuJoCo Docs](https://mujoco.readthedocs.io/en/latest/computation.html?utm_source=chatgpt.com)

---

# 60. Estrutura final que eu escolheria

```
interface BallPhysics {
  mass: number;
  radius: number;

  inertia: InertiaProperties;

  aerodynamic: BallAerodynamics;

  spin: {
    referenceSpinDecay?: number;     // s^-1
    referenceAirSpeed?: number;      // m/s

    momentCoefficient?: number;
    momentCurve?: SpinMomentCurve;
  };
}

interface SurfacePhysics {
  slidingFriction: number;

  torsionalFriction: number;
  rollingResistance: number;

  compliance?: number;
}

interface ContactMaterial {
  staticFriction: number;
  kineticFriction: number;

  torsionalFriction: number;
  rollingResistance: number;

  effectiveContactRadius?: number;
}

interface SolverSettings {
  angularSleepThreshold: number;
  sleepEnergyThreshold: number;
  sleepDelay: number;

  minimumAirSpeedForSpinParameter: number;
}
```

E não:

```
BallPhysics {
  spinDecay: 0.05
}
```

como única propriedade.

---

# Conclusão

Para o motor geral que você está construindo, a divisão mais sólida é:

\[ \boxed{ \text{Spin durante voo} \rightarrow \tau_{\text{aero}} } \]\[ \boxed{ \text{Sliding} \rightarrow \text{atrito tangencial do solver} } \]\[ \boxed{ \text{Spin em torno da normal} \rightarrow \tau_{\text{torsional}} } \]\[ \boxed{ \text{Rolling} \rightarrow \tau_{\text{rolling}} + \text{constraint de no-slip} } \]\[ \boxed{ \text{Impacto} \rightarrow \Delta L=r\times J_t } \]\[ \boxed{ \text{Spin residual minúsculo} \rightarrow \text{sleeping} } \]

Esse modelo permite que **ping-pong, tênis, futebol, vôlei, baseball, softball, golfe, basquete e boliche usem exatamente o mesmo código**, mudando somente:

- \(m\);
- \(R\);
- \(I\);
- parâmetros/curva de \(C_M\);
- torsional friction efetiva;
- rolling resistance;
- propriedades do contato.

James & Haake fornecem uma ótima justificativa experimental para não usar uma taxa universal: velocidade, spin, momento de inércia, rugosidade e regime de escoamento alteram significativamente o spin-down entre diferentes bolas. [ResearchGate](https://www.researchgate.net/publication/227123425_The_Engineering_of_Sport_7)

**Minha dica:** implemente já a API como se existissem os três níveis, mas faça o primeiro motor jogável usando **Nível 2**. Inclusive, eu não chamaria o sistema internamente de `SpinDecaySystem`; usaria algo como `AngularResistanceSystem`, porque ele deixa conceitualmente claro que o motor calcula **torques físicos resistentes**. `spinDecay` vira apenas um dos possíveis modelos aerodinâmicos/calibrações, e não o fenômeno inteiro. Isso vai evitar bastante retrabalho quando você começar a juntar aerodinâmica, materiais, rolamento e colisões.