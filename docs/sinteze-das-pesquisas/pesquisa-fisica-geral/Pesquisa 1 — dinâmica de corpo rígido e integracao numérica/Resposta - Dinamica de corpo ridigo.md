# Dinâmica 3D de corpos rígidos para um motor de física de bolas

Para a base do seu motor, as referências mais úteis que encontrei são as notas clássicas de **David Baraff — SIGGRAPH 1997**, os livros **Game Physics** de David Eberly e **Game Physics Engine Development** de Ian Millington, e implementações reais como **Bullet**, **Jolt** e **PhysX**. Baraff é especialmente valioso porque constrói exatamente o estado de um corpo rígido a partir de posição, orientação, momento linear, momento angular, força e torque, chegando às equações diferenciais que um integrador precisa resolver. [CMU School of Computer Science](https://www.cs.cmu.edu/~baraff/sigcourse/notesd1.pdf)

Eberly dedica capítulos separados a rigid-body motion, quaternions, equações diferenciais, métodos numéricos, Verlet e estabilidade; Millington segue uma abordagem mais diretamente voltada à construção de uma engine. [Routledge](https://www.routledge.com/Game-Physics/Eberly/p/book/9780429099700?utm_source=chatgpt.com)

Para o seu jogo, eu adotaria como base:

> **SI internamente + quaternion + tensor de inércia local + semi-implicit Euler + timestep fixo.**

Isso é simples o bastante para um jogo indie, mas não cria uma fundação descartável. Ela pode depois receber colisões, atrito, rolamento, COR, Magnus e modelos específicos de cada bola.

---

# 1. As três camadas que não devem ser misturadas

Ao implementar física, vale separar mentalmente três coisas.

### LEI FÍSICA

É o sistema contínuo real:

\[ \frac{d\mathbf x}{dt}=\mathbf v \]\[ \frac{d\mathbf v}{dt}=\mathbf a \]\[ m\mathbf a=\mathbf F \]

e, para rotação,

\[ \frac{d\mathbf L}{dt}=\boldsymbol\tau \]

Essas leis não dizem como avançar um computador de `t` para `t + dt`.

### MÉTODO NUMÉRICO

É a aproximação usada pelo computador, por exemplo:

\[ \mathbf v_{n+1} = \mathbf v_n+\mathbf a_n\Delta t \]\[ \mathbf x_{n+1} = \mathbf x_n+\mathbf v_{n+1}\Delta t \]

Esse é o **Euler semi-implícito**.

### APROXIMAÇÃO PARA JOGO

É quando deliberadamente simplificamos a própria física.

Exemplos:

- usar esfera homogênea no lugar de uma bola multicamada;
- ignorar o termo giroscópico;
- limitar velocidade angular extrema;
- aproximar um tensor de inércia por um escalar;
- usar 120 Hz em vez de resolver continuamente.

Essas três categorias são diferentes.

---

# 2. Movimento linear

## 2.1 Estado linear mínimo

Para um corpo:

\[ \mathbf x = \begin{bmatrix} x\\y\\z \end{bmatrix} \]

é a posição do centro de massa.

\[ \mathbf v = \begin{bmatrix} v_x\\v_y\\v_z \end{bmatrix} \]

é sua velocidade.

\[ \mathbf a = \begin{bmatrix} a_x\\a_y\\a_z \end{bmatrix} \]

é sua aceleração.

Baraff formula diretamente:

\[ \mathbf v(t)=\dot{\mathbf x}(t) \]

e

\[ \dot{\mathbf v}(t)=\frac{\mathbf F(t)}{m}. \] :chatgpt-content-reference{index="2"} --- # 3. Massa e massa inversa Fisicamente: \[ \mathbf F=m\mathbf a \]

portanto:

\[ \boxed{ \mathbf a=\frac{\mathbf F}{m} } \]

Em uma engine, normalmente guardamos também:

\[ m^{-1}=\frac1m. \]

Então:

```
acceleration = force * inverseMass
```

em vez de:

```
acceleration = force / mass
```

Isso tem duas vantagens:

- multiplicação costuma ser mais conveniente que divisão;
- corpo estático pode usar:

\[ m^{-1}=0. \]

Jolt usa explicitamente `inverseMass`; objetos estáticos/kinemáticos são tratados com massa inversa zero. Bullet faz a mesma coisa. [Jrouwe](https://jrouwe.github.io/JoltPhysics/class_motion_properties.html?utm_source=chatgpt.com)

---

# 4. Força resultante

Durante um timestep você acumula todas as forças:

\[ \mathbf F_\text{total} = \sum_i \mathbf F_i. \]

Depois:

\[ \boxed{ \mathbf a = m^{-1}\mathbf F_\text{total} } \]

Por exemplo:

```
forceAccumulator += forceA
forceAccumulator += forceB
forceAccumulator += forceC
```

e finalmente:

```
acceleration = forceAccumulator * inverseMass
```

Bullet mantém justamente acumuladores de força e torque no `btRigidBody`; Jolt também expõe força e torque acumulados. [GitHub](https://github.com/bulletphysics/bullet3/blob/master/src/BulletDynamics/Dynamics/btRigidBody.h?utm_source=chatgpt.com)

---

# 5. Gravidade

## LEI FÍSICA

Para um campo gravitacional uniforme:

\[ \mathbf F_g=m\mathbf g. \]

Logo:

\[ \mathbf a_g = \frac{m\mathbf g}{m} = \mathbf g. \]

Portanto todos os corpos caem com a mesma aceleração na ausência de outras forças.

Baraff também mostra que um campo gravitacional uniforme pode ser representado por uma força \(m\mathbf g\) aplicada no centro de massa, sem gerar torque líquido. [CMU School of Computer Science](https://www.cs.cmu.edu/~baraff/sigcourse/notesd1.pdf)

Para a Terra:

\[ \mathbf g\approx(0,-9.80665,0)\;m/s^2 \]

caso `Y` seja para cima.

### APROXIMAÇÃO PARA JOGO

Você nem precisa colocar `mass * gravity` no acumulador.

Pode fazer diretamente:

```
acceleration = gravity + forceAccumulator * inverseMass
```

Isso evita uma multiplicação que seria cancelada logo depois.

---

# 6. Momento linear

O momento linear é:

\[ \boxed{ \mathbf P=m\mathbf v } \]

e sua lei fundamental é:

\[ \boxed{ \dot{\mathbf P}=\mathbf F } \]

Baraff usa justamente momento linear como variável de estado. [CMU School of Computer Science](https://www.cs.cmu.edu/~baraff/sigcourse/notesd1.pdf)

Se a massa for constante:

\[ \dot{\mathbf P} = m\dot{\mathbf v} = m\mathbf a. \]

Então voltamos a:

\[ \mathbf F=m\mathbf a. \]

Para seu motor, guardar `linearVelocity` diretamente é perfeitamente razoável.

---

# 7. Impulso linear

Um impulso é a integral da força ao longo do tempo:

\[ \boxed{ \mathbf J=\int \mathbf F\,dt } \]

e altera diretamente o momento:

\[ \Delta\mathbf P=\mathbf J. \]

Como:

\[ \mathbf P=m\mathbf v \]

temos:

\[ \boxed{ \Delta\mathbf v = m^{-1}\mathbf J } \]

Então:

```
linearVelocity += impulse * inverseMass
```

Isso é exatamente o tipo de operação usado em Bullet e PhysX. [GitHub](https://github.com/bulletphysics/bullet3/blob/master/examples/Tutorial/Tutorial.cpp?utm_source=chatgpt.com)

Importante:

> **força atua ao longo do tempo; impulso altera velocidade diretamente.**

Um chute futuramente poderá ser modelado das duas formas dependendo do nível de detalhe.

---

# 8. Equações mínimas para movimento linear

## LEI FÍSICA

\[ \boxed{ \dot{\mathbf x}=\mathbf v } \]\[ \boxed{ \dot{\mathbf v}=\mathbf a } \]\[ \boxed{ \mathbf a=\frac{\mathbf F}{m} } \]

Isso é tudo que o núcleo linear realmente precisa.

---

# 9. Euler explícito

O método mais simples seria:

\[ \mathbf x_{n+1} = \mathbf x_n+\mathbf v_n\Delta t \]\[ \mathbf v_{n+1} = \mathbf v_n+\mathbf a_n\Delta t. \]

Pseudocódigo:

```
position += linearVelocity * dt
linearVelocity += acceleration * dt
```

O problema é a ordem.

A posição usa a velocidade **velha**.

Em sistemas oscilatórios, molas ou forças fortes, Euler explícito pode adicionar energia artificialmente e ficar instável. Fiedler demonstra inclusive um sistema amortecido que ganha energia usando Euler explícito. [Gaffer On Games](https://gafferongames.com/post/integration_basics/?utm_source=chatgpt.com)

---

# 10. Euler semi-implícito / Symplectic Euler

Troque a ordem:

\[ \boxed{ \mathbf v_{n+1} = \mathbf v_n+\mathbf a_n\Delta t } \]

e depois:

\[ \boxed{ \mathbf x_{n+1} = \mathbf x_n+\mathbf v_{n+1}\Delta t } \]

Código:

```
linearVelocity += acceleration * dt
position += linearVelocity * dt
```

Essa troca aparentemente pequena é extremamente importante.

Ele continua sendo um método de **primeira ordem**, mas possui propriedades geométricas muito melhores para sistemas mecânicos. Em problemas conservativos adequados, o erro energético tende a permanecer limitado/oscilar em vez de crescer sistematicamente como pode ocorrer com Euler explícito. Fiedler o recomenda especificamente para física de jogos; o livro _Game Physics Pearls_ também mostra a atualização de velocidade antes da posição. [Gaffer On Games](https://gafferongames.com/post/integration_basics/?utm_source=chatgpt.com)

### Para o seu motor

Este é o integrador linear que eu usaria inicialmente.

---

# 11. Movimento rotacional

Aqui a coisa fica mais interessante.

Na translação temos:

\[ m \]

como resistência à aceleração.

Na rotação temos:

\[ \mathbf I \]

o **tensor de inércia**.

---

# 12. Velocidade angular

Representamos a velocidade angular como:

\[ \boldsymbol\omega = \begin{bmatrix} \omega_x\\ \omega_y\\ \omega_z \end{bmatrix} \]

em:

\[ rad/s. \]

Sua direção representa o eixo instantâneo de rotação e seu módulo representa a rapidez angular. Baraff constrói toda a cinemática rotacional partindo dessa quantidade. [CMU School of Computer Science](https://www.cs.cmu.edu/~baraff/sigcourse/notesd1.pdf)

Um ponto situado a:

\[ \mathbf r \]

do centro de massa tem velocidade:

\[ \boxed{ \mathbf v_p = \mathbf v_{COM} + \boldsymbol\omega\times\mathbf r } \]

resultado também derivado nas notas de Baraff. [CMU School of Computer Science](https://www.cs.cmu.edu/~baraff/sigcourse/notesd1.pdf)

Essa equação será importantíssima depois para colisões e rolamento.

---

# 13. Torque

Para uma força aplicada fora do centro de massa:

\[ \mathbf r = \mathbf p-\mathbf x_{COM} \]

e:

\[ \boxed{ \boldsymbol\tau = \mathbf r\times\mathbf F } \]

Baraff apresenta exatamente:

\[ \tau_i=(r_i-x)\times F_i. \] :chatgpt-content-reference{index="12"} Portanto: ```text addForceAtPoint(force, point): forceAccumulator += force r = point - centerOfMassWorld torqueAccumulator += cross(r, force) ``` Uma força aplicada exatamente no centro de massa: \[ \mathbf r=0 \]

logo:

\[ \boldsymbol\tau=0. \]

---

# 14. Momento angular

O equivalente rotacional de:

\[ \mathbf P=m\mathbf v \]

é:

\[ \boxed{ \mathbf L=\mathbf I\boldsymbol\omega } \]

onde:

- \(\mathbf L\): momento angular;
- \(\mathbf I\): tensor de inércia;
- \(\boldsymbol\omega\): velocidade angular.

E a lei fundamental é:

\[ \boxed{ \dot{\mathbf L} = \boldsymbol\tau } \]

Baraff destaca uma coisa importante: mesmo que o torque seja zero, um corpo assimétrico pode mudar sua **velocidade angular**, embora seu momento angular permaneça constante. [CMU School of Computer Science](https://www.cs.cmu.edu/~baraff/sigcourse/notesd1.pdf)

Isso é exatamente o tipo de efeito que aparece em uma bola de boliche com núcleo não isotrópico.

---

# 15. Tensor de inércia

Em 3D:

\[ \mathbf I = \begin{bmatrix} I_{xx}&I_{xy}&I_{xz}\\ I_{yx}&I_{yy}&I_{yz}\\ I_{zx}&I_{zy}&I_{zz} \end{bmatrix} \]

Ele descreve como a massa está distribuída ao redor do centro de massa.

Baraff mostra que o tensor é uma matriz simétrica \(3\times3\) e que pode ser pré-computado no espaço local do objeto. [CMU School of Computer Science](https://www.cs.cmu.edu/~baraff/sigcourse/notesd1.pdf)

---

# 16. Tensor local e tensor global

Você normalmente guarda:

\[ \mathbf I_{body} \]

no sistema de coordenadas da bola.

Ele é constante enquanto o corpo permanecer rígido.

Quando o corpo gira:

\[ \boxed{ \mathbf I_{world} = \mathbf R \mathbf I_{body} \mathbf R^T } \]

Baraff deriva justamente essa transformação. [CMU School of Computer Science](https://www.cs.cmu.edu/~baraff/sigcourse/notesd1.pdf)

E para o inverso:

\[ \boxed{ \mathbf I_{world}^{-1} = \mathbf R \mathbf I_{body}^{-1} \mathbf R^T } \] :chatgpt-content-reference{index="16"} Portanto você **não recalcula a distribuição de massa** todo frame. Você pré-computa: ```text inertiaTensorBody inverseInertiaTensorBody ``` e transforma apenas: ```text inverseInertiaTensorWorld = R * inverseInertiaTensorBody * transpose(R) ``` Jolt segue exatamente essa arquitetura, mantendo a inércia local e funções para obter o tensor inverso no espaço global. :chatgpt-content-reference{index="17"} --- # 17. Esfera homogênea Para uma esfera maciça homogênea: \[ \boxed{ I=\frac25mr^2 } \]

em qualquer eixo passando pelo centro.

Logo:

\[ \mathbf I= \frac25mr^2 \begin{bmatrix} 1&0&0\\ 0&1&0\\ 0&0&1 \end{bmatrix}. \]

Jolt inclusive usa explicitamente \(2/5mr^2\) como exemplo de inércia de uma esfera. [Second Half Games](https://secondhalfgames.github.io/jolt-docs/5.0.0/class_motion_properties.html?utm_source=chatgpt.com)

Como:

\[ I_x=I_y=I_z \]

temos uma inércia **isotrópica**.

Nesse caso:

\[ \mathbf I=I_s\mathbf 1. \]

Então você nem precisa multiplicar matrizes:

\[ \boxed{ \boldsymbol\alpha = \frac{\boldsymbol\tau}{I_s} } \]

---

# 18. Uma bola não precisa ser homogênea para usar inércia escalar

Isso é importante para suas bolas esportivas.

Se a distribuição de massa variar apenas com o raio, mas continuar perfeitamente esférica:

\[ \rho=\rho(r) \]

então:

\[ I_x=I_y=I_z. \]

Ou seja:

> uma bola multicamada pode ter distribuição de massa não uniforme e ainda usar um único momento de inércia escalar.

Exemplo:

- núcleo;
- câmara;
- carcaça;
- cobertura;

desde que sejam radialmente simétricos.

Nesse caso:

\[ \mathbf I=I_s\mathbf 1. \]

O valor de \(I_s\) muda, mas não é necessário um tensor completo durante a simulação.

---

# 19. Bola de boliche

Aqui aparece uma exceção importante.

A geometria externa é quase uma esfera, mas seu núcleo interno pode gerar:

\[ I_1\neq I_2\neq I_3. \]

A própria USBC regulamenta o **radius of gyration** e o **differential radius of gyration**. No manual atual, bolas de pelo menos 13 lb têm RG regulamentado entre 2.447 e 2.813 polegadas, e a diferença máxima de RG entre eixos é 0.060". [Bowl](https://bowl.com/getmedia/08ef148d-c0e4-4e00-9e0d-855ba4729ad5/equipment-specs-manual.pdf?utm_source=chatgpt.com)

A relação é:

\[ \boxed{ I_i=mk_i^2 } \]

onde \(k_i\) é o radius of gyration em um eixo principal.

Portanto você pode obter:

\[ I_x=mk_x^2 \]\[ I_y=mk_y^2 \]\[ I_z=mk_z^2. \]

### Consequência

Para uma bola de futebol:

```
I = scalar
```

pode ser excelente.

Para uma bola de basquete radialmente simétrica:

```
I = scalar
```

também.

Para uma bola de boliche com core real:

```
Ibody = Mat3
```

é a representação correta.

---

# 20. Quando usar escalar e quando usar tensor

|Corpo|Inércia|
|---|---|
|esfera homogênea|escalar|
|esfera oca uniforme|escalar|
|bola multicamada radialmente simétrica|escalar|
|bola com material distribuído simetricamente|escalar|
|bola de boliche com core simétrico axial|tensor diagonal, normalmente \(I_x=I_z\neq I_y\)|
|bowling ball assimétrica|tensor com três momentos principais|
|objeto irregular|tensor completo|

Um detalhe legal para sua arquitetura:

> Mesmo que 90% das bolas usem escalar, mantenha o `RigidBody` capaz de usar tensor.

Quando a bola for isotrópica, simplesmente coloque:

\[ \mathbf I_{body} = diag(I,I,I). \]

Você ganha generalidade praticamente sem mudar a API.

---

# 21. Aceleração angular — cuidado com uma simplificação famosa

É comum ver:

\[ \boldsymbol\alpha = \mathbf I^{-1}\boldsymbol\tau. \]

Para uma esfera isotrópica, perfeito.

Mas para um corpo geral girando em 3D, a equação completa é:

\[ \boxed{ \mathbf I\boldsymbol\alpha + \boldsymbol\omega\times (\mathbf I\boldsymbol\omega) = \boldsymbol\tau } \]

portanto:

\[ \boxed{ \boldsymbol\alpha = \mathbf I^{-1} \left[ \boldsymbol\tau - \boldsymbol\omega\times (\mathbf I\boldsymbol\omega) \right] } \]

O termo:

\[ \boldsymbol\omega\times (\mathbf I\boldsymbol\omega) \]

é o efeito giroscópico.

Para uma esfera:

\[ \mathbf I\boldsymbol\omega=I\boldsymbol\omega \]

logo:

\[ \boldsymbol\omega\times I\boldsymbol\omega=0. \]

Por isso esse problema desaparece automaticamente em bolas isotrópicas.

---

# 22. Bullet e o termo giroscópico

Isso é interessante como implementação real.

Bullet contém:

- cálculo explícito do termo giroscópico;
- cálculo implícito em world space;
- cálculo implícito em body space.

O próprio código comenta que a implementação explícita deve ser evitada porque pode ganhar energia artificialmente, e atualmente habilita por padrão a versão implícita em body space. [GitHub](https://github.com/bulletphysics/bullet3/blob/master/src/BulletDynamics/Dynamics/btRigidBody.h?utm_source=chatgpt.com)

Então para seu motor eu faria:

### fase 1 — bolas comuns

```
angularAcceleration =
    inverseInertiaTensorWorld * torque
```

para corpos isotrópicos.

### fase 2 — bowling ball

usar:

\[ \alpha = I^{-1} [ \tau-\omega\times(I\omega) ] \]

ou, melhor ainda, evoluir diretamente o momento angular.

---

# 23. Uma solução elegante: integrar momento angular

Fisicamente:

\[ \boxed{ \dot{\mathbf L}=\boldsymbol\tau } \]

portanto:

\[ \mathbf L_{n+1} = \mathbf L_n+ \boldsymbol\tau_n\Delta t. \]

Depois:

\[ \boxed{ \boldsymbol\omega = \mathbf I^{-1}_{world}\mathbf L } \]

Baraff prefere justamente momento angular como variável de estado porque ele permanece constante na ausência de torque, mesmo quando \(\omega\) não permanece. [CMU School of Computer Science](https://www.cs.cmu.edu/~baraff/sigcourse/notesd1.pdf)

Para uma engine mais física eu adicionaria opcionalmente:

```
angularMomentum
```

ao `RigidBody`.

Para bolas isotrópicas isso quase não faz diferença.

Para uma bola de boliche, faz.

---

# 24. Representação da orientação

Temos três opções principais.

## Euler angles

Por exemplo:

```
pitch
yaw
roll
```

### Vantagens

- fácil de mostrar no editor;
- fácil para humanos entenderem;
- apenas três números.

### Problemas

- ordem das rotações importa;
- interpolação é ruim;
- integração contínua é inconveniente;
- possui singularidades.

O problema clássico é **gimbal lock**. Documentação da NASA destaca que qualquer sequência de Euler possui configurações singulares. [NTRS](https://ntrs.nasa.gov/citations/19990110711?utm_source=chatgpt.com)

### Uso

Ótimo para UI.

Ruim como estado interno da física.

---

# 25. Matriz de rotação

Uma matriz:

\[ \mathbf R= \begin{bmatrix} r_{11}&r_{12}&r_{13}\\ r_{21}&r_{22}&r_{23}\\ r_{31}&r_{32}&r_{33} \end{bmatrix} \]

é excelente para:

- transformar vetores;
- transformar tensor de inércia;
- converter local ↔ world.

Mas são nove números descrevendo apenas três graus de liberdade.

E precisa satisfazer:

\[ R^TR=I \]

e:

\[ \det R=1. \]

Com integração numérica, os eixos começam gradualmente a deixar de ser perfeitamente ortogonais.

Baraff chama atenção exatamente para esse drift numérico. [CMU School of Computer Science](https://www.cs.cmu.edu/~baraff/sigcourse/notesd1.pdf)

---

# 26. Quaternion

Um quaternion:

\[ q=[w,x,y,z] \]

possui quatro números.

Para representar uma rotação ele deve satisfazer:

\[ \boxed{ |q|=1 } \]

Uma rotação de ângulo \(\theta\) em torno de eixo unitário \(\hat u\):

\[ \boxed{ q= [ \cos(\theta/2), \hat u\sin(\theta/2) ] } \]

Baraff e Shoemake usam unit quaternions para representar rotações 3D. [CMU School of Computer Science](https://www.cs.cmu.edu/~baraff/sigcourse/notesd1.pdf)

### Vantagens

- sem gimbal lock;
- quatro números;
- fácil normalização;
- fácil interpolação;
- excelente para integração física.

### Recomendação

Use:

```
orientation: Quaternion
```

como estado oficial.

Quando precisar:

```
R = quaternionToMatrix(orientation)
```

---

# 27. Derivada de um quaternion

Com a convenção usada por Baraff e \(\omega\) em world space:

\[ \boxed{ \dot q = \frac12[0,\boldsymbol\omega]q } \] :chatgpt-content-reference{index="25"} Cuidado porque bibliotecas podem usar a convenção inversa: \[ \dot q=\frac12q[0,\omega]. \]

Não misture as duas.

---

# 28. Atualização simples da orientação

Euler:

```
omegaQuat = Quaternion(0, angularVelocity)

qDot = 0.5 * omegaQuat * orientation

orientation += qDot * dt
orientation = normalize(orientation)
```

A normalização:

\[ \boxed{ q\leftarrow\frac q{\|q\|} } \]

é importante porque erros de ponto flutuante fazem o quaternion deixar gradualmente de ter módulo 1.

Baraff recomenda explicitamente renormalizar. [CMU School of Computer Science](https://www.cs.cmu.edu/~baraff/sigcourse/notesd1.pdf)

---

# 29. Uma atualização ainda melhor: exponential map

Para velocidade angular aproximadamente constante durante o timestep:

\[ \theta = |\boldsymbol\omega|\Delta t \]\[ \hat{\mathbf n} = \frac{\boldsymbol\omega}{|\boldsymbol\omega|} \]

e:

\[ \Delta q= \left[ \cos\frac{\theta}{2}, \hat{\mathbf n}\sin\frac{\theta}{2} \right]. \]

Então:

\[ \boxed{ q_{n+1} = \Delta q\,q_n } \]

na convenção world-space utilizada aqui.

Bullet contém justamente uma implementação baseada nessa ideia e depois normaliza o quaternion. [GitHub](https://github.com/bulletphysics/bullet3/blob/master/examples/Tutorial/Tutorial.cpp?utm_source=chatgpt.com)

Para seu motor eu prefiro isso à simples soma de `qDot`.

---

# 30. Comparação das orientações

|Método|Memória|Singularidade|Drift|Integração física|
|---|---|---|---|---|
|Euler angles|3|sim|problemática|ruim|
|matriz 3×3|9|não|perde ortogonalidade|boa, mas cara|
|quaternion|4|não|fácil corrigir normalizando|**excelente**|

### Minha escolha

```
Quaternion para armazenar.
Matrix3 para cálculos.
Euler apenas para UI/debug.
```

---

# 31. Comparação dos integradores

## Euler explícito

\[ v_{n+1}=v_n+a_nh \]\[ x_{n+1}=x_n+v_nh \]

### Custo

1 avaliação de força.

### Ordem

Primeira.

### Energia

Pode introduzir energia artificial.

### Forças fortes

Ruim.

### Uso em jogos

Eu evitaria.

---

# 32. Semi-implicit Euler

\[ v_{n+1}=v_n+a_nh \]\[ x_{n+1}=x_n+v_{n+1}h \]

### Custo

1 avaliação de força.

### Ordem

Primeira.

### Energia

Não conserva energia exatamente, mas para sistemas Hamiltonianos adequados tende a apresentar erro energético limitado em vez de drift secular rápido.

### Forças fortes

Muito melhor que Euler explícito, embora não seja magicamente estável para qualquer rigidez ou qualquer `dt`.

### Jogos

**Excelente relação custo/estabilidade.**

Fiedler chega à mesma recomendação para game physics. [Gaffer On Games](https://gafferongames.com/post/integration_basics/?utm_source=chatgpt.com)

---

# 33. Verlet

Forma clássica:

\[ \boxed{ x_{n+1} = 2x_n-x_{n-1}+a_nh^2 } \]

A velocidade pode ser estimada por:

\[ v_n \approx \frac{x_{n+1}-x_{n-1}}{2h}. \]

### Vantagens

- segunda ordem;
- barato;
- muito usado em partículas, cordas e constraints;
- boas propriedades geométricas.

### Problema para seu projeto

Seu motor trabalha muito com:

- velocidade explícita;
- spin;
- impulsos;
- colisões;
- mudanças instantâneas de velocidade.

Nesse cenário, a formulação baseada em posição anterior deixa a arquitetura menos natural.

---

# 34. Velocity Verlet

Para aceleração principalmente dependente de posição:

\[ x_{n+1} = x_n+v_nh+\frac12a_nh^2 \]

calcule:

\[ a_{n+1}=a(x_{n+1}) \]

e depois:

\[ \boxed{ v_{n+1} = v_n+ \frac12(a_n+a_{n+1})h } \]

É de segunda ordem e está intimamente relacionado ao Störmer-Verlet.

A literatura de integração geométrica mostra excelente comportamento energético de longo prazo do Störmer-Verlet em sistemas Hamiltonianos adequados. [Cambridge University Press](https://www.cambridge.org/core/journals/acta-numerica/article/geometric-numerical-integration-illustrated-by-the-stormerverlet-method/E55395D5DD7A4E0526D10EA74DA6C46B?utm_source=chatgpt.com)

### Excelente para

- órbitas;
- dinâmica molecular;
- sistemas conservativos suaves.

### Menos atraente no seu motor

Depois você terá forças descontínuas vindas de contatos, impulsos e atrito.

Nesse ambiente, o benefício sobre semi-implicit Euler diminui bastante.

---

# 35. RK4

Para:

\[ \dot y=f(t,y) \]

o RK4 calcula quatro derivadas:

\[ k_1=f(t_n,y_n) \]\[ k_2=f \left( t_n+\frac h2, y_n+\frac h2k_1 \right) \]\[ k_3=f \left( t_n+\frac h2, y_n+\frac h2k_2 \right) \]\[ k_4=f(t_n+h,y_n+hk_3) \]

e:

\[ \boxed{ y_{n+1} = y_n+ \frac h6 (k_1+2k_2+2k_3+k_4) } \] :chatgpt-content-reference{index="30"} ### Custo 4 avaliações da dinâmica. ### Ordem Quarta. ### Precisão local Muito alta. ### Problema Não é um integrador simplético. Maior ordem não significa melhor conservação energética. Fiedler mostra inclusive um oscilador em que RK4 mantém excelente fase inicialmente, mas perde energia ao longo do tempo enquanto semi-implicit Euler mantém melhor a energia média. :chatgpt-content-reference{index="31"} ### Para engine real-time Geralmente é custo demais para pouco ganho. --- # 36. Implicit Euler Existe ainda: \[ \boxed{ y_{n+1} = y_n+ h f(t_{n+1},y_{n+1}) } \]

Observe que o estado desconhecido aparece do lado direito.

Isso exige resolver um sistema.

### Vantagem

Muito estável para sistemas rígidos/stiff.

### Desvantagem

- caro;
- precisa solver;
- introduz forte dissipação numérica.

É útil para algumas molas e sistemas deformáveis, mas exagero para a dinâmica básica das bolas. Fiedler também aponta implicit Euler como opção para problemas stiff, ao custo de resolver um sistema por timestep. [Gaffer On Games](https://gafferongames.com/post/integration_basics/?utm_source=chatgpt.com)

---

# 37. Resumo dos integradores

|Integrador|Ordem|Avaliações|Energia|Custo|Bola/game|
|---|---|---|---|---|---|
|Explicit Euler|1|1|ruim|mínimo|evitar|
|Semi-implicit Euler|1|1|boa qualitativamente|mínimo|**recomendado**|
|Verlet|2|~1|muito boa|baixo|partículas/constraints|
|Velocity Verlet|2|~1 nova/step|muito boa|baixo|excelente para forças suaves|
|RK4|4|4|não simplético|alto|normalmente desnecessário|
|Implicit Euler|1|solver|dissipativo|alto|sistemas stiff|

---

# 38. O timestep importa tanto quanto o integrador

Você pode ter o melhor integrador do mundo e ainda estragar tudo usando:

```
dt = tempoDoFrame
```

com valores variáveis.

Fiedler mostra que variação do timestep muda o comportamento da simulação e pode causar desde mudança sutil no “feeling” até instabilidade e objetos rápidos atravessando superfícies. [Gaffer On Games](https://gafferongames.com/post/fix_your_timestep/)

---

# 39. Fixed timestep

Escolha:

```
physicsDt = 1 / physicsHz
```

Exemplo:

```
60 Hz  -> 0.0166667 s
120 Hz -> 0.0083333 s
240 Hz -> 0.0041667 s
```

Box2D recomenda timestep fixo e usa 1/60 s como exemplo típico, além de permitir substeps. [GitHub](https://github.com/erincatto/box2d/blob/main/docs/simulation.md?utm_source=chatgpt.com)

Para seu jogo de bolas eu começaria com:

\[ \boxed{ 120\,Hz } \]

ou:

\[ dt=\frac1{120} \approx0.008333s. \]

60 Hz provavelmente funcionará em muitos casos.

Mas 120 Hz dá mais margem para:

- bolas pequenas;
- velocidades altas;
- spin;
- contatos futuros;
- superfícies finas.

---

# 40. Substepping

Você também pode usar:

```
physicsTick = 1 / 60
substeps = 2
```

então internamente:

\[ dt_{sub} = \frac{1/60}{2} = 1/120. \]

Ou:

```
60 Hz
4 substeps
```

resultando em:

\[ 240\,Hz. \]

Box2D usa exatamente esse conceito: timestep principal + subdivisão em passos menores para aumentar a precisão. [Box2D](https://box2d.org/documentation/md_simulation.html?utm_source=chatgpt.com)

---

# 41. Bolas rápidas

Se uma bola possui:

\[ v=50m/s \]

e:

\[ dt=\frac1{60} \]

ela percorre por passo:

\[ \Delta x = vdt = 50\frac1{60} \approx0.833m. \]

Quase um metro entre dois estados.

Em 240 Hz:

\[ 50\frac1{240} \approx0.208m. \]

Ainda são 20 cm.

Portanto:

> diminuir `dt` ajuda contra tunneling, mas não substitui posteriormente Continuous Collision Detection.

Isso ficará para sua camada de colisão.

---

# 42. Accumulator

A arquitetura clássica é:

```
accumulator += frameTime

while accumulator >= fixedDt:
    physicsStep(fixedDt)
    accumulator -= fixedDt
```

Assim:

- render pode estar em 55 FPS;
- física continua em 120 Hz;
- render pode estar em 165 FPS;
- física continua em 120 Hz.

Fiedler popularizou exatamente essa arquitetura. [Gaffer On Games](https://gafferongames.com/post/fix_your_timestep/)

---

# 43. Interpolação gráfica

Depois:

\[ \alpha = \frac{accumulator}{fixedDt}. \]

Para posição:

```
renderPosition =
    lerp(previousPosition, currentPosition, alpha)
```

Para quaternion:

```
renderOrientation =
    slerp(previousOrientation, currentOrientation, alpha)
```

Fiedler recomenda precisamente interpolar estados e usar `slerp` em quaternions para rigid bodies 3D. [Gaffer On Games](https://gafferongames.com/post/fix_your_timestep/)

A física não muda.

Você só cria um estado visual intermediário.

---

# 44. Loop recomendado

```
const fixedDt = 1.0 / 120.0

accumulator = 0

while running:

    newTime = clock()
    frameTime = newTime - previousTime
    previousTime = newTime

    frameTime = min(frameTime, 0.25)

    accumulator += frameTime

    while accumulator >= fixedDt:

        previousPhysicsState = currentPhysicsState

        physicsStep(fixedDt)

        accumulator -= fixedDt

    alpha = accumulator / fixedDt

    renderPosition =
        lerp(
            previous.position,
            current.position,
            alpha
        )

    renderOrientation =
        slerp(
            previous.orientation,
            current.orientation,
            alpha
        )

    render()
```

Também coloque um limite de passos por frame para impedir a chamada **spiral of death**, quando a física demora mais para calcular o tempo que tenta recuperar. [Gaffer On Games](https://gafferongames.com/post/fix_your_timestep/)

Por exemplo:

```
maxPhysicsStepsPerFrame = 8
```

---

# 45. Unidades físicas

Minha recomendação é bem simples:

```
comprimento = metro
massa       = kg
tempo       = segundo
ângulo      = radiano
velocidade  = m/s
omega       = rad/s
força       = newton
torque      = N·m
```

Ou seja:

\[ 1\ gameUnit=1m. \]

Unity também utiliza como referência física a escala aproximada de uma unidade por metro; sua documentação alerta que escalas irreais alteram visualmente o comportamento da física. [Documentação Unity](https://docs.unity.com/en-us/engine/6000.0/script-reference/unityengine/rigidbody?utm_source=chatgpt.com)

PhysX permite outras unidades desde que tudo permaneça consistente, mas exige ajustar suas escalas/tolerâncias de acordo com a unidade utilizada. [NVIDIA Omniverse](https://nvidia-omniverse.github.io/PhysX/physx/5.8.0/docs/API.html?utm_source=chatgpt.com)

---

# 46. Se o render usar outra unidade

Suponha:

\[ 1m=100\,GU. \]

Então:

\[ x_{GU}=100x_m. \]

Velocidade:

\[ v_{GU}=100v_{m/s}. \]

Aceleração:

\[ a_{GU}=100a_{m/s^2}. \]

Então a gravidade seria:

\[ g=-980.665\,GU/s^2. \]

Mas eu evitaria isso na física.

Use:

```
Physics:
1 unit = 1 meter
```

e faça a conversão apenas quando enviar transformações ao renderer.

---

# 47. Conservação do momento linear

Para vários corpos:

\[ \boxed{ \mathbf P_{total} = \sum_i m_i\mathbf v_i } \]

Se:

\[ \sum\mathbf F_{external}=0 \]

então:

\[ \frac{d\mathbf P_{total}}{dt}=0. \]

Logo:

```
Pcurrent - Pinitial
```

é uma excelente medida de erro do motor.

---

# 48. Conservação do momento angular

Para um único corpo em torno de seu COM:

\[ \boxed{ \mathbf L = \mathbf I\boldsymbol\omega } \]

Para um sistema inteiro em relação a uma origem \(O\):

\[ \boxed{ \mathbf L_{total} = \sum_i [ (\mathbf x_i-\mathbf O) \times m_i\mathbf v_i + \mathbf I_i\boldsymbol\omega_i ] } \]

O primeiro termo é momento angular orbital.

O segundo é spin.

Sem torque externo:

\[ \dot{\mathbf L}=0. \]

---

# 49. Energia cinética linear

\[ \boxed{ K_{linear} = \frac12mv^2 } \]

ou:

\[ K_{linear} = \frac12m\mathbf v\cdot\mathbf v. \]

---

# 50. Energia cinética rotacional

\[ \boxed{ K_{rot} = \frac12 \boldsymbol\omega^T \mathbf I \boldsymbol\omega } \]

Para uma esfera isotrópica:

\[ K_{rot} = \frac12I\omega^2. \]

---

# 51. Energia potencial gravitacional

Com eixo vertical \(y\):

\[ \boxed{ U=mgy } \]

ou genericamente:

\[ \boxed{ U=-m\mathbf g\cdot\mathbf x. } \]

Então:

\[ E= K_{linear} + K_{rot} + U. \]

Sem dissipação nem trabalho externo:

\[ E\approx constante. \]

O `≈` é proposital porque um integrador numérico não necessariamente conserva energia exatamente.

---

# 52. Detectando drift

Registre:

```
initialEnergy
currentEnergy

initialMomentum
currentMomentum

initialAngularMomentum
currentAngularMomentum
```

Erro relativo:

\[ \boxed{ e_E = \frac{E(t)-E(0)} {\max(|E(0)|,\epsilon)} } \]

O mesmo para momento.

Faça gráficos ao longo de:

```
10 s
100 s
1000 s
```

Um erro pequeno que oscila é geralmente bem melhor que um erro que cresce sempre na mesma direção.

---

# 53. Como distinguir dissipação física de erro numérico

Suponha que você ainda não tenha:

- drag;
- damping;
- atrito;
- colisão inelástica.

Então o sistema de teste deveria conservar energia.

Se:

```
E = 100 J
99 J
98 J
97 J
96 J
```

seu integrador está dissipando energia.

Se:

```
100
100.1
99.9
100.15
99.95
```

isso é muito mais característico de erro limitado.

Se:

```
100
101
104
110
130
```

tem crescimento artificial de energia.

Esse é um dos problemas típicos de integradores explícitos inadequados.

---

# 54. Quatro testes que eu criaria antes das colisões

## Teste A — movimento sem forças

```
force = 0
torque = 0
```

Esperado:

\[ v=constante \]\[ P=constante \]\[ L=constante \]\[ K=constante. \]

---

## Teste B — queda livre

\[ a=g. \]

Solução analítica:

\[ v(t)=v_0+gt \]\[ x(t)=x_0+v_0t+\frac12gt^2. \]

Compare motor e solução exata.

---

## Teste C — esfera girando no espaço

```
torque = 0
```

Esfera isotrópica:

\[ \omega=constante. \]

Verifique:

```
|q| = 1
```

\[ K_{rot}=constante. \]

---

## Teste D — bowling ball assimétrica no espaço

Sem torque:

\[ L=constante. \]

Mas:

\[ \omega \]

pode variar.

Esse teste identifica imediatamente se seu motor está confundindo velocidade angular com momento angular.

---

# 55. Estrutura `RigidBody`

Eu usaria algo deste tipo:

```
RigidBody
{
    // Transform físico
    Vec3 position
    Quaternion orientation

    // Velocidades
    Vec3 linearVelocity
    Vec3 angularVelocity

    // Opcional, mas recomendado para corpos anisotrópicos
    Vec3 angularMomentum

    // Acumuladores
    Vec3 forceAccumulator
    Vec3 torqueAccumulator

    // Massa
    float mass
    float inverseMass

    // Inércia em body space
    Mat3 inertiaTensor
    Mat3 inverseInertiaTensor

    // Inércia derivada em world space
    Mat3 inertiaTensorWorld
    Mat3 inverseInertiaTensorWorld

    // Geometria/massa
    Vec3 centerOfMass

    // Estado derivado/debug
    Vec3 linearAcceleration
}
```

A arquitetura lembra diretamente a estrutura proposta por Baraff e as estruturas encontradas em Bullet e Jolt. [CMU School of Computer Science](https://www.cs.cmu.edu/~baraff/sigcourse/notesd1.pdf)

---

# 56. Onde fica o centro de massa?

Eu recomendo que:

```
position
```

seja **a posição mundial do centro de massa**.

Então:

\[ \mathbf x=COM_{world}. \]

Isso simplifica todas as equações.

O campo:

```
centerOfMass
```

pode representar o offset local entre:

```
mesh origin
```

e:

```
physics COM
```

Para uma esfera normal:

```
centerOfMass = (0,0,0)
```

Baraff também escolhe body space com o centro de massa na origem para simplificar toda a formulação. [CMU School of Computer Science](https://www.cs.cmu.edu/~baraff/sigcourse/notesd1.pdf)

---

# 57. `addForce()`

```
function addForce(F):
    forceAccumulator += F
```

Fisicamente:

\[ F_{total}\leftarrow F_{total}+F. \]

Nenhum torque se a força for tratada como aplicada diretamente no COM.

---

# 58. `addForceAtPoint()`

```
function addForceAtPoint(F, worldPoint):

    forceAccumulator += F

    r = worldPoint - position

    torqueAccumulator += cross(r, F)
```

Porque:

\[ \boxed{ \tau=r\times F } \] :chatgpt-content-reference{index="43"} --- # 59. `addTorque()` ```text function addTorque(torque): torqueAccumulator += torque ``` Equivale a: \[ \tau_{total} \leftarrow \tau_{total} + \tau. \]

---

# 60. `applyImpulse()`

```
function applyImpulse(J):

    if inverseMass == 0:
        return

    linearVelocity += J * inverseMass
```

Porque:

\[ \Delta v = \frac Jm. \]

---

# 61. `applyImpulseAtPoint()`

Mesmo não estando na lista original, eu incluiria desde já:

```
function applyImpulseAtPoint(J, point):

    linearVelocity += J * inverseMass

    r = point - position

    angularImpulse = cross(r, J)

    angularVelocity +=
        inverseInertiaTensorWorld *
        angularImpulse
```

PhysX usa exatamente essa separação: impulso linear altera velocidade linear e \(r\times J\) passa pelo tensor inverso para gerar a alteração angular. [GitHub](https://github.com/NVIDIAGameWorks/PhysX/blob/4.1/physx/source/physxextensions/src/ExtRigidBodyExt.cpp?utm_source=chatgpt.com)

Depois essa função será central para colisões.

---

# 62. `applyAngularImpulse()`

\[ \Delta L=J_\omega. \]

Portanto:

```
function applyAngularImpulse(Jangular):

    angularVelocity +=
        inverseInertiaTensorWorld *
        Jangular
```

Para um modo baseado em momento angular:

```
angularMomentum += Jangular
angularVelocity =
    inverseInertiaTensorWorld *
    angularMomentum
```

---

# 63. `updateInertiaTensor()`

```
function updateInertiaTensor():

    R = orientation.toMatrix3()

    inertiaTensorWorld =
        R *
        inertiaTensor *
        transpose(R)

    inverseInertiaTensorWorld =
        R *
        inverseInertiaTensor *
        transpose(R)
```

É diretamente a transformação derivada por Baraff. [CMU School of Computer Science](https://www.cs.cmu.edu/~baraff/sigcourse/notesd1.pdf)

Para uma esfera isotrópica isso poderia ser otimizado porque:

\[ R(I_sI)R^T = I_sI. \]

Ou seja, nem precisa atualizar.

---

# 64. `integrateLinear()`

## Semi-implicit Euler

```
function integrateLinear(dt, gravity):

    if inverseMass == 0:
        return

    linearAcceleration =
        gravity +
        forceAccumulator * inverseMass

    linearVelocity +=
        linearAcceleration * dt

    position +=
        linearVelocity * dt
```

Essa deve ser sua implementação inicial.

---

# 65. `integrateAngular()` — esfera isotrópica

```
function integrateAngular(dt):

    angularAcceleration =
        inverseInertiaTensorWorld *
        torqueAccumulator

    angularVelocity +=
        angularAcceleration * dt

    integrateOrientation(dt)
```

Nesse caso:

\[ \alpha=I^{-1}\tau \]

é fisicamente suficiente.

---

# 66. `integrateAngular()` — tensor geral

Versão mais correta:

```
Iomega =
    inertiaTensorWorld *
    angularVelocity

gyro =
    cross(
        angularVelocity,
        Iomega
    )

angularAcceleration =
    inverseInertiaTensorWorld *
    (
        torqueAccumulator - gyro
    )

angularVelocity +=
    angularAcceleration * dt
```

Ou:

\[ \boxed{ \alpha= I^{-1} [ \tau-\omega\times(I\omega) ] } \]

Para bowling ball eu usaria esta ou integração de momento angular.

---

# 67. Integrando orientação

Minha versão seria:

```
function integrateOrientation(dt):

    speed = length(angularVelocity)

    if speed < epsilon:
        return

    angle = speed * dt

    axis = angularVelocity / speed

    dq = quaternionFromAxisAngle(
        axis,
        angle
    )

    orientation =
        normalize(
            dq * orientation
        )
```

Isso é próximo da abordagem de exponential map encontrada na implementação de referência do Bullet. [GitHub](https://github.com/bulletphysics/bullet3/blob/master/examples/Tutorial/Tutorial.cpp?utm_source=chatgpt.com)

---

# 68. `clearForces()`

```
function clearForces():

    forceAccumulator = Vec3(0)
    torqueAccumulator = Vec3(0)
```

Chame ao final de cada substep.

Uma força contínua deve ser reaplicada no próximo passo.

Isso distingue perfeitamente:

```
Force
```

de:

```
Impulse
```

---

# 69. Physics step completo

Uma primeira versão ficaria assim:

```
function physicsStep(dt):

    for body in rigidBodies:

        if body.inverseMass == 0:
            continue

        body.updateInertiaTensor()

        // ----------------------
        // Linear
        // ----------------------

        a =
            gravity +
            body.forceAccumulator *
            body.inverseMass

        body.linearVelocity +=
            a * dt

        // ----------------------
        // Angular
        // ----------------------

        Iomega =
            body.inertiaTensorWorld *
            body.angularVelocity

        gyro =
            cross(
                body.angularVelocity,
                Iomega
            )

        alpha =
            body.inverseInertiaTensorWorld *
            (
                body.torqueAccumulator -
                gyro
            )

        body.angularVelocity +=
            alpha * dt

        // ----------------------
        // Positions
        // semi-implicit Euler
        // ----------------------

        body.position +=
            body.linearVelocity * dt

        // ----------------------
        // Orientation
        // ----------------------

        integrateQuaternion(
            body.orientation,
            body.angularVelocity,
            dt
        )

        body.orientation =
            normalize(body.orientation)

        // Orientation mudou:
        body.updateInertiaTensor()

        // ----------------------
        // Reset
        // ----------------------

        body.clearForces()
```

Para suas bolas comuns você pode desligar `gyro` quando:

```
Ixx == Iyy == Izz
```

porque matematicamente ele já será zero.

---

# 70. Uma otimização muito boa para suas bolas

Você pode criar dois modos:

```
InertiaMode.ISOTROPIC
InertiaMode.TENSOR
```

### ISOTROPIC

```
float inertia
float inverseInertia
```

e:

```
angularAcceleration =
    torque * inverseInertia
```

Sem matriz por frame.

Use para:

- futebol;
- futsal;
- vôlei;
- tênis;
- ping-pong;
- basquete;
- baseball;
- softball;
- SuperBall;
- golf ball, inicialmente.

### TENSOR

```
Mat3 inertiaTensor
Mat3 inverseInertiaTensor
```

Use para:

- bowling ball;
- qualquer esfera internamente assimétrica;
- objetos futuros que não sejam esféricos.

---

# 71. Arquitetura final que eu usaria

```
PhysicsWorld
│
├── fixedDt
├── accumulator
├── gravity
├── bodies[]
│
└── step()
     │
     ├── accumulateExternalForces()
     │
     ├── updateInertiaTensor()
     │
     ├── integrateVelocities()
     │   ├── linear
     │   └── angular
     │
     ├── futureCollisionDetection()
     ├── futureConstraintSolver()
     │
     ├── integrateTransforms()
     │   ├── position
     │   └── quaternion
     │
     ├── normalizeOrientation()
     ├── updateInertiaTensor()
     └── clearForces()
```

Mais tarde você encaixa:

```
collision
COR
static friction
dynamic friction
rolling resistance
drag
Magnus
spin decay
surface model
```

sem precisar reescrever a dinâmica central.

---

# 72. O núcleo matemático mínimo

Se eu reduzisse toda essa pesquisa ao coração do seu motor, seria isto:

## Linear

### LEI FÍSICA

\[ \dot x=v \]\[ \dot v=\frac Fm \]

### MÉTODO NUMÉRICO

\[ v_{n+1} = v_n+\frac{F_n}{m}\Delta t \]\[ x_{n+1} = x_n+v_{n+1}\Delta t \]

---

## Angular

### LEI FÍSICA

\[ L=I\omega \]\[ \dot L=\tau \]\[ \tau=r\times F \]\[ I_{world} = RI_{body}R^T \]

e:

\[ \dot q = \frac12[0,\omega]q. \]

### MÉTODO NUMÉRICO

Para esfera:

\[ \omega_{n+1} = \omega_n+ I^{-1}\tau\Delta t. \]

Depois:

\[ q_{n+1} \approx \Delta q(\omega_{n+1}\Delta t)q_n. \]

Finalmente:

\[ q_{n+1} \leftarrow \frac{q_{n+1}} {\|q_{n+1}\|}. \]

---

# 73. Minha configuração inicial para seu projeto

Eu começaria literalmente assim:

```
physicsHz            = 120 Hz
fixedDt              = 1 / 120 s

integrator           = SemiImplicitEuler

orientation          = Quaternion

lengthUnit           = meter
massUnit             = kg
timeUnit             = second

gravity              = (0, -9.80665, 0)

linearState:
    position
    linearVelocity

angularState:
    orientation
    angularVelocity

forces:
    forceAccumulator
    torqueAccumulator

mass:
    mass
    inverseMass

inertia:
    bodyTensor
    inverseBodyTensor
    inverseWorldTensor

render:
    interpolatedPosition
    interpolatedOrientation
```

E criaria suporte desde já para:

```
isotropicInertia
```

e:

```
anisotropicInertia
```

Isso permite que **todas as bolas que você está pesquisando usem a mesma engine**, inclusive a bola de boliche.

---

# 74. Implementações de referência úteis

O **Bullet** é provavelmente a implementação aberta mais interessante para você estudar agora. Seu `btRigidBody` guarda velocidade linear/angular, massa inversa, tensor inverso mundial, força e torque acumulados; possui integração de velocidade, aplicação de impulsos e tratamento giroscópico. [GitHub](https://github.com/bulletphysics/bullet3/blob/master/src/BulletDynamics/Dynamics/btRigidBody.h?utm_source=chatgpt.com)

O **Jolt Physics** é uma referência moderna particularmente boa para organização de propriedades de massa: usa massa inversa, inércia inversa local, transformação para world space e acumuladores de força/torque. [Jrouwe](https://jrouwe.github.io/JoltPhysics/class_motion_properties.html?utm_source=chatgpt.com)

O **PhysX** é útil para validar fórmulas de impulso: seu código de extensão calcula diretamente

\[ \Delta v=Jm^{-1} \]

e

\[ \Delta\omega = I_{world}^{-1} (r\times J). \] :chatgpt-content-reference{index="49"} E as notas de **Baraff** continuam sendo a melhor ponte entre a matemática e a implementação: seu vetor de estado de corpo rígido contém posição, orientação, momento linear e momento angular, com derivadas determinadas por velocidade, velocidade angular, força e torque. :chatgpt-content-reference{index="50"} --- ## Fontes principais para continuar estudando - **David Baraff, _Rigid Body Simulation I — Unconstrained Rigid Body Dynamics_, SIGGRAPH 1997** — é a fonte que eu colocaria como referência matemática principal do seu motor. [Notas de rigid-body dynamics de Baraff](https://www.cs.cmu.edu/~baraff/sigcourse/notesd1.pdf?utm_source=chatgpt.com) - **David H. Eberly, _Game Physics, 2nd Edition_** — muito completo em dinâmica, quaternions, equações diferenciais e integração numérica. :chatgpt-content-reference{index="52"} - **Ian Millington, _Game Physics Engine Development_** — mais focado na construção prática de uma engine. :chatgpt-content-reference{index="53"} - **Hairer, Lubich & Wanner, _Geometric Numerical Integration_** — referência mais matemática para entender por que Verlet e integradores simpléticos se comportam tão bem no longo prazo. :chatgpt-content-reference{index="54"} - **Ken Shoemake, _Animating Rotation with Quaternion Curves_** — referência clássica de quaternions para computação gráfica. :chatgpt-content-reference{index="55"} - **Bullet Physics** — referência prática open-source de rigid body em tempo real. :chatgpt-content-reference{index="56"} ### Dica Eu faria o próximo levantamento sobre **detecção de colisão geométrica e Continuous Collision Detection separado do solver de resposta**. Para bolas, isso permite construir primeiro `sphere-plane`, `sphere-sphere`, `sphere-triangle/mesh`, TOI/sweep e tunneling; só depois entram COR, impulso normal e atrito. Essa separação vai deixar seu motor muito mais fácil de evoluir. \]