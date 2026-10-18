# Colisão normal entre corpos rígidos para um motor de bolas 3D

Para o seu motor, a arquitetura mais adequada é usar **contato rígido impulsivo** como modelo padrão. Ele é exatamente o tipo de abordagem usada em engines de jogos porque evita integrar forças extremamente grandes durante os poucos milissegundos de um impacto real.

A base teórica clássica aparece nas notas de rigid-body dynamics de Baraff/Witkin, no trabalho de Mirtich & Canny sobre simulação baseada em impulsos e no survey de Bender, Erleben & Trinkle. Para implementação prática, Box2D/Box2D-Lite, Bullet e PhysX são referências especialmente úteis. [CMU School of Computer Science](https://www.cs.cmu.edu/~baraff/sigcourse/?utm_source=chatgpt.com)

A geometria básica esfera–plano, esfera–esfera, esfera–AABB/OBB e esfera–triângulo é tratada diretamente em _Real-Time Collision Detection_, de Christer Ericson. _Game Physics Engine Development_, de Ian Millington, cobre geração de contatos, impulso, rotação, interpenetração, resting contacts e estabilidade em sequência quase exatamente igual à que você precisa. [Elsevier Shop](https://shop.elsevier.com/books/real-time-collision-detection/ericson/978-1-55860-732-3?utm_source=chatgpt.com)

---

# 1. Separação conceitual

Antes das equações, vale fixar quatro camadas.

|Camada|O que representa|
|---|---|
|**LEI FÍSICA**|conservação de momento + relação de restituição|
|**MODELO DE CONTATO**|colisão tratada como impulso instantâneo|
|**MÉTODO NUMÉRICO**|solver iterativo, Baumgarte, split impulse, projection etc.|
|**APROXIMAÇÃO PARA JOGO**|COR tabelado, threshold, slop, sleep, substeps etc.|

Isso é importante porque coisas como `restitutionThreshold`, `penetrationSlop` ou Baumgarte **não são leis físicas**. São mecanismos numéricos para tornar a simulação robusta.

---

# 2. Convenção que vou usar

Considere dois corpos:

```
bodyA
bodyB
```

e uma normal:

```
n
```

unitária e apontando:

```
A → B
```

No ponto de contato:

\[ \mathbf r_A = \mathbf p-\mathbf x_A \]\[ \mathbf r_B = \mathbf p-\mathbf x_B \]

onde:

- `p` = ponto de contato;
- `xA`, `xB` = centros de massa.

Defina:

\[ w_A = \frac{1}{m_A} \]\[ w_B = \frac{1}{m_B} \]

como inverse mass.

Para corpo estático:

\[ w=0 \]

e também:

\[ I^{-1}=0 \]

no solver.

Isso equivale numericamente a massa e inércia infinitas.

---

# 3. Detecção geométrica

## 3.1 Esfera–plano

Considere um plano:

\[ \mathbf n_p\cdot\mathbf x=d \]

com:

\[ |\mathbf n_p|=1 \]

e centro da esfera:

\[ \mathbf c \]

raio:

\[ R \]

A distância assinada do centro ao plano é:

\[ s=\mathbf n_p\cdot\mathbf c-d \]

Para uma esfera no lado positivo do plano:

\[ s>R \]

significa sem contato.

Contato quando:

\[ s\le R \]

Profundidade de penetração:

\[ \delta=R-s \]

O ponto projetado sobre o plano:

\[ \mathbf p_{plane} = \mathbf c-s\mathbf n_p \]

O ponto da esfera em direção ao plano:

\[ \mathbf p_{sphere} = \mathbf c-R\mathbf n_p \]

Para `A = esfera` e `B = plano`, usando nossa convenção A→B:

\[ \mathbf n=-\mathbf n_p \]

Então um impulso `-jn` aplicado à esfera empurra a bola para fora do plano.

Ericson usa exatamente a distância assinada ao plano como base para o teste esfera–plano. [StudyLib](https://studylib.net/doc/27511141/real-time-collision-detection?utm_source=chatgpt.com)

### Para o motor

Você pode usar simplesmente:

```
contactPoint = pPlane
```

ou guardar dois anchors:

```
pointA = pSphere
pointB = pPlane
```

A segunda opção é melhor para um solver genérico.

---

# 4. Esfera–esfera

Esta é ainda mais simples.

Centros:

\[ \mathbf c_A,\mathbf c_B \]

raios:

\[ R_A,R_B \]

Calcule:

\[ \mathbf d=\mathbf c_B-\mathbf c_A \]

Distância:

\[ D=|\mathbf d| \]

Existe colisão quando:

\[ D<R_A+R_B \]

ou contato quando:

\[ D\le R_A+R_B \]

Normal:

\[ \boxed{ \mathbf n= \frac{\mathbf c_B-\mathbf c_A} {|\mathbf c_B-\mathbf c_A|} } \]

Penetração:

\[ \boxed{ \delta=R_A+R_B-D } \]

Ponto na esfera A:

\[ \mathbf p_A = \mathbf c_A+R_A\mathbf n \]

Ponto na esfera B:

\[ \mathbf p_B = \mathbf c_B-R_B\mathbf n \]

Você pode usar:

\[ \mathbf p=\frac{\mathbf p_A+\mathbf p_B}{2} \]

como ponto representativo do manifold.

Essa geometria é uma das primitivas básicas de detecção apresentadas por Ericson. [Elsevier Shop](https://shop.elsevier.com/books/real-time-collision-detection/ericson/978-1-55860-732-3?utm_source=chatgpt.com)

### Caso degenerado

Se:

\[ D\approx0 \]

a normal não pode ser obtida dividindo por `D`.

Use, nesta ordem:

1. normal do frame anterior;
2. direção da velocidade relativa;
3. um eixo fallback arbitrário.

---

# 5. Esfera–AABB

Para uma caixa alinhada aos eixos:

```
box.min
box.max
```

e centro da esfera:

```
c
```

encontre o ponto da caixa mais próximo da esfera:

\[ q_x=clamp(c_x,min_x,max_x) \]\[ q_y=clamp(c_y,min_y,max_y) \]\[ q_z=clamp(c_z,min_z,max_z) \]

Então:

\[ \mathbf q=(q_x,q_y,q_z) \]

Calcule:

\[ \mathbf d=\mathbf q-\mathbf c \]\[ D=|\mathbf d| \]

Existe contato se:

\[ D\le R \]

Normal:

\[ \mathbf n=\frac{\mathbf d}{D} \]

Penetração:

\[ \delta=R-D \]

e:

```
contactPoint = q
```

Esse método de closest point é justamente a abordagem recomendada para sphere–AABB em _Real-Time Collision Detection_. [R-5](https://www.r-5.org/files/books/computers/algo-list/realtime-3d/Christer_Ericson-Real-Time_Collision_Detection-EN.pdf?utm_source=chatgpt.com)

---

# 6. Esfera–OBB

Para uma caixa rotacionada, não é necessário inventar outro algoritmo.

Transforme o centro da esfera para o espaço local da caixa:

\[ c_{local}=R_B^T(c-x_B) \]

faça o mesmo teste AABB:

```
qLocal = clamp(cLocal, -halfExtent, +halfExtent)
```

e volte:

\[ q_{world} = x_B+R_Bq_{local} \]

Depois:

\[ d=q_{world}-c \]

e o restante é idêntico.

Ericson trata AABB e OBB dessa forma de closest-point. [Elsevier Shop](https://shop.elsevier.com/books/real-time-collision-detection/ericson/978-1-55860-732-3?utm_source=chatgpt.com)

---

# 7. Esfera contra superfície arbitrária

O padrão geral é muito útil:

> encontre o ponto da superfície mais próximo do centro da esfera.

Para triângulo:

```
q = closestPointTriangle(c, triangle)
```

depois:

\[ d=q-c \]

e:

\[ |d|\le R \]

indica contato.

Isso permite reaproveitar praticamente todo o seu código para:

```
Sphere × AABB
Sphere × OBB
Sphere × Triangle
Sphere × Mesh
```

mudando apenas:

```
closestPoint(...)
```

O livro de Ericson dedica testes separados a sphere–AABB, sphere–OBB e sphere–triangle exatamente seguindo essa ideia. [Elsevier Shop](https://shop.elsevier.com/books/real-time-collision-detection/ericson/978-1-55860-732-3?utm_source=chatgpt.com)

---

# 8. Velocidade no ponto de contato

Agora começa a física do corpo rígido.

A velocidade de um ponto de um corpo não é necessariamente igual à velocidade do seu centro de massa.

Para A:

\[ \boxed{ \mathbf v_{A,p} = \mathbf v_A+ \boldsymbol\omega_A\times\mathbf r_A } \]

Para B:

\[ \boxed{ \mathbf v_{B,p} = \mathbf v_B+ \boldsymbol\omega_B\times\mathbf r_B } \]

Então a velocidade relativa no contato é:

\[ \boxed{ \mathbf v_{rel} = \mathbf v_{B,p}-\mathbf v_{A,p} } \]

A componente normal:

\[ \boxed{ v_n=\mathbf v_{rel}\cdot\mathbf n } \]

O Box2D atual inclusive mantém a velocidade normal pré-solve do contato e documenta que ela é negativa quando os corpos estão se aproximando. [GitHub](https://github.com/erincatto/box2d/blob/main/include/box2d/collision.h?utm_source=chatgpt.com)

---

# 9. Aproximando ou separando?

Com nossa convenção:

\[ v_n<0 \]

significa:

> corpos aproximando-se.

Enquanto:

\[ v_n>0 \]

significa:

> corpos separando-se.

E:

\[ v_n\approx0 \]

indica contato aproximadamente estacionário.

Portanto:

```
if (vn >= 0)
    não aplicar restituição
```

É extremamente importante.

Senão você pode aplicar um segundo impulso quando os objetos já estão saindo do contato e **adicionar energia artificial**.

Para robustez:

```
if (vn >= -velocitySlop)
    tratar como resting/separating
```

---

# 10. LEI FÍSICA — conservação de momento

Suponha um impulso:

\[ \mathbf J=j\mathbf n \]

No corpo A aplicamos:

\[ -\mathbf J \]

e em B:

\[ +\mathbf J \]

Portanto:

\[ \Delta\mathbf p_A=-\mathbf J \]\[ \Delta\mathbf p_B=+\mathbf J \]

Somando:

\[ \Delta\mathbf p_A+\Delta\mathbf p_B=0 \]

Logo:

\[ \boxed{ \mathbf p_{total}'=\mathbf p_{total} } \]

Essa é a conservação de momento linear.

É a base física do solver impulsivo. Mirtich & Canny desenvolveram uma abordagem inteira de simulação de corpos rígidos baseada na aplicação desses impulsos de colisão. [People EECS Berkeley](https://people.eecs.berkeley.edu/~jfc/mirtich/publications.html?utm_source=chatgpt.com)

---

# 11. Impulso linear

As novas velocidades lineares são:

\[ \boxed{ \mathbf v_A' = \mathbf v_A-w_A\mathbf J } \]\[ \boxed{ \mathbf v_B' = \mathbf v_B+w_B\mathbf J } \]

ou:

\[ \mathbf v_A' = \mathbf v_A-\frac{j}{m_A}\mathbf n \]\[ \mathbf v_B' = \mathbf v_B+\frac{j}{m_B}\mathbf n \]

---

# 12. Impulso angular

Se o contato estiver fora do centro de massa:

\[ \Delta\mathbf L_A = \mathbf r_A\times(-\mathbf J) \]

e:

\[ \Delta\boldsymbol\omega_A = -I_A^{-1} (\mathbf r_A\times\mathbf J) \]

Para B:

\[ \boxed{ \Delta\boldsymbol\omega_B = I_B^{-1} (\mathbf r_B\times\mathbf J) } \]

É exatamente por isso que engines permitem aplicar impulso em um ponto e não apenas no centro: um impulso fora do COM modifica também a velocidade angular. A API do Box2D documenta explicitamente esse comportamento. [GitHub](https://github.com/erincatto/box2d/blob/main/include/box2d/box2d.h?utm_source=chatgpt.com)

---

# 13. COR — definição física

O coeficiente de restituição normal é definido por:

\[ \boxed{ e= -\frac{v_{n,after}} {v_{n,before}} } \]

ou:

\[ \boxed{ v_{n,after} = -e\,v_{n,before} } \]

Como antes da colisão:

\[ v_{n,before}<0 \]

então depois de um rebote:

\[ v_{n,after}>0 \]

Para o modelo normal passivo tradicional:

\[ 0\le e\le1 \]

onde:

|COR|significado|
|---|---|
|`0`|colisão totalmente inelástica na direção normal|
|`0.5`|velocidade relativa normal de saída = metade da entrada|
|`1`|perfeitamente elástica no modelo|

Box2D e PhysX normalmente trabalham nesse intervalo para materiais de jogo. [GitHub](https://github.com/erincatto/box2d/blob/main/docs/simulation.md?utm_source=chatgpt.com)

---

# 14. COR não significa porcentagem de energia

Isso é importante.

Se:

\[ e=0.8 \]

não significa que 80% da energia foi preservada.

Como energia depende de:

\[ v^2 \]

temos, para um impacto normal simples:

\[ \frac{E_{after}}{E_{before}} = e^2 \]

Portanto:

\[ e=0.8 \]

resulta aproximadamente em:

\[ 0.8^2=0.64 \]

ou 64% da energia normal relativa.

A fração dissipada é:

\[ \boxed{ 1-e^2 } \]

---

# 15. Derivação do impulso para massas pontuais

Inicialmente ignore rotação.

Temos:

\[ v_n' = v_n+ j(w_A+w_B) \]

Pela restituição:

\[ v_n'=-ev_n \]

Logo:

\[ -ev_n = v_n+j(w_A+w_B) \]

Então:

\[ j(w_A+w_B) = -(1+e)v_n \]

e finalmente:

\[ \boxed{ j= -\frac{(1+e)v_n} {w_A+w_B} } \]

ou:

\[ \boxed{ j= -\frac{(1+e)v_n} {\frac1{m_A}+\frac1{m_B}} } \]

---

# 16. Effective mass

Defina:

\[ \boxed{ m_{eff} = \frac1{w_A+w_B} } \]

então:

\[ \boxed{ j=-(1+e)v_n\,m_{eff} } \]

Para duas partículas:

\[ m_{eff} = \frac{m_A m_B} {m_A+m_B} \]

Essa é justamente a massa reduzida da colisão.

---

# 17. Bola contra corpo estático

Para B estático:

\[ w_B=0 \]

Então:

\[ m_{eff} = \frac1{w_A} = m_A \]

Portanto:

\[ \boxed{ j=-(1+e)m_Av_n } \]

Depois:

\[ v_{A,n}' = -e\,v_{A,n} \]

para uma parede estática.

Exemplo conceitual:

```
entrada:  10 m/s
COR:      0.8

saída:     8 m/s
```

na direção normal oposta.

---

# 18. Bola contra corpo móvel

Agora:

\[ w_A>0 \]

e:

\[ w_B>0 \]

Então:

\[ j= -\frac{(1+e)v_n} {w_A+w_B} \]

A:

\[ v_A' = v_A-w_Aj n \]

B:

\[ v_B' = v_B+w_Bj n \]

Corpos mais leves sofrem maior alteração de velocidade porque:

\[ \Delta v=\frac{J}{m} \]

---

# 19. Bola–bola

Para duas esferas cujo contato está na linha dos centros:

\[ r_A\times n=0 \]\[ r_B\times n=0 \]

Portanto a colisão normal **não altera a rotação**.

Isso significa que a colisão normal entre bolas pode usar simplesmente:

\[ \boxed{ m_{eff} = \frac{m_A m_B} {m_A+m_B} } \]

e:

\[ \boxed{ j=-(1+e)v_n \frac{m_A m_B} {m_A+m_B} } \]

Depois:

\[ v_A'=v_A-\frac{j}{m_A}n \]\[ v_B'=v_B+\frac{j}{m_B}n \]

---

# 20. Massas diferentes

Se uma bola muito leve atingir uma muito pesada:

```
mA << mB
```

então aproximadamente:

\[ m_{eff}\approx m_A \]

A bola pesada muda pouco de velocidade.

Se:

\[ m_A=m_B \]

e:

\[ e=1 \]

num impacto perfeitamente alinhado, elas trocam suas componentes normais de velocidade.

Isso permite naturalmente coisas como:

```
ping-pong × boliche
tênis × basquete
baseball × futebol
superball × boliche
```

sem criar equações especiais para cada combinação.

---

# 21. Effective mass 3D genérica

Agora vem a fórmula importante para o seu **solver reutilizável**.

Temos:

\[ r_A=p-x_A \]\[ r_B=p-x_B \]

e tensors de inércia inversos em world-space:

\[ I_A^{-1} \]\[ I_B^{-1} \]

Defina a inverse effective mass normal:

\[ \boxed{ K_n= w_A+w_B+ \mathbf n\cdot \left[ \left( I_A^{-1} (\mathbf r_A\times\mathbf n) \right) \times\mathbf r_A + \left( I_B^{-1} (\mathbf r_B\times\mathbf n) \right) \times\mathbf r_B \right] } \]

Então:

\[ \boxed{ m_{eff}=\frac1{K_n} } \]

E:

\[ \boxed{ j=-(1+e)v_n\,m_{eff} } \]

Essa é a versão 3D que você quer.

A mesma estrutura aparece em solvers de sequential impulses. O Box2D-Lite, por exemplo, pré-computa `massNormal` incluindo inverse mass e contribuição da inércia em função do braço `r`. [GitHub](https://github.com/erincatto/box2d-lite/blob/master/src/Arbiter.cpp?utm_source=chatgpt.com)

---

# 22. Forma matricial

Usando a matriz antissimétrica:

\[ [r]_\times \]

tal que:

\[ [r]_\times x=r\times x \]

a matriz de resposta do contato é:

\[ K= (w_A+w_B)I - [r_A]_\times I_A^{-1}[r_A]_\times - [r_B]_\times I_B^{-1}[r_B]_\times \]

Na direção normal:

\[ \boxed{ K_n=n^TKn } \]

e novamente:

\[ m_{eff}=\frac1{K_n} \]

Essa formulação é especialmente boa se posteriormente você expandir o solver para outras direções de constraint.

---

# 23. Por que a rotação desaparece para a bola?

Numa esfera:

\[ r=Rn \]

Então:

\[ r\times n = Rn\times n = 0 \]

Portanto:

\[ I^{-1}(r\times n)=0 \]

e a contribuição angular desaparece.

Logo uma esfera perfeita em colisão normal tem:

\[ K_n=w_A+w_B \]

mesmo sendo um rigid body 3D.

Isso é uma otimização bem interessante para o seu motor.

---

# 24. Mas um objeto atingido pela bola pode girar

Imagine uma bola batendo na extremidade de uma prancha.

Na esfera:

\[ r_A\times n=0 \]

mas na prancha:

\[ r_B\times n\neq0 \]

Logo:

\[ K_n = w_A+w_B+ n\cdot [ (I_B^{-1}(r_B\times n))\times r_B ] \]

Parte da energia/momento disponível vai causar:

```
translação da prancha
+
rotação da prancha
```

Por isso a **effective mass vista pela bola é menor** do que seria se ela atingisse diretamente o COM.

Esse é exatamente o comportamento desejado em um jogo estilo Besiege.

---

# 25. COR dependente da velocidade

Aqui você fez uma escolha muito boa ao levantar COR em baixa, média e alta velocidade.

Experimentos mostram claramente que COR real pode depender da velocidade de impacto. Labous, Rosato & Dave encontraram regimes diferentes de dissipação para esferas em diferentes velocidades; Ramírez et al. derivaram uma dependência explícita para esferas viscoelásticas; experimentos posteriores também observaram dependências ainda mais complexas. [DOI](https://doi.org/10.1103/PhysRevE.56.5717?utm_source=chatgpt.com)

Portanto:

\[ \boxed{ e=e(v_{impact}) } \]

é muito melhor para suas `BallPhysics` do que assumir obrigatoriamente uma constante universal.

---

# 26. Use velocidade normal, não velocidade total

Calcule:

\[ v_n=v_{rel}\cdot n \]

e:

\[ \boxed{ v_{impact} = \max(0,-v_n) } \]

Não use:

\[ |\mathbf v| \]

Imagine uma bola raspando o chão a:

```
30 m/s horizontalmente
0.2 m/s verticalmente
```

A velocidade total é quase:

```
30 m/s
```

mas o impacto normal é somente:

```
0.2 m/s
```

O COR deve consultar:

```
0.2 m/s
```

não `30 m/s`.

---

# 27. COR constante

O modelo mais barato:

```
e = 0.75
```

É adequado se:

- não existem dados melhores;
- o intervalo de impacto é pequeno;
- diferença perceptual é pequena.

---

# 28. Três faixas

Se seu levantamento fornece:

```
COR_low
COR_medium
COR_high
```

não recomendo simplesmente fazer degraus:

```
if speed < 5:  0.85
if speed < 15: 0.75
else:          0.65
```

Isso cria descontinuidade.

Melhor interpolar.

---

# 29. Interpolação linear

Dados:

```
(v0, e0)
(v1, e1)
```

para:

\[ v_0\le v\le v_1 \]

calcule:

\[ t= \frac{v-v_0} {v_1-v_0} \]

e:

\[ \boxed{ e(v)=e_0+t(e_1-e_0) } \]

Para três pontos:

```
low
medium
high
```

faça interpolação por trechos.

Isso provavelmente já é suficiente para seu jogo indie.

---

# 30. Lookup table

Melhor ainda:

```
restitutionCurve: [
    { speed: 1,  cor: 0.82 },
    { speed: 5,  cor: 0.78 },
    { speed: 15, cor: 0.69 },
    { speed: 30, cor: 0.61 }
]
```

`getRestitution()` encontra os dois pontos que cercam a velocidade e interpola.

Vantagens:

- barato;
- fácil de editar;
- reproduz seus dados experimentais;
- nenhuma função física complicada;
- uma mesma engine serve para todas as bolas.

---

# 31. Curva analítica

Quando houver dados suficientes, você poderá ajustar:

\[ e(v)=f(v) \]

por exemplo:

```
polinômio
exponencial
power law
spline
Padé
```

Mas eu não começaria por aí.

Mesmo a literatura de viscoelasticidade apresenta relações não lineares, como dependências em potências fracionárias da velocidade, então não há razão para presumir uma única forma universal para todas as bolas esportivas. [DOI](https://doi.org/10.1103/PhysRevE.60.4465?utm_source=chatgpt.com)

Para seu jogo:

> tabela + interpolação é a melhor relação precisão/complexidade.

---

# 32. COR da bola ou do par de materiais?

Fisicamente, COR pertence ao **evento de impacto/par de corpos**, não somente à bola.

Uma mesma bola pode apresentar COR diferente contra:

```
madeira
concreto
grama
vidro
outra bola
```

Portanto a arquitetura ideal seria:

```
RestitutionProfile(
    ballMaterial,
    surfaceMaterial
)
```

Exemplo:

```
basketball.restitution["wood"]
basketball.restitution["concrete"]
basketball.restitution["rubber"]
```

Se você não tiver dados do par, pode usar uma regra de mistura.

Box2D, por exemplo, usa atualmente:

\[ e_{pair}=\max(e_A,e_B) \]

por padrão, mas permite um callback personalizado. A própria documentação explica que essa escolha é de engine — não uma lei universal de materiais. [GitHub](https://github.com/erincatto/box2d/blob/main/include/box2d/types.h?utm_source=chatgpt.com)

No seu motor eu usaria:

```
1. dados específicos ball × surface
2. se não existirem → regra de mistura configurável
```

---

# 33. Restitution velocity threshold

Esse parâmetro é fundamental.

Box2D possui explicitamente:

```
restitutionThreshold
```

e colisões abaixo desse limite não recebem bounce; sua documentação também avisa que usar um threshold muito pequeno pode impedir corpos de entrar em sleep. PhysX possui a mesma ideia por meio de `bounceThresholdVelocity`. [Box2D](https://box2d.org/documentation/group__world.html?utm_source=chatgpt.com)

---

# 34. Por que sem threshold a bola pode quicar eternamente?

Imagine:

```
COR = 0.7
```

queda após queda:

```
1.0 m/s
0.70
0.49
0.343
0.240
0.168
0.118
...
```

Matematicamente ela nunca chega exatamente a:

```
0
```

Além disso, a gravidade adiciona velocidade a cada timestep.

Em:

\[ dt=\frac1{60} \]

temos aproximadamente:

\[ g\,dt \approx 9.81/60 \approx0.164\ m/s \]

Portanto até uma bola que deveria estar parada recebe uma pequena velocidade para baixo antes do contato ser resolvido.

Se COR continuar funcionando ali:

```
gravity
↓
contact
↑
bounce
↓
gravity
↑
bounce
...
```

surge jitter.

---

# 35. Threshold duro

Modelo simples:

```
if (impactSpeed < restitutionThreshold)
    restitution = 0
```

ou:

\[ e_{effective}= \begin{cases} 0 & v<v_t\\ e(v) & v\ge v_t \end{cases} \]

É barato e funciona muito bem.

Box2D usa justamente colisões inelásticas em baixas velocidades para evitar jitter. [GitHub](https://github.com/erincatto/box2d/blob/main/docs/simulation.md?utm_source=chatgpt.com)

---

# 36. Transição suave

Para evitar um salto repentino:

```
v0 = começo da transição
v1 = COR completo
```

calcule:

\[ t=smoothstep(v_0,v_1,v) \]

e:

\[ \boxed{ e_{effective} = t\,e(v) } \]

Assim:

```
v < v0      → e = 0
v0...v1     → transição
v > v1      → COR normal
```

Isso é uma **APROXIMAÇÃO PARA JOGO**, não uma lei física.

Mas é excelente para evitar uma mudança visual brusca entre repouso e rebote.

---

# 37. Muito importante: velocidade pré-solve

Em solver iterativo não faça:

```
for iteration:
    e = getRestitution(currentVn)
```

porque o próprio solver altera `vn`.

Você pode acabar criando uma restituição diferente em cada iteração.

Faça:

```
preSolveVn
```

uma vez.

Depois:

\[ impactSpeed = \max(0,-preSolveVn) \]

e mantenha o target de restituição congelado durante a solução do contato.

O Box2D atual guarda justamente uma `normalVelocity` pré-solve no manifold. [GitHub](https://github.com/erincatto/box2d/blob/main/include/box2d/collision.h?utm_source=chatgpt.com)

---

# 38. Target velocity

Uma maneira elegante de implementar restituição é transformar COR numa velocidade normal desejada.

Antes:

\[ v_n<0 \]

Impact speed:

\[ s=-v_n \]

Target:

\[ \boxed{ v_{target}=e(s)s } \]

Então:

\[ j= m_{eff}(v_{target}-v_n) \]

Como:

\[ v_{target}=-ev_n \]

resulta:

\[ j= m_{eff}[-ev_n-v_n] \]\[ \boxed{ j=-(1+e)v_nm_{eff} } \]

mesma fórmula.

Essa implementação fica ótima quando COR depende da velocidade.

---

# 39. Penetração não deve ser confundida com rebote

Seu detector discreto frequentemente encontra:

```
penetrationDepth > 0
```

Isso não significa que a física real permitiria uma bola penetrar o chão.

É erro discreto causado por:

- timestep;
- integração;
- detecção após movimento;
- precisão de ponto flutuante;
- número limitado de iterações.

Então precisamos corrigi-lo.

---

# 40. Penetration slop

Nunca tente eliminar:

```
0.000000000 m
```

de penetração.

Use:

```
penetrationSlop
```

e:

\[ C= \max(\delta-slop,0) \]

Isso impede o solver de perseguir erros minúsculos de ponto flutuante.

O Box2D-Lite clássico, por exemplo, já implementa uma tolerância permitida de penetração antes de gerar bias. [GitHub](https://github.com/erincatto/box2d-lite/blob/master/src/Arbiter.cpp?utm_source=chatgpt.com)

---

# 41. Correção direta de posição

Para bolas, existe uma solução extremamente simples.

Defina:

\[ C=\max(\delta-slop,0) \]

Peso:

\[ W=w_A+w_B \]

Correção:

\[ \lambda_p= \beta_p\frac{C}{W} \]

Então:

\[ x_A' = x_A-w_A\lambda_p n \]\[ x_B' = x_B+w_B\lambda_p n \]

com:

\[ 0<\beta_p\le1 \]

Essa correção não modifica as velocidades.

### Vantagem

Muito barata.

### Problema

Para rigid bodies genéricos, ignora a correção angular correta.

### Para esfera–esfera

É uma solução bem aceitável porque a normal passa pelos centros.

---

# 42. Baumgarte stabilization

Outra solução é converter o erro de posição em velocidade corretiva.

Defina:

\[ C= \max(\delta-slop,0) \]

e:

\[ \boxed{ v_{bias} = \frac{\beta}{dt}C } \]

Então o solver tenta produzir uma velocidade mínima de separação proporcional à penetração.

O método deriva da estabilização proposta originalmente por Baumgarte para reduzir drift de constraints; versões de game physics usam a mesma ideia para erros de contato. [ScienceDirect](https://www.sciencedirect.com/science/article/abs/pii/0045782572900187?utm_source=chatgpt.com)

Box2D-Lite faz essencialmente:

```
bias =
    -biasFactor * inv_dt *
    min(0, separation + allowedPenetration);
```

e usa esse bias no impulso normal. [GitHub](https://github.com/erincatto/box2d-lite/blob/master/src/Arbiter.cpp?utm_source=chatgpt.com)

---

# 43. Problema de Baumgarte

Você está transformando:

```
erro geométrico
```

em:

```
velocidade física
```

Isso pode adicionar energia.

Exemplo:

```
bola entra 2 cm no chão
↓
Baumgarte gera forte velocidade para cima
↓
bola ganha um "mini rebote" artificial
```

Quanto maior:

```
beta
```

mais rapidamente a penetração desaparece, mas maior o risco de:

```
jitter
overshoot
energia artificial
```

---

# 44. Split impulse

Uma solução melhor para jogos é resolver a penetração com um **impulso separado**.

Você mantém:

```
realVelocity
```

e uma espécie de:

```
pseudoVelocity
```

A colisão/restituição modifica:

```
realVelocity
```

A correção de penetração modifica apenas:

```
pseudoVelocity
```

usada para corrigir a posição.

Assim:

```
penetration correction
```

não vira:

```
kinetic energy
```

Bullet implementa explicitamente essa separação entre o impulso de velocidade e `rhsPenetration` quando split impulse está habilitado. [GitHub](https://github.com/bulletphysics/bullet3/blob/master/src/BulletDynamics/ConstraintSolver/btSequentialImpulseConstraintSolver.cpp?utm_source=chatgpt.com)

A documentação do Bullet/Houdini descreve a intenção do método exatamente como separar corpos interpenetrados sem fazê-los “explodir” devido à energia artificial. [SideFX](https://www.sidefx.com/docs/houdini/nodes/sop/rbdbulletsolver?utm_source=chatgpt.com)

---

# 45. Nonlinear Gauss-Seidel / position projection

Outra solução moderna é:

```
1. resolver velocidades;
2. integrar posição;
3. resolver erro geométrico diretamente.
```

Catto descreve isso como alternativa ao Baumgarte. O Box2D historicamente passou a usar position solvers desse tipo para várias situações, e experimentos recentes de Solver2D comparam PGS + Baumgarte, PGS + NGS e outras variantes. [Box2D](https://box2d.org/posts/2024/02/solver2d/?utm_source=chatgpt.com)

---

# 46. Comparação

|Método|Energia artificial|Custo|Simplicidade|Uso|
|---|---|---|---|---|
|correção direta|baixa|muito baixo|excelente|bolas simples|
|Baumgarte|pode adicionar|muito baixo|excelente|solver mínimo|
|split impulse|baixa|baixo|boa|ótimo para jogos|
|NGS position solver|baixa|médio|média|engine mais robusta|

Para seu motor eu escolheria:

> **impulso real para colisão + solver posicional separado para penetração.**

Para começar, correção direta é suficiente.

Depois você pode trocar por split impulse/NGS sem alterar seu `BallPhysics`.

---

# 47. Colisões sucessivas

Considere uma bola caindo.

Primeiro impacto:

\[ v_1 \]

retorno:

\[ e(v_1)v_1 \]

depois outro impacto:

\[ v_2 \]

e:

\[ e(v_2)v_2 \]

Se COR diminuir/aumentar com velocidade, cada salto pode ter uma restituição diferente.

Isso é uma vantagem importante da sua arquitetura:

```
BallPhysics
        ↓
getRestitution(impactSpeed)
        ↓
normal impulse solver
```

O solver não precisa saber:

```
basquete
tênis
golfe
superball
```

Ele só pergunta:

```
qual COR nesta velocidade?
```

---

# 48. Interação entre COR, timestep e penetração

Esses parâmetros não funcionam isoladamente.

Timestep grande:

```
↓
mais movimento por frame
↓
maior penetração
↓
mais correção
↓
maior possibilidade de energia artificial
```

Além disso, impactos muito rápidos podem simplesmente atravessar superfícies finas.

Box2D recomenda timestep fixo e documenta `1/60 s` como valor usual, com substeps para aumentar precisão; também mantém continuous collision para evitar que corpos rápidos atravessem objetos estáticos. [GitHub](https://github.com/erincatto/box2d/blob/main/include/box2d/box2d.h?utm_source=chatgpt.com)

Não é necessário usar exatamente esses números, mas a ideia é importante:

```
fixed timestep
+
substeps quando necessário
+
CCD para objetos muito rápidos
```

---

# 49. Regra prática para timestep de bolas

Observe:

\[ d_{frame}=v\,dt \]

Se:

```
dFrame
```

começa a ficar comparável ao:

```
raio da bola
```

a detecção discreta começa a ficar problemática.

Exemplo:

\[ v=60\,m/s \]\[ dt=1/60 \]

então:

\[ d=1\,m \]

Uma baseball, bola de golfe ou ping-pong poderia atravessar completamente uma parede antes do próximo frame.

Nenhuma fórmula de impulso resolve uma colisão que o detector nunca encontrou.

Para isso existe:

```
CCD / swept sphere
```

Ericson também trata explicitamente moving sphere–plane, moving sphere–sphere e moving sphere–AABB. [Elsevier Shop](https://shop.elsevier.com/books/real-time-collision-detection/ericson/978-1-55860-732-3?utm_source=chatgpt.com)

Isso pode virar um módulo posterior do seu motor.

---

# 50. Resting contact

Quando:

\[ |v_n| \]

fica pequeno e:

\[ \delta \]

também está dentro do slop:

```
COR = 0
```

O solver passa simplesmente a impedir movimento entrando na superfície.

Isso transforma:

```
impact
```

em:

```
resting contact
```

sem continuar produzindo rebotes.

---

# 51. Sleep

Depois que:

```
linearSpeed < threshold
angularSpeed < threshold
```

por algum tempo:

```
body.sleep()
```

Isso:

- elimina microjitter;
- economiza CPU;
- estabiliza objetos parados.

Engines como Box2D usam explicitamente sleeping, e sua própria documentação relaciona um restitution threshold excessivamente baixo com dificuldade de os corpos entrarem em sleep. [Box2D](https://box2d.org/documentation/group__world.html?utm_source=chatgpt.com)

---

# 52. Colisões com vários contatos

Para uma esfera contra plano normalmente existe um único contato.

Mas um objeto complexo pode ter vários.

Solvers de jogos normalmente usam métodos iterativos do tipo:

```
Projected Gauss-Seidel
/
Sequential Impulses
```

O Box2D-Lite é uma implementação didática excelente dessa ideia; Catto o descreve como a versão pequena criada para o tutorial de física da GDC 2006. [GitHub](https://github.com/erincatto/box2d-lite/blob/master/README.md?utm_source=chatgpt.com)

O survey de Bender, Erleben & Trinkle é provavelmente a melhor referência acadêmica única para entender como essas técnicas se relacionam dentro de uma engine moderna. [Wiley Online Library](https://onlinelibrary.wiley.com/doi/10.1111/cgf.12272/abstract?utm_source=chatgpt.com)

---

# 53. Acumulação de impulsos

Num solver iterativo, em vez de simplesmente aplicar:

```
j
```

várias vezes, mantenha:

```
accumulatedNormalImpulse
```

Exemplo:

```
oldJ = accumulatedImpulse

accumulatedImpulse =
    max(0, oldJ + deltaJ)

deltaJ =
    accumulatedImpulse - oldJ
```

Depois aplique somente `deltaJ`.

O clamp:

\[ \lambda_n\ge0 \]

representa o fato de um contato unilateral poder:

```
empurrar
```

mas não:

```
puxar
```

Box2D-Lite implementa exatamente esse accumulated impulse/clamping. [GitHub](https://github.com/erincatto/box2d-lite/blob/master/src/Arbiter.cpp?utm_source=chatgpt.com)

---

# 54. MODELO IMPULSIVO

O modelo que estamos construindo assume:

\[ \Delta t_{impact}\approx0 \]

Em vez de:

\[ F(t) \]

durante o impacto inteiro, usamos:

\[ \boxed{ J=\int F(t)\,dt } \]

e atualizamos imediatamente:

```
velocityBefore
→
velocityAfter
```

Não simulamos explicitamente:

```
compressão
forma deformada
força máxima
tempo de contato
recuperação elástica
```

Isso é precisamente o motivo pelo qual ele é barato.

Mirtich & Canny mostraram que uma simulação inteira de rigid bodies pode ser estruturada ao redor desses impulsos, especialmente para sistemas com contatos que mudam frequentemente. [Sciweavers](https://www.sciweavers.org/publications/impulse-based-simulation-rigid-bodies?utm_source=chatgpt.com)

---

# 55. MODELO DE CONTATO DEFORMÁVEL

Num modelo deformável, existe uma penetração/deformação física:

\[ \delta(t) \]

e força:

\[ F_n=f(\delta,\dot\delta,\ldots) \]

durante um intervalo:

\[ t_c>0 \]

Você passa a simular:

```
rigidez
amortecimento
histerese
deformação
tempo de contato
força máxima
```

A restituição emerge do processo de compressão + recuperação, em vez de ser simplesmente imposta por `COR`.

Esse é o domínio em que posteriormente entram:

```
Hertz
Hunt–Crossley
Lankarani–Nikravesh
etc.
```

---

# 56. Quando o modelo impulsivo deixa de ser suficiente?

Eu mudaria para contato deformável somente quando você realmente precisar observar:

- duração do impacto;
- deformação visível;
- força de pico;
- rigidez dependente de pressão;
- compressão significativa;
- acoplamento entre força e tempo;
- sons baseados em força/contact time;
- materiais muito macios;
- impactos onde o formato temporal da força interessa.

Para:

```
trajetória
quique
colisão
transferência de momento
interação entre bolas
```

o modelo impulsivo é excelente.

Para o jogo indie que você está planejando, eu manteria os dois sistemas separados:

```
RigidImpactModel
SoftContactModel // futuro
```

---

# 57. Estrutura `Contact`

Eu faria um pouco maior que sua proposta:

```
interface Contact {
    bodyA: RigidBody;
    bodyB: RigidBody | null;

    contactPoint: Vec3;
    contactNormal: Vec3;

    rA: Vec3;
    rB: Vec3;

    penetrationDepth: number;

    // congelado antes do solver
    preSolveNormalVelocity: number;
    impactSpeed: number;

    inverseEffectiveMass: number;
    effectiveMass: number;

    restitution: number;
    restitutionTargetVelocity: number;

    normalImpulse: number;
    accumulatedNormalImpulse: number;
}
```

Eu colocaria `preSolveNormalVelocity` porque ela é importante para COR dependente da velocidade.

---

# 58. `RigidBody` mínimo

```
interface RigidBody {
    position: Vec3;
    linearVelocity: Vec3;

    angularVelocity: Vec3;

    inverseMass: number;

    inverseInertiaWorld: Mat3;

    isStatic: boolean;
}
```

Para uma bola:

```
inverseInertiaWorld
```

ainda será necessária em outras interações futuras, mas no impacto normal centrado sua contribuição some.

---

# 59. `detectSphereSphereContact()`

```
function detectSphereSphereContact(A, B):

    d = B.position - A.position

    distSquared = dot(d, d)

    radiusSum = A.radius + B.radius

    if distSquared > radiusSum * radiusSum:
        return noContact

    dist = sqrt(distSquared)

    if dist > epsilon:
        n = d / dist
    else:
        n = previousNormalOrFallback()

    penetration =
        radiusSum - dist

    pointA =
        A.position + n * A.radius

    pointB =
        B.position - n * B.radius

    contactPoint =
        0.5 * (pointA + pointB)

    return Contact(...)
```

Para broad phase você pode inclusive evitar a raiz quadrada até saber que:

\[ d^2\le(R_A+R_B)^2 \]

---

# 60. `detectSpherePlaneContact()`

```
function detectSpherePlaneContact(ball, plane):

    centerDistance =
        dot(plane.normal, ball.position)
        - plane.offset

    if centerDistance > ball.radius:
        return noContact

    penetration =
        ball.radius - centerDistance

    planePoint =
        ball.position
        - plane.normal * centerDistance

    // A = ball, B = plane
    contactNormal =
        -plane.normal

    return Contact(
        point = planePoint,
        normal = contactNormal,
        penetration = penetration
    )
```

---

# 61. `computeRelativeVelocity()`

```
function computeRelativeVelocity(contact):

    A = contact.bodyA
    B = contact.bodyB

    rA =
        contact.point - A.position

    velocityA =
        A.linearVelocity
        + cross(A.angularVelocity, rA)

    if B is static:
        velocityB = (0,0,0)

    else:
        rB =
            contact.point - B.position

        velocityB =
            B.linearVelocity
            + cross(B.angularVelocity, rB)

    relativeVelocity =
        velocityB - velocityA

    normalVelocity =
        dot(relativeVelocity,
            contact.normal)

    return normalVelocity
```

---

# 62. `computeEffectiveMass()`

```
function computeEffectiveMass(contact):

    A = contact.bodyA
    B = contact.bodyB

    n = contact.normal

    rA = contact.point - A.position
    rB = contact.point - B.position

    k =
        A.inverseMass
        + B.inverseMass

    angularA =
        cross(
            A.inverseInertiaWorld
            * cross(rA, n),
            rA
        )

    angularB =
        cross(
            B.inverseInertiaWorld
            * cross(rB, n),
            rB
        )

    k += dot(n, angularA + angularB)

    if k <= epsilon:
        return 0

    return 1 / k
```

Para corpo estático:

```
inverseMass = 0
inverseInertia = zeroMatrix
```

então não é necessário criar branches especiais matematicamente.

---

# 63. Otimização para sphere–sphere

Como:

\[ r\times n=0 \]

você pode usar:

```
effectiveMass =
    1 / (
        A.inverseMass
        + B.inverseMass
    )
```

Essa é uma otimização perfeita, não uma aproximação, para impacto normal ideal entre esferas.

---

# 64. `getRestitution()`

Para uma tabela:

```
function getRestitution(profile, impactSpeed):

    if impactSpeed <= bounceThresholdLow:
        return 0

    baseCOR =
        interpolateRestitutionTable(
            profile,
            impactSpeed
        )

    if impactSpeed >= bounceThresholdFull:
        return clamp(baseCOR, 0, 1)

    t =
        smoothstep(
            bounceThresholdLow,
            bounceThresholdFull,
            impactSpeed
        )

    return clamp(
        baseCOR * t,
        0,
        1
    )
```

---

# 65. `solveNormalImpulse()`

```
function solveNormalImpulse(contact):

    vn =
        computeRelativeVelocity(contact)

    // Já separando
    if vn >= 0:
        return 0

    impactSpeed =
        max(0, -contact.preSolveNormalVelocity)

    e =
        getRestitution(
            contact.restitutionProfile,
            impactSpeed
        )

    targetVelocity =
        e * impactSpeed

    effectiveMass =
        computeEffectiveMass(contact)

    j =
        effectiveMass
        * (targetVelocity - vn)

    return max(j, 0)
```

Se for resolução única, isso equivale a:

```
j =
    -(1 + e)
    * vn
    * effectiveMass
```

---

# 66. `applyNormalImpulse()`

```
function applyNormalImpulse(contact, j):

    n = contact.normal

    impulse =
        n * j

    A = contact.bodyA
    B = contact.bodyB

    rA =
        contact.point - A.position

    A.linearVelocity -=
        impulse * A.inverseMass

    A.angularVelocity -=
        A.inverseInertiaWorld
        * cross(rA, impulse)

    if B is dynamic:

        rB =
            contact.point - B.position

        B.linearVelocity +=
            impulse * B.inverseMass

        B.angularVelocity +=
            B.inverseInertiaWorld
            * cross(rB, impulse)
```

---

# 67. Solver iterativo

Para vários contatos:

```
detect contacts

precompute:
    geometry
    preSolveVn
    impactSpeed
    restitution
    effectiveMass
    restitutionTarget

for iteration = 0 .. N:

    for contact in contacts:

        vn =
            computeRelativeVelocity(contact)

        deltaJ =
            effectiveMass
            * (
                restitutionTarget
                - vn
            )

        oldJ =
            accumulatedNormalImpulse

        accumulatedNormalImpulse =
            max(
                0,
                oldJ + deltaJ
            )

        deltaJ =
            accumulatedNormalImpulse
            - oldJ

        applyNormalImpulse(
            contact,
            deltaJ
        )
```

Essa estrutura já está conceitualmente muito próxima de um **Sequential Impulse Solver**.

Box2D-Lite é particularmente útil como implementação de referência porque mostra explicitamente pre-step, normal mass, bias, relative contact velocity, accumulated impulses e aplicação sobre velocidades linear/angular. [GitHub](https://github.com/erincatto/box2d-lite/blob/master/src/Arbiter.cpp?utm_source=chatgpt.com)

---

# 68. `correctPenetration()` simples

Para seu primeiro protótipo de bolas:

```
function correctPenetration(contact):

    depth =
        max(
            contact.penetrationDepth
            - penetrationSlop,
            0
        )

    if depth <= 0:
        return

    A = contact.bodyA
    B = contact.bodyB

    totalInvMass =
        A.inverseMass
        + B.inverseMass

    if totalInvMass <= epsilon:
        return

    correctionMagnitude =
        positionCorrectionPercent
        * depth
        / totalInvMass

    correction =
        contact.normal
        * correctionMagnitude

    A.position -=
        correction * A.inverseMass

    B.position +=
        correction * B.inverseMass
```

Isso é excelente para:

```
sphere-plane
sphere-sphere
```

e já permite construir o protótipo.

Posteriormente você pode substituí-lo por split impulse/NGS.

---

# 69. Pipeline mínimo

Seu frame poderia ficar:

```
1. integrar forças
2. atualizar velocidades

3. broad-phase

4. narrow-phase
   sphere-plane
   sphere-sphere
   sphere-box
   ...

5. criar Contacts

6. calcular preSolveNormalVelocity

7. calcular impactSpeed

8. consultar COR

9. calcular effectiveMass

10. resolver impulsos normais

11. integrar posições

12. corrigir penetração

13. atualizar sleep
```

Ainda não há:

```
friction
rolling
Magnus
drag
```

como você pediu.

---

# 70. Uma arquitetura boa para `BallPhysics`

Eu separaria completamente dados da bola e solver.

```
interface BallPhysics {
    mass: number;
    radius: number;

    inertiaTensor: Mat3;

    restitution: RestitutionProfile;

    // futuramente
    stiffness?: number;
    damping?: number;
}
```

E:

```
interface RestitutionProfile {
    samples: {
        impactSpeed: number;
        cor: number;
    }[];

    thresholdLow: number;
    thresholdFull: number;
}
```

Então:

```
BasketballPhysics
BaseballPhysics
FootballPhysics
GolfBallPhysics
PingPongBallPhysics
SuperBallPhysics
BowlingBallPhysics
```

alimentam **o mesmo solver**.

---

# 71. Fluxo de dados ideal

```
BallPhysics
     │
     │ massa
     │ raio
     │ inércia
     │ COR(v)
     ▼
RigidBody
     │
     ▼
Collision Detection
     │
     ├── ponto
     ├── normal
     └── penetração
     │
     ▼
Contact
     │
     ├── relative velocity
     ├── impact speed
     ├── effective mass
     └── restitution
     │
     ▼
Normal Impulse Solver
     │
     ▼
new linear/angular velocities
```

Esse desacoplamento vai ser muito importante quando você tiver dezenas de bolas diferentes.

---

# 72. O que é física e o que é engine

|Elemento|Categoria|
|---|---|
|\(p_{before}=p_{after}\)|**LEI FÍSICA**|
|\(v_n'=-ev_n\)|**MODELO FÍSICO DE IMPACTO**|
|impulso \(J\)|**MODELO DE CONTATO**|
|effective mass|**DINÂMICA DE CORPO RÍGIDO**|
|`COR(v)`|**MODELO DE MATERIAL/IMPACTO**|
|sequential impulses|**MÉTODO NUMÉRICO**|
|Baumgarte|**MÉTODO NUMÉRICO**|
|split impulse|**MÉTODO NUMÉRICO**|
|penetration slop|**APROXIMAÇÃO PARA JOGO**|
|restitution threshold|**APROXIMAÇÃO PARA JOGO**|
|sleep|**APROXIMAÇÃO PARA JOGO**|
|tabela COR low/medium/high|**APROXIMAÇÃO / MODELO EMPÍRICO**|

---

# 73. Conjunto mínimo de equações

Se você quiser reduzir todo este levantamento às equações realmente essenciais do módulo:

### Geometria

\[ n=\frac{c_B-c_A}{|c_B-c_A|} \]\[ \delta=R_A+R_B-|c_B-c_A| \]

### Velocidade do contato

\[ v_p=v+\omega\times r \]

### Velocidade relativa

\[ v_{rel}=v_{B,p}-v_{A,p} \]

### Velocidade normal

\[ v_n=v_{rel}\cdot n \]

### Impact speed

\[ \boxed{s=\max(0,-v_n)} \]

### COR

\[ e=e(s) \]

### Effective mass

\[ \boxed{ m_{eff}= \frac{1} { w_A+w_B+ n\cdot[ (I_A^{-1}(r_A\times n))\times r_A+ (I_B^{-1}(r_B\times n))\times r_B ] } } \]

### Impulso

\[ \boxed{ j=-(1+e)v_nm_{eff} } \]

### Impulso vetorial

\[ J=jn \]

### Linear

\[ v_A'=v_A-w_AJ \]\[ v_B'=v_B+w_BJ \]

### Angular

\[ \omega_A' = \omega_A-I_A^{-1}(r_A\times J) \]\[ \omega_B' = \omega_B+I_B^{-1}(r_B\times J) \]

Isso já é um **solver de colisão normal 3D real**.

---

# 74. Fontes que eu colocaria como base do projeto

1. **Christer Ericson — _Real-Time Collision Detection_**: melhor referência para sphere–sphere, sphere–plane, sphere–AABB/OBB/triangle, closest-point e moving sphere tests. [Real-Time Collision Detection — Elsevier](https://shop.elsevier.com/books/real-time-collision-detection/ericson/978-1-55860-732-3?utm_source=chatgpt.com) [Elsevier Shop](https://shop.elsevier.com/books/real-time-collision-detection/ericson/978-1-55860-732-3?utm_source=chatgpt.com)
    
2. **Ian Millington — _Game Physics Engine Development_, 2nd ed.**: capítulos 13–16 cobrem geração de contatos, impulsos, rotação, interpenetração, resting contacts e estabilidade. [Game Physics Engine Development](https://shop.elsevier.com/books/game-physics-engine-development/millington/978-0-12-381976-5?utm_source=chatgpt.com) [ScienceDirect](https://www.sciencedirect.com/book/9780123819765/game-physics-engine-development?utm_source=chatgpt.com)
    
3. **David Baraff & Andrew Witkin — Physically Based Modeling**: base matemática clássica de rigid-body dynamics e constraints. [SIGGRAPH Physically Based Modeling notes](https://www.cs.cmu.edu/~baraff/sigcourse/?utm_source=chatgpt.com) [CMU School of Computer Science](https://www.cs.cmu.edu/~baraff/sigcourse/?utm_source=chatgpt.com)
    
4. **Mirtich & Canny — Impulse-Based Simulation of Rigid Bodies (1995)**: referência clássica para modelar contatos por impulsos. [Mirtich impulse-based simulation publications](https://people.eecs.berkeley.edu/~jfc/mirtich/impulse.html?utm_source=chatgpt.com) [People EECS Berkeley](https://people.eecs.berkeley.edu/~jfc/mirtich/impulse.html?utm_source=chatgpt.com)
    
5. **Bender, Erleben & Trinkle — Interactive Simulation of Rigid Body Dynamics in Computer Graphics (2014)**: excelente revisão acadêmica moderna da física, modelos, métodos numéricos e algoritmos. [Rigid Body Dynamics survey](https://onlinelibrary.wiley.com/doi/10.1111/cgf.12272?utm_source=chatgpt.com) [Wiley Online Library](https://onlinelibrary.wiley.com/doi/10.1111/cgf.12272?utm_source=chatgpt.com)
    
6. **Erin Catto / Box2D publications**: GDC 2005 Iterative Dynamics, 2006 Sequential Impulses, constraints, numerical integration, contact manifolds etc. [Box2D Publications](https://box2d.org/publications/?utm_source=chatgpt.com) [Box2D](https://box2d.org/publications/?utm_source=chatgpt.com)
    
7. **Box2D-Lite `Arbiter.cpp`**: talvez o código curto mais didático para entender effective mass, relative contact velocity, bias e accumulated normal impulses. [Box2D-Lite Arbiter.cpp](https://github.com/erincatto/box2d-lite/blob/master/src/Arbiter.cpp?utm_source=chatgpt.com) [GitHub](https://github.com/erincatto/box2d-lite/blob/master/src/Arbiter.cpp?utm_source=chatgpt.com)
    
8. **Bullet Sequential Impulse Solver**: referência de produção para split impulse e separação entre resolução de velocidade e penetração. [Bullet Sequential Impulse Solver](https://github.com/bulletphysics/bullet3/blob/master/src/BulletDynamics/ConstraintSolver/btSequentialImpulseConstraintSolver.cpp?utm_source=chatgpt.com) [GitHub](https://github.com/bulletphysics/bullet3/blob/master/src/BulletDynamics/ConstraintSolver/btSequentialImpulseConstraintSolver.cpp?utm_source=chatgpt.com)
    
9. **PhysX**: boa referência de engine comercial para `bounceThresholdVelocity`, restitution e iterações do solver. [NVIDIA Omniverse](https://nvidia-omniverse.github.io/PhysX/physx/5.4.1/_api_build/classPxSceneDesc.html?utm_source=chatgpt.com)
    
10. **Labous, Rosato & Dave (1997)** e **Ramírez et al. (1999)**: boas referências para justificar experimentalmente `COR = f(impactSpeed)`. [DOI](https://doi.org/10.1103/PhysRevE.56.5717?utm_source=chatgpt.com)
    

---

# Recomendação para a primeira versão do seu motor

Eu implementaria agora exatamente este conjunto:

```
SpherePlaneContact
SphereSphereContact
SphereBoxContact

Contact
↓
relative velocity

impactSpeed = max(0, -vn)

COR = table/interpolation(impactSpeed)

restitution threshold

3D effective mass

normal impulse

accumulated normal impulse

penetration slop

position correction separada

fixed timestep

substeps/CCD para bolas rápidas

sleep
```

E **não colocaria Hertz/Hunt–Crossley dentro desse solver**. Eles devem futuramente formar outro `ContactModel`, porque misturar rigidez/amortecimento físico com correção numérica de penetração logo de início tornaria difícil saber se um comportamento estranho vem da física da bola ou do solver.

A principal decisão arquitetural que eu manteria desde já é esta:

```
                 ┌─ ImpulsiveRigidContact
BallPhysics ────►│
                 └─ DeformableContact   // futuro
```

Assim, seus dados de `COR_low`, `COR_medium`, `COR_high` já alimentam o primeiro sistema agora, enquanto os dados de **rigidez, deformação, amortecimento e duração de contato** que você levantou para cada bola ficam preservados para o segundo modelo depois.

**Dica:** o próximo levantamento que mais complementa este é **colisão oblíqua + impulso tangencial + stick/slip**, porque ele encaixa diretamente nesse `Contact` e adiciona a parte que transforma velocidade linear em spin. O solver normal que construímos aqui não precisa ser refeito para isso.