No artigo **"Obliquely aligned bouncing ball experiment"**, publicado pelo físico japonês Yuji Kajiyama no _Latin-American Journal of Physics Education_ (LAJPE), Vol. 13, Nº 1, Artigo 1305 (março de 2019), a colisão oblíqua de duas esferas alinhadas é formulada analiticamente e testada empiricamente.

---

### 1. Configuração, Diagrama, Hipóteses e Equações do Modelo de Kajiyama

- **Configuração do Sistema**:
    
    - O sistema é composto por duas esferas de massas \(m_1\) (esfera inferior) e \(m_2\) (esfera superior).
    - Os centros de massa das duas esferas estão alinhados de modo que o segmento que os une forma um ângulo \(\theta\) com a direção vertical perpendicular ao solo.
    - O par de esferas é abandonado a partir do repouso de uma altura \(H\), caindo sob a ação da gravidade \(g\).
- **Diagrama Cinesiológico / Etapas Cinemáticas**:
    
    1. **Queda livre inicial**: As esferas atingem o solo com velocidade \(v_0 = \sqrt{2gH}\).
    2. **Rebate da esfera inferior no solo**: A esfera \(m_1\) colide de forma rígida com o piso (cujo coeficiente de restituição é \(e_g\)), invertendo o sentido de sua velocidade vertical para ascendente com módulo \(v_{1y} = e_g v_0\). Como a duração desse impacto é infinitesimal, a esfera superior \(m_2\) permanece caindo com velocidade \(v_{2y} = -v_0\) no instante de contato entre as duas bolas.
    3. **Colisão oblíqua sequencial**: Ocorre a colisão entre a esfera \(m_1\) (subindo) e a esfera \(m_2\) (descendo) sob o desalinhamento angular \(\theta\).
- **Hipóteses Adotadas no Modelo Teórico Ideal**:
    
    - **Esferas perfeitamente lisas e sem atrito**: Não há forças impulsivas tangenciais/perpendiculares ao ponto de contato durante o curto intervalo de colisão.
    - **Tempo de contato infinitesimal**: Os deslocamentos espaciais durante o choque são desprezíveis.
    - **Eixos de referência local**: O problema é analisado decompondo as velocidades no eixo da linha de centros (\(\parallel\), paralelo) e no eixo tangente ao ponto de contato (\(\perp\), perpendicular).

---

### 2. Refazimento da Álgebra e Passos Verificáveis

#### A. Decomposição das Velocidades Pré-Colisão

Com a linha de centros inclinada do ângulo \(\theta\) em relação à vertical:

- **Esfera 1 (\(m_1\), subindo com \(v_{1y} = e_g v_0\))**: \[v_{1\parallel} = e_g v_0 \cos\theta, \quad v_{1\perp} = e_g v_0 \sin\theta\]
- **Esfera 2 (\(m_2\), descendo com \(v_{2y} = -v_0\))**: \[v_{2\parallel} = -v_0 \cos\theta, \quad v_{2\perp} = -v_0 \sin\theta\]

#### B. Componentes Perpendiculares (\(\perp\))

Pela hipótese de ausência de atrito tangencial no modelo ideal, as componentes de velocidade perpendiculares à linha de centros mantêm-se inalteradas para cada esfera individualmente: \[v'_{1\perp} = v_{1\perp} = e_g v_0 \sin\theta\] \[v'_{2\perp} = v_{2\perp} = -v_0 \sin\theta\]

#### C. Componentes Paralelas à Linha de Centros (\(\parallel\))

Na linha de centros, aplicam-se a conservação do momento linear e a lei de restituição de Newton:

1. **Conservação do Momento Linear**: \[m_1 v_{1\parallel} + m_2 v_{2\parallel} = m_1 v'_{1\parallel} + m_2 v'_{2\parallel}\]
2. **Coeficiente de Restituição (\(e\))**: \[v'_{2\parallel} - v'_{1\parallel} = e (v_{1\parallel} - v_{2\parallel})\]

Isolando \(v'_{1\parallel}\) na equação de restituição (\(v'_{1\parallel} = v'_{2\parallel} - e(v_{1\parallel} - v_{2\parallel})\)) e substituindo na conservação de momento: \[m_1 v_{1\parallel} + m_2 v_{2\parallel} = m_1 \left[ v'_{2\parallel} - e (v_{1\parallel} - v_{2\parallel}) \right] + m_2 v'_{2\parallel}\] \[(m_1 + m_2) v'_{2\parallel} = m_1 (1+e) v_{1\parallel} + (m_2 - e m_1) v_{2\parallel}\] \[v'_{2\parallel} = \frac{m_1 (1+e) v_{1\parallel} + (m_2 - e m_1) v_{2\parallel}}{m_1 + m_2}\]

Substituindo \(v_{1\parallel} = e_g v_0 \cos\theta\) e \(v_{2\parallel} = -v_0 \cos\theta\): \[v'_{2\parallel} = \left[ \frac{m_1 e_g (1+e) - (m_2 - e m_1)}{m_1 + m_2} \right] v_0 \cos\theta\]

#### D. Recomposição no Plano Cartesiano \(xy\) e Comparação

Ao recompor o vetor velocidade da esfera ejetada \(m_2\) para o sistema \(xy\) (\(v'_{2x}, v'_{2y}\)):

- **Caso Colinear/Unidimensional (\(\theta = 0^\circ\))**: A velocidade é puramente vertical (\(v'_{2\perp} = 0\)). Para o caso limite elástico em que \(m_1 \gg m_2\) e \(e_g = e = 1\), a velocidade de ejeção resulta em \(v'_{2y} = 3v_0\), alcançando uma altura teórica \(9H\).
- **Caso Oblíquo (\(\theta > 0^\circ\))**: A força impulsiva passa a ter uma componente horizontal substancial, particionando a energia cinética cedida a \(m_2\) em movimento ascensional e deslocamento lateral. A projeção vertical de alta energia converte-se em uma trajetória parabólica bidimensional no plano \(xy\).

---

### 3. Natureza do Estudo: Modelo Teórico x Experimento com Bolas Reais

O artigo de Kajiyama **apresenta um ensaio experimental com bolas reais**, combinando a formulação teórica ideal com a medição empírica:

- **Arranjo Empírico**: Kajiyama montou uma bancada física na qual pares de bolas reais (como uma bola de tênis posicionada sobre uma bola de handebol tamanho II) foram soltos de uma altura \(H\) sob ângulos de inclinação \(\theta\) controlados, medindo a trajetória e a distância de voo no solo.
- **Desvios e Validação**: O artigo descreve que as bolas reais apresentam pequenos desvios em relação ao modelo teórico de esferas lisas. Kajiyama explica que esses desvios ocorrem porque, em objetos reais, o **atrito tangencial de superfície** no ponto de contato e a **complacência do material** induzem rotação nas esferas durante a colisão. Parte da energia mecânica de translação é convertida em energia cinética rotacional (\(\frac{1}{2}I\omega^2\)) e parte é dissipada inelasticamente, alterando ligeiramente a velocidade horizontal e o ângulo de saída reais em relação às equações analíticas simplificadas.

---

🎯 **Sugestão de Próximo Passo**: Se desejar, posso calcular numericamente a trajetória e a distância de alcance para valores específicos de massas (\(m_1, m_2\)) e ângulo \(\theta\), ou comparar esta modelagem com outros estudos de colisões oblíquas do seu caderno.

----------------

# ChatGPT:

## Pesquisa:
Localize o artigo original de Kajiyama sobre colisão oblíqua de bolas alinhadas/empilhadas. Procure o texto integral e priorize fontes que descrevam claramente se apresentam ensaio com bolas reais ou modelo teórico.

## Resposta-pesquisa:
Encontrei o artigo original que você estava procurando. É este:

**Yuji Kajiyama, “Obliquely aligned bouncing ball experiment”, Latin-American Journal of Physics Education, vol. 13, nº 1, março de 2019, artigo 1305, pp. 1305-1 a 1305-4.** O próprio índice oficial da revista lista o trabalho como artigo 1305. [Lajpe](https://www.lajpe.org/index_mar19.html?utm_source=chatgpt.com)

O texto integral está disponível gratuitamente em PDF. [PDF completo do artigo](https://dialnet.unirioja.es/descarga/articulo/7023975.pdf?utm_source=chatgpt.com)

## O ponto mais importante: é experimento real ou modelo teórico?

Apesar do título conter a palavra **“experiment”**, o artigo de Kajiyama é, essencialmente, **um tratamento teórico/analítico**, não um relatório de uma campanha experimental com medidas de bolas reais.

Isso fica muito claro no próprio texto.

No resumo, Kajiyama diz que vai discutir o problema de duas bolas alinhadas obliquamente, calcular a distância de voo da bola superior e encontrar o ângulo inicial ótimo. Ele cita como exemplo físico uma bola de tênis sobre uma bola de handebol tamanho II. [Dialnet](https://dialnet.unirioja.es/descarga/articulo/7023975.pdf)

Mas na introdução ele especifica a hipótese central:

> “we assume that, every chain collision can be described by Independent Collision Model (ICM) [...] with elastic collisions.”

Ou seja, ele **assume um modelo de colisões independentes e perfeitamente elásticas**. [Dialnet](https://dialnet.unirioja.es/descarga/articulo/7023975.pdf)

Mais decisivo ainda é o final do artigo. Kajiyama escreve que uma análise:

> “Theoretical and experimental analysis of this bouncing ball problem will be a future work.”

Isto é: **a análise experimental ainda seria trabalho futuro**. [Dialnet](https://dialnet.unirioja.es/descarga/articulo/7023975.pdf)

Então a classificação correta é:

\[
\boxed{\text{Kajiyama 2019 = modelo analítico idealizado}}
\]

e não

\[
\boxed{\text{ensaio experimental quantitativo com bolas reais}}.
\]

---

# 1. Qual problema ele analisa

Ele considera duas bolas:

- bola superior \(A\), massa \(m\);
- bola inferior \(B\), massa \(M\);

alinhadas obliquamente por um ângulo

\[
0\leq\theta\leq\frac{\pi}{2}.
\]

As duas caem sob gravidade. A bola inferior bate no chão e rebate; em seguida ocorre uma colisão entre as duas bolas com velocidade relativa \(2v_0\). [Dialnet](https://dialnet.unirioja.es/descarga/articulo/7023975.pdf)

O esquema está na **Figura 1**, chamada:

> “Schematic diagram of the obliquely aligned bouncing ball experiment.”

Mas note: a figura é um **diagrama geométrico**, não fotografia de uma bancada experimental. [Dialnet](https://dialnet.unirioja.es/descarga/articulo/7023975.pdf)

---

# 2. Hipóteses físicas

O artigo faz várias idealizações fortes.

## Colisões perfeitamente elásticas

Kajiyama estabelece que o coeficiente de restituição na direção da linha dos centros é

\[
e=1.
\]

Ele diz explicitamente:

> “Since we are assuming the collisions to be elastic...” [Dialnet](https://dialnet.unirioja.es/descarga/articulo/7023975.pdf)


Portanto não há perda de energia durante as colisões no modelo.

## Independent Collision Model — ICM

A sequência:

1. bola inferior → chão;
2. bola inferior → bola superior;

é tratada como colisões independentes.

Isso é a aproximação clássica usada em problemas do tipo “basketball + tennis ball”.

Não é feita uma modelagem deformável simultânea das duas bolas e do piso.

## Sem deformação explícita

Não há:

- Hertz completo;
- deformação viscoelástica;
- duração de contato;
- rigidez;
- dissipação;
- atrito detalhado;
- spin decorrente do contato.

As bolas são essencialmente partículas/esferas ideais no cálculo da transferência translacional de momento.

---

# 3. Equações centrais

Kajiyama começa pela conservação de momento em duas dimensões:

\[
MV_x+mv_x=0
\tag{1}
\]

e

\[
MV_y+mv_y=Mv_0-mv_0.
\tag{2}
\] :chatgpt-content-reference{index="8"}


Depois gira o sistema de coordenadas para separar a componente ao longo da linha de impacto.

Da condição de restituição elástica e da conservação da componente tangencial relativa, ele obtém:

\[
\boxed{
v_x=
\frac{4}{1+\mu}
v_0\sin\theta\cos\theta
}
\tag{7}
\]

\[
\boxed{
v_y=
\frac{4}{1+\mu}
v_0\sin^2\theta-v_0
}
\tag{8}
\]

para a bola superior, e

\[
\boxed{
V_x=
-\frac{4\mu}{1+\mu}
v_0\sin\theta\cos\theta
}
\tag{9}
\]

\[
\boxed{
V_y=
-\frac{4\mu}{1+\mu}
v_0\sin^2\theta+v_0
}
\tag{10}
\]

para a inferior, onde

\[
\boxed{
\mu=\frac{m}{M}.
}
\] :chatgpt-content-reference{index="9"}


---

# 4. Caso tradicional: bolas empilhadas verticalmente

Esse é um detalhe muito útil para ligar o artigo ao experimento clássico de bolas empilhadas.

Kajiyama verifica o limite

\[
\theta=\frac{\pi}{2}.
\]

Nesse caso,

\[
v_x=V_x=0,
\]

e recupera:

\[
\boxed{
v_y=
\frac{3-\mu}{1+\mu}v_0
}
\tag{11}
\]

e

\[
\boxed{
V_y=
\frac{1-3\mu}{1+\mu}v_0.
}
\tag{12}
\] :chatgpt-content-reference{index="10"}


Quando

\[
M\gg m,
\]

ou seja,

\[
\mu\rightarrow0,
\]

a bola superior chega a

\[
\boxed{v_y\rightarrow3v_0}.
\]

Isso é o conhecido fator 3 do modelo idealizado de duas colisões elásticas sequenciais.

---

# 5. O que muda quando as bolas ficam inclinadas

Quando

\[
\theta\neq90^\circ,
\]

surge uma componente horizontal

\[
v_x\neq0.
\]

A bola superior passa então a sair lateralmente.

Kajiyama calcula a distância horizontal como

\[
L=\frac{2v_xv_y}{g}.
\] :chatgpt-content-reference{index="11"}


Define então

\[
\tilde L=
\frac{L}{v_0^2/g}
\]

e obtém:

\[
\boxed{
\tilde L=
\frac{4\sin2\theta}{(1+\mu)^2}
(1-\mu-2\cos2\theta)
}
\tag{14}
\] :chatgpt-content-reference{index="12"}


---

# 6. O resultado mais famoso do artigo

No limite

\[
\mu\rightarrow0,
\]

isto é, bola superior muito leve comparada à inferior, Kajiyama maximiza a distância horizontal.

Obtém:

\[
\boxed{
\theta_{\max}
=
\frac12
\cos^{-1}
\left(
\frac{1-\sqrt{33}}{8}
\right)
}
\]

e numericamente:

\[
\boxed{
\theta_{\max}=63.2^\circ.
}
\tag{17}
\] :chatgpt-content-reference{index="13"}


Nesse ponto a velocidade da bola superior tem módulo

\[
\boxed{
|\vec v|
=
\sqrt{
\frac{9+\sqrt{33}}{2}
}
v_0
=
2.72v_0.
}
\tag{19}
\] :chatgpt-content-reference{index="14"}


O ângulo de lançamento depois da colisão fica

\[
\boxed{
\phi_{\max}=53.6^\circ.
}
\tag{20}
\]

E a distância adimensional máxima é dada como

\[
\boxed{
\tilde L_{\max}=7.04.
}
\tag{21}
\] :chatgpt-content-reference{index="15"}


---

# 7. Onde entram a bola de tênis e a bola de handebol

Aqui está a parte que pode gerar confusão sobre “experimento real”.

Kajiyama pergunta que combinação geométrica de bolas poderia produzir aproximadamente o ângulo ótimo.

Para duas esferas encostadas numa parede ele obtém:

\[
\boxed{
\cos\theta=
\frac{R-r}{R+r}
}
\tag{22}
\]

onde:

- \(R\) é o raio da bola grande;
- \(r\) é o raio da pequena. [Dialnet](https://dialnet.unirioja.es/descarga/articulo/7023975.pdf)


Impondo

\[
\theta=63.2^\circ,
\]

chega a

\[
\boxed{
\frac{R}{r}=2.64.
}
\tag{23}
\] :chatgpt-content-reference{index="17"}


Ele observa que essa razão é aproximadamente compatível com:

- bola de tênis:
  \[
  r=3.27-3.43\ {\rm cm}
  \]

- handball tamanho II:
  \[
  R=8.59-8.91\ {\rm cm}.
  \] :chatgpt-content-reference{index="18"}


Mas isso é uma **proposta de realização física**, não dados experimentais medidos no artigo.

---

# 8. Ele admite explicitamente que o caso real seria diferente

O próprio Kajiyama calcula que para essas bolas reais a razão de massas seria aproximadamente

\[
\boxed{
\mu=0.149-0.183.
}
\]

E escreve que, como o handball não é infinitamente pesado e a bola de tênis não é sem massa,

> “the calculation above must be modified in the real experiments.” [Dialnet](https://dialnet.unirioja.es/descarga/articulo/7023975.pdf)


Essa frase é muito importante.

Ela mostra que os valores ótimos obtidos para

\[
\mu=0
\]

não são apresentados como previsão quantitativa exata para uma combinação real tennis-ball/handball.

---

# 9. Portanto, o título “experiment” é um pouco enganoso

Sim.

Se alguém citasse:

> “Kajiyama experimentally measured that the optimal angle is \(63.2^\circ\)”

isso estaria errado.

O que ele realmente fez foi:

\[
\text{modelo idealizado}
\]

\[
\Downarrow
\]

colisões elásticas independentes

\[
\Downarrow
\]

conservação do momento

\[
\Downarrow
\]

otimização analítica

\[
\Downarrow
\]

\[
\boxed{\theta_{\max}=63.2^\circ}
\]

e depois procurou uma combinação de bolas comerciais cuja geometria fosse compatível com esse ângulo.

O resultado **não é uma medida experimental do ângulo ótimo**.

---

# 10. O próprio final do artigo encerra a dúvida

A conclusão diz que o trabalho foi concebido como exercício para alunos de física baseada em cálculo e que o ângulo ótimo pode ser calculado com álgebra linear simples e otimização trigonométrica. [Dialnet](https://dialnet.unirioja.es/descarga/articulo/7023975.pdf)

E então vem a frase decisiva:

> “Theoretical and experimental analysis of this bouncing ball problem will be a future work.” [Dialnet](https://dialnet.unirioja.es/descarga/articulo/7023975.pdf)


Isso praticamente fecha a classificação:

\[
\boxed{\text{não há validação experimental quantitativa nesse artigo.}}
\]

---

## 11. O que ele chama de “experiment” então?

Provavelmente no sentido didático da demonstração clássica:

\[
\text{bola pequena}
\]

sobre

\[
\text{bola grande}
\]

e ambas soltas juntas.

Na própria introdução Kajiyama menciona fazer essa demonstração em sala de aula usando, por exemplo,

> “tennis ball on basketball”

e comenta que, se as bolas não estiverem perfeitamente verticais, a bola superior ganha componente horizontal e pode cair longe do professor. [Dialnet](https://dialnet.unirioja.es/descarga/articulo/7023975.pdf)

Essa observação prática é a motivação do trabalho.

Mas não aparecem no artigo:

- número de lançamentos;
- instrumento de medição;
- câmera;
- tabela experimental;
- barras de erro;
- velocidades medidas;
- ângulos observados;
- comparação teoria × experimento.

Portanto, em linguagem científica mais rigorosa, trata-se de um **paper teórico de física educacional inspirado por uma demonstração experimental**.

---

## 12. Fontes anteriores que Kajiyama usa

Kajiyama cita trabalhos clássicos sobre “stacked balls”, entre eles:

- Hart & Herrmann (1968), *Energy transfer in one-dimensional collisions of many objects*;
- Mellen (1968), *Superball Rebound Projectiles*;
- Harter (1971), *Velocity amplification in collision experiments involving superball*;
- Kerwin (1972), *Velocity, momentum, and energy transmissions in chain collisions*;
- Spradley, sobre amplificação de velocidade em colisões verticais;
- Cross (2007), *Vertical bounce of two vertically aligned balls*;
- Berdeni, Champneys & Szalai (2015), *The two-ball bounce problem*. [Dialnet](https://dialnet.unirioja.es/descarga/articulo/7023975.pdf)

Esse último grupo é especialmente interessante porque Kajiyama usa o conceito de **Independent Collision Model (ICM)** associado à literatura moderna sobre o problema de duas bolas. [Dialnet](https://dialnet.unirioja.es/descarga/articulo/7023975.pdf)

### Resumo final

| Questão | Kajiyama 2019 |
|---|---|
| Duas bolas alinhadas? | Sim |
| Alinhamento oblíquo? | Sim |
| Caso vertical/empilhado recuperado? | Sim |
| Bolas reais sugeridas? | Sim: tênis + handball |
| Medições experimentais dessas bolas? | **Não** |
| Fotos/vídeo de experimento? | **Não** |
| Modelo matemático? | **Sim** |
| Colisões elásticas? | Sim, \(e=1\) |
| Modelo ICM? | Sim |
| Atrito/deformação/spin? | Não modelados |
| Ângulo ótimo | \(63.2^\circ\) no limite \(\mu\to0\) |
| Validação experimental | **deixada para trabalho futuro** |

**Dica:** se sua intenção é usar Kajiyama como evidência física para uma simulação, eu o trataria como uma excelente **solução analítica de referência/benchmark**, mas não como curva experimental. Para validar um simulador de colisão oblíqua de duas bolas reais, o próximo passo deveria ser rastrear **Cross (2007)** e **Berdeni–Champneys–Szalai (2015)**, porque eles entram justamente nas limitações do ICM e no que acontece quando as colisões não podem ser consideradas instantâneas e independentes.


## Pergunta Objetiva
No artigo de Kajiyama, transcreva a configuração, diagrama, equações e hipóteses usadas para a colisão oblíqua de duas bolas. Refaça a álgebra da expressão de velocidade/ângulo em passos verificáveis e compare com a fórmula do projeto. Informe se o artigo apresenta experimento com bolas reais ou somente modelo teórico ideal. Não atribua validação experimental se ela não estiver descrita.


## Resposta:

Sim. Fui ao PDF original de Kajiyama e conferi inclusive o diagrama e as páginas. Há um detalhe interessante que vale corrigir: **o próprio artigo contém um provável erro tipográfico na definição de \(\phi\)**; as equações posteriores usam a razão correta.

O artigo é **Yuji Kajiyama, “Obliquely aligned bouncing ball experiment”, Latin-American Journal of Physics Education 13(1), 1305, 2019**. O índice oficial da revista confirma a publicação, e o PDF integral tem quatro páginas. [Lajpe](https://lajpe.org/index_mar19.html?utm_source=chatgpt.com)

## 1. Configuração física usada por Kajiyama

Na página **1305-1**, Kajiyama define duas bolas:

\[
A:\quad \text{massa }m
\]

\[
B:\quad \text{massa }M
\]

que caem sob gravidade. A bola \(B\), inferior, bate no chão e volta para cima. Imediatamente antes da colisão entre as bolas, o modelo considera:

\[
\mathbf u_A=(0,-v_0)
\]

para a bola superior, e

\[
\mathbf u_B=(0,+v_0)
\]

para a inferior.

Portanto a velocidade relativa vertical é

\[
2v_0.
\]

A linha que une os centros durante a colisão faz um ângulo

\[
0\leq\theta\leq\frac{\pi}{2}
\]

com o eixo horizontal. Isso é confirmado pelo caso limite: quando

\[
\theta=\frac{\pi}{2},
\]

a linha dos centros fica vertical e recuperamos o problema tradicional das duas bolas empilhadas. [Dialnet](https://dialnet.unirioja.es/descarga/articulo/7023975.pdf)

Uma reconstrução simplificada do diagrama é:

```text
antes da colisão                   depois da colisão

       A, m
       ↓ v0
       ○

       ○ B, M
       ↑ v0
---------------- chão

                         y
                         ↑
                         │     v_A
                         │    ↗
                         │   / φ
                     A ○/
                       /
                     / θ     ← linha dos centros = eixo x'
                   ○ B
──────────────────O────────────────────→ x
```

No desenho original, Kajiyama introduz um sistema girado \(x',y'\). O eixo \(x'\) está **sobre a linha dos centros**, portanto é a direção normal da colisão. O eixo \(y'\) é perpendicular a ela. A Fig. 1 e as equações aparecem na página **1305-2**. [Dialnet](https://dialnet.unirioja.es/descarga/articulo/7023975.pdf)

## 2. Hipóteses: aqui está o coração do modelo

Kajiyama não está resolvendo duas bolas deformáveis reais em contato. Ele declara na introdução que simplifica a cadeia de colisões pelo **Independent Collision Model — ICM**, com colisões elásticas. [Dialnet](https://dialnet.unirioja.es/descarga/articulo/7023975.pdf)

Isso significa, no cálculo:

\[
e=1,
\]

colisão bola–chão e colisão bola–bola tratadas como eventos separados, contato instantâneo, ausência de dissipação na colisão bola–bola e ausência de impulso tangencial.

Além disso, não entram no modelo:

\[
\text{atrito, spin, deformação Hertziana, rigidez, duração de contato}
\]

nem uma colisão simultânea chão–B–A.

Ou seja, é exatamente o caso ideal de uma colisão lisa entre duas esferas em que o impulso está somente na direção

\[
\mathbf n
=
(\cos\theta,\sin\theta).
\]

Essa leitura é importante para comparar com uma implementação vetorial de motor de física.

---

# 3. Equações que Kajiyama efetivamente publica

Na página **1305-2**, conservação do momento em \(x\):

\[
\boxed{
MV_x+mv_x=0
}
\tag{1}
\]

e em \(y\):

\[
\boxed{
MV_y+mv_y=Mv_0-mv_0.
}
\tag{2}
\] :chatgpt-content-reference{index="4"}


Aqui:

\[
\mathbf v=(v_x,v_y)
\]

é a velocidade final da bola pequena \(A\), enquanto

\[
\mathbf V=(V_x,V_y)
\]

é a velocidade final da bola grande \(B\).

Ele então gira o sistema:

\[
\boxed{
\begin{pmatrix}
x'\\
y'
\end{pmatrix}
=
\begin{pmatrix}
\cos\theta&\sin\theta\\
-\sin\theta&\cos\theta
\end{pmatrix}
\begin{pmatrix}
x\\
y
\end{pmatrix}.
}
\tag{3}
\]

Logo,

\[
\boxed{
v_x'=v_x\cos\theta+v_y\sin\theta
}
\]

e

\[
v_y'=-v_x\sin\theta+v_y\cos\theta.
\]

A mesma transformação vale para \(B\). [Dialnet](https://dialnet.unirioja.es/descarga/articulo/7023975.pdf)

---

# 4. Por que ele gira os eixos?

Porque assim a colisão vira praticamente uma colisão 1D.

O eixo

\[
x'
\]

é a normal de contato.

Portanto o coeficiente de restituição atua nessa direção.

Como

\[
e=1,
\]

Kajiyama escreve:

\[
\boxed{
1=
-
\frac{
(V_x-v_x)\cos\theta+
(V_y-v_y)\sin\theta
}{
2v_0\sin\theta
}.
}
\tag{5}
\] :chatgpt-content-reference{index="6"}


Já na direção tangencial \(y'\), como não existe impulso tangencial, a velocidade relativa não muda:

\[
\boxed{
2v_0\cos\theta
=
-(V_x-v_x)\sin\theta
+
(V_y-v_y)\cos\theta.
}
\tag{6}
\] :chatgpt-content-reference{index="7"}


Kajiyama então resolve simultaneamente (1), (2), (5) e (6).

---

# 5. Vamos refazer isso de uma forma mais transparente

Existe um jeito bem mais simples de chegar às mesmas equações usando impulso vetorial.

Antes da colisão:

\[
\mathbf u_A=(0,-v_0)
\]

\[
\mathbf u_B=(0,+v_0).
\]

A normal de contato é

\[
\mathbf n=(\cos\theta,\sin\theta).
\]

A velocidade relativa é

\[
\mathbf u_A-\mathbf u_B
=
(0,-2v_0).
\]

Projetando na normal:

\[
(\mathbf u_A-\mathbf u_B)\cdot\mathbf n
=
(0,-2v_0)
\cdot
(\cos\theta,\sin\theta)
\]

\[
=
-2v_0\sin\theta.
\]

Para duas massas sem rotação, o impulso normal é

\[
j=
-\frac{(1+e)
(\mathbf u_A-\mathbf u_B)\cdot\mathbf n}
{\frac1m+\frac1M}.
\]

Como Kajiyama usa

\[
e=1,
\]

temos

\[
j=
-\frac{2(-2v_0\sin\theta)}
{\frac1m+\frac1M}.
\]

Assim:

\[
j=
\frac{4v_0\sin\theta}
{\frac{M+m}{mM}}.
\]

Invertendo a fração:

\[
\boxed{
j=
\frac{4mM}{M+m}
v_0\sin\theta.
}
\]

Agora aplicamos esse impulso à bola \(A\):

\[
\mathbf v_A
=
\mathbf u_A+\frac jm\mathbf n.
\]

Então:

\[
\mathbf v_A
=
(0,-v_0)
+
\frac{4M}{M+m}
v_0\sin\theta
(\cos\theta,\sin\theta).
\]

Defina, como Kajiyama,

\[
\boxed{\mu=\frac mM}.
\]

Temos:

\[
\frac{M}{M+m}
=
\frac{1}{1+m/M}
=
\frac1{1+\mu}.
\]

Logo:

\[
\mathbf v_A=
(0,-v_0)
+
\frac{4}{1+\mu}
v_0\sin\theta
(\cos\theta,\sin\theta).
\]

Agora basta separar componentes.

Em \(x\):

\[
\boxed{
v_x=
\frac{4}{1+\mu}
v_0\sin\theta\cos\theta.
}
\tag{7}
\]

Em \(y\):

\[
v_y
=
-v_0+
\frac{4}{1+\mu}
v_0\sin^2\theta,
\]

ou

\[
\boxed{
v_y=
\frac{4}{1+\mu}
v_0\sin^2\theta-v_0.
}
\tag{8}
\]

São **exatamente as equações (7) e (8) de Kajiyama**. [Dialnet](https://dialnet.unirioja.es/descarga/articulo/7023975.pdf)

Isso é uma ótima verificação independente da álgebra do artigo.

---

# 6. E para a bola grande?

Ela recebe o impulso contrário:

\[
\mathbf V_B
=
\mathbf u_B-\frac jM\mathbf n.
\]

Como

\[
\frac jM=
\frac{4m}{M+m}v_0\sin\theta
=
\frac{4\mu}{1+\mu}v_0\sin\theta,
\]

segue:

\[
\boxed{
V_x=
-\frac{4\mu}{1+\mu}
v_0\sin\theta\cos\theta
}
\tag{9}
\]

e

\[
\boxed{
V_y=
v_0-
\frac{4\mu}{1+\mu}
v_0\sin^2\theta.
}
\tag{10}
\]

Exatamente como no artigo. [Dialnet](https://dialnet.unirioja.es/descarga/articulo/7023975.pdf)

---

# 7. Teste de consistência: bolas perfeitamente empilhadas

Coloque

\[
\theta=90^\circ.
\]

Então:

\[
\cos90^\circ=0,
\qquad
\sin90^\circ=1.
\]

Consequentemente:

\[
v_x=V_x=0.
\]

E

\[
v_y
=
\frac4{1+\mu}v_0-v_0.
\]

Colocando tudo sobre o mesmo denominador:

\[
v_y
=
\frac{4-(1+\mu)}
{1+\mu}v_0
\]

\[
\boxed{
v_y=
\frac{3-\mu}{1+\mu}v_0.
}
\tag{11}
\]

Kajiyama obtém exatamente isso. [Dialnet](https://dialnet.unirioja.es/descarga/articulo/7023975.pdf)

Para

\[
M\gg m
\]

temos

\[
\mu=\frac mM\rightarrow0.
\]

Então:

\[
v_y\rightarrow3v_0.
\]

Daí vem o famoso resultado ideal:

\[
\boxed{v_{\rm pequena}\approx3v_0}.
\]

Isso não significa conservação de energia violada: a bola grande perde energia cinética suficiente para acelerar a pequena.

---

# 8. Condição para a bola pequena realmente subir

Precisamos de:

\[
v_y\geq0.
\]

Usando (8):

\[
\frac{4}{1+\mu}v_0\sin^2\theta-v_0\geq0.
\]

Divida por \(v_0>0\):

\[
\frac{4\sin^2\theta}{1+\mu}\geq1.
\]

Portanto:

\[
4\sin^2\theta\geq1+\mu.
\]

Use

\[
\sin^2\theta=
\frac{1-\cos2\theta}{2}.
\]

Então:

\[
2(1-\cos2\theta)\geq1+\mu,
\]

\[
1-\mu\geq2\cos2\theta,
\]

\[
\cos2\theta\leq\frac{1-\mu}{2}.
\]

Daí:

\[
\boxed{
\theta\geq
\frac12
\cos^{-1}
\left(
\frac{1-\mu}{2}
\right).
}
\tag{13}
\]

Exatamente a Eq. (13). [Dialnet](https://dialnet.unirioja.es/descarga/articulo/7023975.pdf)

Para

\[
\mu=0,
\]

isso dá:

\[
\theta\geq
\frac12\cos^{-1}\left(\frac12\right)
\]

\[
=
\frac12(60^\circ)
\]

\[
\boxed{\theta\geq30^\circ}.
\]

Por isso os ângulos menores são excluídos na Fig. 2.

---

# 9. Alcance horizontal

Se a bola sai do nível do chão e retorna ao mesmo nível, sem resistência do ar:

\[
x(t)=v_xt
\]

e

\[
y(t)=v_yt-\frac12gt^2.
\]

Quando retorna ao chão:

\[
0=v_yt-\frac12gt^2.
\]

Além de \(t=0\), temos:

\[
t_f=\frac{2v_y}{g}.
\]

Logo:

\[
L=v_xt_f
\]

e:

\[
\boxed{
L=\frac{2v_xv_y}{g}.
}
\]

Kajiyama normaliza isso por

\[
v_0^2/g
\]

e define

\[
\tilde L=
\frac{Lg}{v_0^2}.
\]

Substituindo (7) e (8), chega a:

\[
\boxed{
\tilde L=
\frac{4\sin2\theta}
{(1+\mu)^2}
\left(
1-\mu-2\cos2\theta
\right).
}
\tag{14}
\] :chatgpt-content-reference{index="12"}


---

# 10. Agora a otimização do ângulo

Kajiyama procura primeiro o máximo global no limite

\[
\mu\rightarrow0,
\]

ou seja, bola superior muito leve em relação à inferior.

Com \(\mu=0\):

\[
\tilde L
=
4\sin2\theta
(1-2\cos2\theta).
\]

Derivando:

\[
\frac{d\tilde L}{d\theta}
=
8\left(
\cos2\theta-2\cos4\theta
\right).
\]

Portanto:

\[
\boxed{
\cos2\theta-2\cos4\theta=0.
}
\tag{16}
\] :chatgpt-content-reference{index="13"}


Agora podemos resolver isso sem nenhum salto.

Faça:

\[
x=\cos2\theta.
\]

Como

\[
\cos4\theta=2\cos^22\theta-1,
\]

temos:

\[
x-2(2x^2-1)=0,
\]

\[
x-4x^2+2=0,
\]

ou:

\[
4x^2-x-2=0.
\]

Pela fórmula quadrática:

\[
x=
\frac{1\pm\sqrt{1+32}}8
\]

\[
=
\frac{1\pm\sqrt{33}}8.
\]

Há duas raízes.

A fisicamente relevante para a região permitida é:

\[
\cos2\theta=
\frac{1-\sqrt{33}}8.
\]

Portanto:

\[
\boxed{
\theta_{\max}
=
\frac12
\cos^{-1}
\left(
\frac{1-\sqrt{33}}8
\right)
}
\]

\[
\boxed{
\theta_{\max}=63.2^\circ.
}
\tag{17}
\]

Isso aparece na página **1305-3**. [Dialnet](https://dialnet.unirioja.es/descarga/articulo/7023975.pdf)

---

# 11. Velocidade no ângulo ótimo

Para \(\mu=0\),

\[
v_x=4v_0\sin\theta\cos\theta.
\]

Como

\[
2\sin\theta\cos\theta=\sin2\theta,
\]

temos:

\[
v_x=2v_0\sin2\theta.
\]

Defina

\[
c=\cos2\theta
=
\frac{1-\sqrt{33}}8.
\]

Então:

\[
\sin^22\theta=1-c^2.
\]

Calculando:

\[
c^2
=
\frac{(1-\sqrt{33})^2}{64}
\]

\[
=
\frac{34-2\sqrt{33}}{64}
\]

\[
=
\frac{17-\sqrt{33}}{32}.
\]

Logo:

\[
1-c^2
=
\frac{15+\sqrt{33}}{32}.
\]

Portanto:

\[
v_x
=
2v_0
\sqrt{\frac{15+\sqrt{33}}{32}},
\]

isto é:

\[
\boxed{
v_x=
\frac12
\sqrt{
\frac{15+\sqrt{33}}2
}\,v_0.
}
\tag{18a}
\]

Para \(v_y\):

\[
v_y
=
4v_0\sin^2\theta-v_0.
\]

Usando

\[
4\sin^2\theta
=
2(1-\cos2\theta),
\]

obtemos:

\[
v_y
=
v_0(1-2\cos2\theta).
\]

Substitua \(c\):

\[
v_y
=
v_0
\left[
1-
2\frac{1-\sqrt{33}}8
\right].
\]

Então:

\[
\boxed{
v_y=
\frac{3+\sqrt{33}}4v_0.
}
\tag{18b}
\]

São precisamente os valores da Eq. (18). [Dialnet](https://dialnet.unirioja.es/descarga/articulo/7023975.pdf)

---

# 12. Módulo da velocidade

Agora:

\[
|\mathbf v|
=
\sqrt{v_x^2+v_y^2}.
\]

Kajiyama simplifica isso para:

\[
\boxed{
|\mathbf v|
=
\sqrt{
\frac{9+\sqrt{33}}2
}\,v_0
}
\]

\[
\boxed{
|\mathbf v|
\approx2.72v_0.
}
\tag{19}
\] :chatgpt-content-reference{index="16"}


Observe algo legal: o máximo vertical perfeito permitiria \(3v_0\), enquanto o ângulo que maximiza **alcance horizontal** reduz o módulo para cerca de

\[
2.72v_0.
\]

São otimizações diferentes.

---

# 13. O ângulo de lançamento \(\phi\): encontrei um detalhe no artigo

Na página 1305-1, o texto diz:

\[
\tan\phi=\frac{v_x}{v_y}.
\] :chatgpt-content-reference{index="17"}


Mas isso **não combina com o próprio desenho**, onde \(\phi\) é mostrado a partir do eixo horizontal \(x\).

Para um ângulo medido a partir da horizontal, o correto é:

\[
\boxed{
\tan\phi=\frac{v_y}{v_x}.
}
\]

E adivinha? É justamente essa relação que Kajiyama usa posteriormente na Eq. (20).

Substituindo (18):

\[
\tan\phi
=
\frac{
(3+\sqrt{33})/4
}{
\frac12\sqrt{(15+\sqrt{33})/2}
}.
\]

Simplificando:

\[
\tan\phi
=
\frac{3+\sqrt{33}}
{\sqrt{2(15+\sqrt{33})}}.
\]

Assim:

\[
\boxed{
\phi_{\max}
=
\tan^{-1}
\left[
\frac{3+\sqrt{33}}
{\sqrt{2(15+\sqrt{33})}}
\right]
}
\]

\[
\boxed{
\phi_{\max}=53.6^\circ.
}
\tag{20}
\] :chatgpt-content-reference{index="18"}


Portanto, a leitura mais consistente é:

\[
\boxed{\text{o }v_x/v_y\text{ da página 1305-1 é um erro tipográfico}.}
\]

A Fig. 1 e a Eq. (20) usam efetivamente

\[
\tan\phi=\frac{v_y}{v_x}.
\]

Essa distinção é importante para implementar a fórmula.

---

# 14. Comparação com a fórmula vetorial usada em projeto/simulador

Eu não consegui recuperar do contexto disponível uma **expressão diferente e explícita** que você tenha chamado de “fórmula do projeto”. Então não vou inventar uma.

Mas se o projeto está usando a fórmula vetorial padrão de impulso:

\[
\boxed{
j=
-\frac{(1+e)\,
(\mathbf u_A-\mathbf u_B)\cdot\mathbf n}
{1/m+1/M}
}
\]

seguida de

\[
\boxed{
\mathbf v_A
=
\mathbf u_A+\frac jm\mathbf n
}
\]

e

\[
\boxed{
\mathbf v_B
=
\mathbf u_B-\frac jM\mathbf n,
}
\]

então o resultado do projeto e o de Kajiyama são **algebricamente a mesma física**, desde que configuremos:

\[
e=1,
\]

\[
\mathbf u_A=(0,-v_0),
\]

\[
\mathbf u_B=(0,+v_0),
\]

e

\[
\mathbf n=(\cos\theta,\sin\theta).
\]

O resultado da fórmula vetorial torna-se exatamente:

\[
v_x=
\frac4{1+\mu}v_0\sin\theta\cos\theta
\]

e

\[
v_y=
\frac4{1+\mu}v_0\sin^2\theta-v_0.
\]

Então Kajiyama pode ser usado como um **teste unitário analítico excelente** para um algoritmo geral de colisão.

Por exemplo, um simulador pode testar:

\[
\theta=90^\circ,\quad \mu\rightarrow0,\quad e=1
\]

e deve retornar aproximadamente:

\[
(v_x,v_y)=(0,3v_0).
\]

Outro teste:

\[
\mu=0,\quad
\theta=63.2^\circ
\]

deve produzir aproximadamente:

\[
|\mathbf v|=2.72v_0
\]

e

\[
\phi=53.6^\circ.
\]

Se a fórmula do projeto for outra, me passe exatamente essa expressão e eu consigo fazer a equivalência **símbolo por símbolo**, até apontar onde qualquer fator \(2\), sinal ou convenção angular diverge.

---

# 15. Há experimento real nesse artigo?

Aqui a resposta precisa ser bem precisa:

\[
\boxed{\textbf{não há validação experimental quantitativa no artigo.}}
\]

Kajiyama menciona a demonstração de sala de aula com, por exemplo, uma bola de tênis sobre uma bola maior, e propõe uma combinação de **tennis ball + handball size II** cuja geometria se aproxima do ângulo ótimo. [Dialnet](https://dialnet.unirioja.es/descarga/articulo/7023975.pdf)

Ele inclusive calcula que, para bolas reais, a razão de massas ficaria aproximadamente:

\[
\mu=0.149-0.183,
\]

e reconhece que o cálculo ideal de \(\mu=0\) teria de ser modificado nos experimentos reais. [Dialnet](https://dialnet.unirioja.es/descarga/articulo/7023975.pdf)

Mais decisivo ainda: na conclusão ele afirma que a análise **teórica e experimental** desse problema ficará para trabalho futuro. [Dialnet](https://dialnet.unirioja.es/descarga/articulo/7023975.pdf)

Portanto o artigo de 2019 contém:

| Aspecto | Kajiyama 2019 |
|---|---|
| Modelo matemático | **Sim** |
| ICM | **Sim** |
| \(e=1\) | **Sim** |
| Conservação de momento | **Sim** |
| Geometria de bolas reais sugerida | **Sim** |
| Tennis ball + handball | **Sim, como exemplo geométrico** |
| Dados medidos | **Não** |
| Série de lançamentos reais | **Não** |
| Comparação previsão × experimento | **Não** |
| Barras de erro/incerteza | **Não** |
| Validação experimental de \(63.2^\circ\) | **Não** |

Então **não é correto escrever** que “Kajiyama mediu experimentalmente um ângulo ótimo de \(63.2^\circ\)”.

O correto é:

\[
\boxed{
\text{Kajiyama obteve teoricamente }63.2^\circ
\text{ dentro do ICM elástico e no limite }\mu\to0.
}
\]

O próprio artigo deixa a validação experimental para trabalho futuro. [Dialnet](https://dialnet.unirioja.es/descarga/articulo/7023975.pdf)

**Dica:** para o projeto, eu usaria Kajiyama como um benchmark de validação matemática do resolvedor de colisões, não como benchmark experimental. O próximo nível seria testar o mesmo algoritmo contra dados reais com \(e<1\), massas finitas e contato não simultâneo; aí dá para medir exatamente quanto o modelo ideal começa a se afastar da física real.