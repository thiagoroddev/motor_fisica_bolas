Encontrei o artigo que você estava procurando. E tem um detalhe importante: **existe, sim, uma correção editorial registrada pelo próprio editor**, feita depois da publicação e-First e antes da edição impressa definitiva.

## Artigo final

**Georgallas, Alex; Landry, Gaëtan.**  
**“The coefficient of restitution of pressurized balls: a mechanistic model.”**  
*Canadian Journal of Physics*, **94(1)**, pp. **42–46**, 2016.  
DOI: **10.1139/cjp-2015-0378**.

O histórico oficial da Canadian Science Publishing informa:

- recebido em **8 de junho de 2015**;
- aceito em **1º de setembro de 2015**;
- versão aceita online em **14 de setembro de 2015**;
- *version of record* online em **14 de setembro de 2015**;
- publicação definitiva no **volume 94, número 1, janeiro de 2016**, páginas 42–46. [DOI](https://doi.org/10.1139/cjp-2015-0378?urlappend=%3Futm_source%3Dresearchgate.net%26utm_medium%3Darticle\&utm_source=chatgpt.com)

[Versão oficial do editor — DOI 10.1139/cjp-2015-0378](https://doi.org/10.1139/cjp-2015-0378?urlappend=%3Futm_source%3Dresearchgate.net%26utm_medium%3Darticle&utm_source=chatgpt.com)

### A correção editorial

A própria página oficial traz a nota de que uma correção foi feita na versão **e-First em 9 de outubro de 2015**, antes da publicação da edição definitiva. O editor afirma ainda que as versões **online atual e impressa são idênticas e já contêm essa correção**. [DOI](https://doi.org/10.1139/cjp-2015-0378?urlappend=%3Futm_source%3Dresearchgate.net%26utm_medium%3Darticle\&utm_source=chatgpt.com)

Isso é importante para o seu levantamento: **a versão que deve ser considerada autoritativa é a atual/version of record, não uma cópia da primeira e-First de setembro de 2015.**

Não encontrei um **Erratum/Corrigendum separado, com DOI próprio**, nem uma nota pública do editor especificando algo como “na Eq. X substitua A por B”. A correção parece ter sido incorporada diretamente ao artigo antes da edição final. Portanto, **não dá para afirmar, só com evidência editorial disponível, que a correção de 9/10/2015 foi especificamente na Eq. (6), (7), tabela ou texto**. Eu não atribuiria a correção a uma equação específica sem encontrar a versão e-First anterior ou um registro editorial mais detalhado.

---

# Fórmula final — conferida no artigo tipografado

A cópia integral disponível, enviada pelo próprio Alex Georgallas, é o artigo já diagramado como *Canadian Journal of Physics*, com paginação 42–46, “Published by NRC Research Press” e a própria nota da correção de 9/10/2015. Ou seja, não estou usando uma transcrição de terceiro da equação. [ResearchGate](https://www.researchgate.net/publication/281791329_The_coefficient_of_restitution_of_pressurized_balls_a_mechanistic_model?utm_source=chatgpt.com)

[Cópia tipografada integral disponibilizada pelo autor](https://www.researchgate.net/publication/281791329_The_coefficient_of_restitution_of_pressurized_balls_a_mechanistic_model?utm_source=chatgpt.com)

A equação central final é a **Eq. (6)**:

\[
\boxed{
\frac{1+e^2}{(1-e^2)^2}=A\,P_G+B
}
\]

com

\[
\boxed{
A=\frac{\pi R K_i}{2F_D^2}
}
\]

e

\[
\boxed{
B=\frac{\pi G D_W K_i}{F_D^2}
}
\]

e portanto a Eq. (7):

\[
\boxed{
\frac{B}{A}=\frac{2GD_W}{R}
}
\]

Essas expressões aparecem juntas na forma final do modelo, imediatamente antes da seção de validação experimental. [ResearchGate](https://www.researchgate.net/publication/281791329_The_coefficient_of_restitution_of_pressurized_balls_a_mechanistic_model)

### Atenção a um detalhe

É realmente

\[
\frac{1+e^2}{\mathbf{(1-e^2)^2}}
\]

com **todo \(1-e^2\) elevado ao quadrado**.

Não é:

\[
\frac{1+e^2}{1-e^2}
\]

nem

\[
\frac{1+e}{(1-e)^2}.
\]

Para o seu modelo de física, eu usaria exclusivamente a primeira forma.

---

# De onde essa equação vem

O artigo começa definindo:

\[
e=\frac{|v_f|}{|v_i|}
\tag{1}
\]

e modela uma bola como uma esfera oca de raio \(R\), espessura de parede \(D_W\), pressão interna e deformação vertical \(x\). [ResearchGate](https://www.researchgate.net/publication/281791329_The_coefficient_of_restitution_of_pressurized_balls_a_mechanistic_model)

A geometria comprimida é:

\[
r(x)=\sqrt{R^2-(R-x)^2}
\tag{2a}
\]

\[
A(x)=\pi[R^2-(R-x)^2]
=\pi x(2R-x)
\tag{2b}
\]

\[
V(x)=\frac43\pi R^3
-\frac13\pi x^2(3R-x)
\tag{2c}
\]

\[
\cos\theta(x)=\frac{R-x}{R}.
\tag{2d}
\] :chatgpt-content-reference{index="7"}


---

## Força produzida pela pressão

Eles partem de

\[
F_P=[P(x)-P_0]A(x)
\]

e assumem compressão aproximadamente isotérmica:

\[
P(x)V(x)=P_iV_i.
\]

Para pequenas deformações, \(x\ll R\), a expressão é truncada para:

\[
\boxed{
F_P=2\pi RP_Gx
}
\tag{3}
\]

onde

\[
P_G=P_i-P_0
\]

é a **pressão manométrica**, e não pressão absoluta. [ResearchGate](https://www.researchgate.net/publication/281791329_The_coefficient_of_restitution_of_pressurized_balls_a_mechanistic_model)

Esse detalhe é particularmente importante para sua simulação.

---

# Elasticidade da parede

Para a contribuição da parede da bola, o modelo utiliza o módulo de cisalhamento \(G\).

Após desenvolver a geometria da deformação da parede e novamente assumir pequenas deformações:

\[
\boxed{
F_W=4\pi GD_Wx
}
\tag{4}
\] :chatgpt-content-reference{index="9"}


Assim, pressão + parede fornecem:

\[
\boxed{
F_R=
(2\pi RP_G+4\pi GD_W)x
=kx
}
\tag{5}
\] :chatgpt-content-reference{index="10"}


Portanto, dentro desse regime simplificado, a bola comporta-se aproximadamente como uma mola cuja rigidez efetiva seria

\[
\boxed{
k=2\pi RP_G+4\pi GD_W.
}
\]

Essa relação é extremamente interessante para o seu projeto porque separa explicitamente:

\[
k=k_{\text{pressão}}+k_{\text{carcaça}}.
\]

---

# Dissipação e restituição

O modelo introduz uma força dissipativa média \(F_D\), assumida igual em magnitude durante compressão e restituição.

Na compressão:

\[
K_i=
\frac12kx^2-mgx+F_Dx
\]

e, na descompressão:

\[
K_f=e^2K_i=
\frac12kx^2-mgx-F_Dx.
\]

Somando e subtraindo:

\[
K_i(1+e^2)=kx^2-2mgx
\]

\[
K_i(1-e^2)=2F_Dx.
\] :chatgpt-content-reference{index="11"}


Daí:

\[
\frac{1+e^2}{(1-e^2)^2}
=
\frac{(kx^2-2mgx)K_i}
{4F_D^2x^2}
\]

e, assumindo que

\[
\frac12kx^2\gg mgx,
\]

chegam a

\[
\frac{1+e^2}{(1-e^2)^2}
\approx
\frac{kK_i}{4F_D^2}.
\]

Substituindo a Eq. (5), aparece finalmente a Eq. (6). [ResearchGate](https://www.researchgate.net/publication/281791329_The_coefficient_of_restitution_of_pressurized_balls_a_mechanistic_model)

---

# Experimento real

Eles testaram **três bolas comerciais identificadas**, e não esferas genéricas:

| Bola | Fabricante/modelo | Massa | Raio | Parede |
|---|---|---:|---:|---:|
| Basquete | Wilson WTB0935 | 0,5929 kg | 0,1175 m | 3,10 ± 0,09 mm |
| Futebol | Nike SC2400-471 | 0,4222 kg | 0,1080 m | 4,51 ± 0,08 mm |
| Vôlei | Wilson WTH3501 | 0,2712 kg | 0,1035 m | 5,07 ± 0,28 mm |

Massa e raio foram reportados na condição \(P_G=0\). A incerteza indicada para massa é ±0,0001 kg e para raio ±0,0015 m. [ResearchGate](https://www.researchgate.net/publication/281791329_The_coefficient_of_restitution_of_pressurized_balls_a_mechanistic_model)

Isso também significa que, para seu levantamento por bola, **não devemos tratar os valores de \(G\) desse artigo como propriedades universais de “uma bola de futebol” ou “uma bola de basquete”**. São resultados associados àquelas amostras.

---

# Procedimento experimental

As bolas foram largadas sobre piso rígido em laboratório de:

\[
H=0{,}75\ \text{m}
\]

e

\[
H=1{,}50\ \text{m},
\]

com pressão manométrica variando aproximadamente de

\[
0\text{ a }100\ \text{kPa}.
\] :chatgpt-content-reference{index="14"}


Eles determinaram \(e\) pelo tempo \(t_f\) entre o primeiro e o segundo impacto:

\[
e=
\frac{\tfrac12gt_f}{\sqrt{2gH}}
\]

ou

\[
\boxed{
e=\sqrt{\frac{g\,t_f^2}{8H}}
}
\]

assumindo resistência do ar desprezível. [ResearchGate](https://www.researchgate.net/publication/281791329_The_coefficient_of_restitution_of_pressurized_balls_a_mechanistic_model)

Basquete e vôlei tiveram **cinco lançamentos por condição**. Para a bola de futebol foram usados **nove lançamentos nas quatro menores pressões**, porque em baixa pressão sua forma tornava-se mais poliédrica; nas pressões maiores ela era aproximadamente esférica. [ResearchGate](https://www.researchgate.net/publication/281791329_The_coefficient_of_restitution_of_pressurized_balls_a_mechanistic_model)

---

# Parâmetros ajustados — tabela final

A unidade de \(A\) na tabela é da ordem de

\[
10^{-4}\ \text{Pa}^{-1}.
\]

Os valores publicados são:

| Bola | H | \(A\) (\(10^{-4}\,\mathrm{Pa^{-1}}\)) | \(B\) | \(G\) (\(10^5\) Pa) | \(F_D\) |
|---|---:|---:|---:|---:|---:|
| Basquete | 0,75 m | 2,576 ± 0,052 | 1,35 ± 0,28 | 1,01 ± 0,27 | 55,92 ± 0,93 N |
| Basquete | 1,50 m | 1,916 ± 0,036 | 1,29 ± 0,20 | 1,29 ± 0,27 | 91,70 ± 1,50 N |
| Futebol | 0,75 m | 2,760 ± 0,110 | 6,60 ± 0,65 | 2,90 ± 0,49 | 43,80 ± 1,20 N |
| Futebol | 1,50 m | 2,277 ± 0,088 | 4,74 ± 0,50 | 2,52 ± 0,44 | 68,10 ± 1,80 N |
| Vôlei | 0,75 m | 3,140 ± 0,140 | 3,50 ± 0,80 | 1,18 ± 0,39 | 32,16 ± 0,93 N |
| Vôlei | 1,50 m | 2,091 ± 0,074 | 3,24 ± 0,46 | 1,62 ± 0,39 | 55,70 ± 1,40 N |

Esses são os números da **Tabela 2 do artigo final**. [ResearchGate](https://www.researchgate.net/publication/281791329_The_coefficient_of_restitution_of_pressurized_balls_a_mechanistic_model)

---

## Validade experimental do modelo

Esse ponto é crucial se você pretende transformar a fórmula em física de jogo.

Os autores dizem que o ajuste funciona particularmente bem para

\[
\boxed{P_G>25\ \mathrm{kPa}}.
\]

Acima de 25 kPa, a dispersão entre \(e\) observado e previsto fica abaixo de **2,5%**, e nenhum ponto individual fica a mais de aproximadamente **1,5%** do previsto. [ResearchGate](https://www.researchgate.net/publication/281791329_The_coefficient_of_restitution_of_pressurized_balls_a_mechanistic_model)

Abaixo disso a aproximação degrada porque:

\[
x\ll R
\]

deixa de ser boa.

Eles observaram aproximadamente

\[
x\approx2\ \text{cm}
\]

em baixa pressão, dando aproximadamente

\[
x/R\approx0{,}2.
\]

Nessa região, os termos superiores que haviam sido descartados na expansão da força de pressão deixam de ser desprezíveis. [ResearchGate](https://www.researchgate.net/publication/281791329_The_coefficient_of_restitution_of_pressurized_balls_a_mechanistic_model)

Além disso, os pontos com

\[
P_G=0
\]

**não foram usados nos ajustes da Eq. (6)**. [ResearchGate](https://www.researchgate.net/publication/281791329_The_coefficient_of_restitution_of_pressurized_balls_a_mechanistic_model)

---

# Sobre a correção: o que podemos afirmar e o que não podemos

Aqui eu faria uma anotação bem rígida no seu levantamento:

> **Versão utilizada:** version of record corrigida, Georgallas & Landry, *Canadian Journal of Physics* 94(1), 42–46. O editor informa correção da versão e-First em 9/10/2015. A versão online atual e a impressa já incorporam a correção. O conteúdo específico da alteração não foi identificado em um corrigendum público separado. [DOI](https://doi.org/10.1139/cjp-2015-0378?urlappend=%3Futm_source%3Dresearchgate.net%26utm_medium%3Darticle\&utm_source=chatgpt.com)


Eu **não escreveria**:

> “A Eq. (6) foi corrigida em 9/10/2015.”

porque ainda não temos evidência editorial para isso.

Mas eu escreveria tranquilamente que **esta é a forma da Eq. (6) presente na versão final corrigida**:

\[
\boxed{
\frac{1+e^2}{(1-e^2)^2}=AP_G+B.
}
\]

Essa distinção é importante.

### Para o seu jogo

Eu usaria Georgallas–Landry como uma **lei mecânica de referência para bolas pneumáticas**, principalmente para relacionar pressão → rigidez → COR, mas **não como uma lei universal de impacto em qualquer velocidade**. O próprio artigo está baseado em pequenas deformações, impacto contra piso rígido e aproximadamente \(P_G>25\) kPa.

Minha dica: no modelo final das suas bolas, guarde a Eq. (6) como uma **restrição/calibração experimental** para o COR em função da pressão, e não simplesmente como `COR = fórmula universal`. Isso vai evitar exatamente o tipo de erro que estamos tentando eliminar no seu banco de física.


====
Sim. O erro foi meu: entrou um marcador interno de citação **dentro do bloco LaTeX**, algo parecido com:

```text
\boxed{...} :chatgpt-content-reference...
```

O KaTeX tenta interpretar aquilo como matemática e quebra. No seu print aparece exatamente isso.

Use a versão limpa abaixo. Ela é segura para **Obsidian/KaTeX/Markdown**:

## Elasticidade da parede

Para a contribuição da parede da bola, o modelo utiliza o módulo de cisalhamento \(G\).

Após desenvolver a geometria da deformação da parede e novamente assumir pequenas deformações, Georgallas e Landry obtêm:

$$
F_W = 4\pi G D_W x
\tag{4}
$$

onde:

- \(F_W\) = força elástica associada à parede da bola;
- \(G\) = módulo de cisalhamento do material da parede;
- \(D_W\) = espessura da parede;
- \(x\) = deformação da bola.

A contribuição da pressão interna havia sido aproximada por:

$$
F_P = 2\pi R P_G x
\tag{3}
$$

onde \(R\) é o raio da bola e \(P_G\) é a pressão manométrica interna.

Somando a contribuição da pressão com a contribuição da parede:

$$
F_R = F_P + F_W
$$

portanto:

$$
F_R =
\left(
2\pi R P_G + 4\pi G D_W
\right)x
\tag{5}
$$

Como essa expressão tem a forma de uma mola linear,

$$
F_R = kx
$$

podemos identificar a rigidez efetiva aproximada como:

$$
k =
2\pi R P_G + 4\pi G D_W
$$

Assim, conceitualmente:

$$
k =
k_{\mathrm{pressao}}
+
k_{\mathrm{parede}}
$$

com:

$$
k_{\mathrm{pressao}} = 2\pi R P_G
$$

e

$$
k_{\mathrm{parede}} = 4\pi G D_W
$$

---

## Dissipação e restituição

O modelo introduz uma força dissipativa média \(F_D\), considerada aproximadamente constante em magnitude durante compressão e restituição.

Na fase de compressão:

$$
K_i =
\frac{1}{2}kx^2
-
mgx
+
F_Dx
$$

Na restituição:

$$
K_f =
e^2K_i =
\frac{1}{2}kx^2
-
mgx
-
F_Dx
$$

Somando as duas relações:

$$
K_i(1+e^2)
=
kx^2 - 2mgx
$$

Subtraindo:

$$
K_i(1-e^2)
=
2F_Dx
$$

Da segunda expressão:

$$
x =
\frac{K_i(1-e^2)}{2F_D}
$$

Substituindo na primeira e desprezando o termo gravitacional quando:

$$
\frac{1}{2}kx^2 \gg mgx
$$

obtém-se:

$$
\frac{1+e^2}{(1-e^2)^2}
=
\frac{kK_i}{4F_D^2}
$$

Como:

$$
k =
2\pi RP_G + 4\pi GD_W
$$

então:

$$
\frac{1+e^2}{(1-e^2)^2}
=
\frac{\pi R K_i}{2F_D^2}P_G
+
\frac{\pi G D_W K_i}{F_D^2}
$$

Definindo:

$$
A =
\frac{\pi R K_i}{2F_D^2}
$$

e:

$$
B =
\frac{\pi G D_W K_i}{F_D^2}
$$

chega-se à equação principal:

$$
\boxed{
\frac{1+e^2}{(1-e^2)^2}
=
A P_G + B
}
\tag{6}
$$

E:

$$
\boxed{
\frac{B}{A}
=
\frac{2GD_W}{R}
}
\tag{7}
$$

### O que causou especificamente o erro

No texto anterior ficou algo equivalente a:

```latex
\boxed{F_W=4\pi GD_Wx}\tag{4} :chatgpt-content-reference...
```

O problema não está em:

```latex
\tag{4}
```

nem em:

```latex
\boxed{...}
```

O problema foi o **marcador de referência parar dentro da matemática**.

Para o seu material no Obsidian, eu recomendo usar sempre este padrão:

```markdown
$$
F_W = 4\pi G D_W x
\tag{4}
$$
```

e colocar fonte/citação **depois do bloco**, nunca dentro dele.

**Dica:** para esse seu banco de física das bolas, eu usaria `$$ ... $$` em todas as equações importantes. É bem mais resistente a erros de renderização do que misturar `\[` `\]`, `\boxed{}` e referências no mesmo trecho.

-------------------------


# Georgallas & Landry — equação final corrigida para restituição de bolas pressurizadas

## Referência

**Georgallas, A.; Landry, G.** *The coefficient of restitution of pressurized balls: a mechanistic model*. **Canadian Journal of Physics**, v. 94, n. 1, p. 42–46, 2016. DOI: `10.1139/cjp-2015-0378`.

O editor informa explicitamente que uma **correção foi feita na versão e-First em 9 de outubro de 2015**, antes da publicação da edição final. A versão online atual e a versão impressa são declaradas idênticas e ambas já contêm essa correção. Não localizei um *corrigendum* separado descrevendo qual expressão ou trecho foi alterado. [DOI](https://doi.org/10.1139/cjp-2015-0378?urlappend=%3Futm_source%3Dresearchgate.net%26utm_medium%3Darticle\&utm_source=chatgpt.com)

> [!important]
> Portanto, a referência autoritativa deve ser a **versão final corrigida**, e não uma reconstrução secundária da fórmula. Também não é justificável atribuir a correção editorial a um fator específico da equação sem documentação do editor dizendo isso.

---

# 1. Equação principal exatamente como aparece na versão final

A forma final do modelo aparece na seção **2.3 — Energy considerations at the impact**, na **página 44**, como **equação (6)**. O texto tipografado chega primeiro à forma mecânica expandida e, na mesma equação, escreve a forma linear em pressão: [ResearchGate](https://www.researchgate.net/publication/281791329_The_coefficient_of_restitution_of_pressurized_balls_a_mechanistic_model)

$$
\frac{1+e^2}{(1-e^2)^2}
=
\frac{
2\pi R K_i P_G
+
4\pi G D_W K_i
}{
4F_D^2
}
\quad \mathrm{or} \quad
\frac{1+e^2}{(1-e^2)^2}
=
A P_G+B
\tag{6}
$$

Imediatamente abaixo, o artigo define:

$$
A=
\frac{\pi R K_i}{2F_D^2}
$$

e

$$
B=
\frac{\pi G D_W K_i}{F_D^2}
$$

e então fornece:

$$
\frac{B}{A}
=
\frac{2GD_W}{R}
\tag{7}
$$

Essas são as formas presentes no artigo final corrigido. [ResearchGate](https://www.researchgate.net/publication/281791329_The_coefficient_of_restitution_of_pressurized_balls_a_mechanistic_model)

---

## 1.1 Variáveis

| Símbolo | Significado | Unidade SI |
|---|---|---:|
| $e$ | coeficiente de restituição | adimensional |
| $P_G$ | pressão manométrica interna da bola | Pa |
| $R$ | raio da bola | m |
| $K_i$ | energia cinética imediatamente antes do impacto | J |
| $G$ | módulo de cisalhamento da parede | Pa |
| $D_W$ | espessura da parede | m |
| $F_D$ | força dissipativa média adotada pelo modelo | N |
| $A$ | coeficiente angular do ajuste em função de $P_G$ | Pa$^{-1}$ |
| $B$ | intercepto do ajuste | adimensional |

O artigo define anteriormente a força restauradora total como:

$$
F_R=
\left(
2\pi R P_G
+
4\pi G D_W
\right)x
=
kx
\tag{5}
$$

de modo que:

$$
k=
2\pi R P_G
+
4\pi G D_W
$$

O primeiro termo representa a contribuição associada à **pressão interna**, enquanto o segundo representa a contribuição da **deformação da parede**. [ResearchGate](https://www.researchgate.net/publication/281791329_The_coefficient_of_restitution_of_pressurized_balls_a_mechanistic_model)

---

# 2. Verificação dimensional da equação publicada

O lado esquerdo da Eq. (6) é:

$$
\frac{1+e^2}{(1-e^2)^2}
$$

Como $e$ é adimensional:

$$
\left[
\frac{1+e^2}{(1-e^2)^2}
\right]
=1
$$

Portanto, todo o lado direito também precisa ser adimensional.

---

## 2.1 Unidade de $A$

Da definição publicada:

$$
A=
\frac{\pi R K_i}{2F_D^2}
$$

Ignorando os fatores adimensionais $\pi$ e $2$:

$$
[A]
=
\frac{[R][K_i]}{[F_D]^2}
$$

Como:

$$
[R]=\mathrm{m}
$$

$$
[K_i]=\mathrm{J}
=
\mathrm{N\,m}
$$

$$
[F_D]=\mathrm{N}
$$

temos:

$$
[A]
=
\frac{
\mathrm{m}
\left(\mathrm{N\,m}\right)
}{
\mathrm{N^2}
}
$$

$$
[A]
=
\frac{\mathrm{m^2}}{\mathrm{N}}
$$

Como:

$$
1\ \mathrm{Pa}
=
\frac{\mathrm{N}}{\mathrm{m^2}}
$$

então:

$$
\boxed{
[A]=\mathrm{Pa^{-1}}
}
$$

Logo:

$$
[A P_G]
=
\mathrm{Pa^{-1}}\mathrm{Pa}
=
1
$$

---

## 2.2 Unidade de $B$

Pela expressão publicada:

$$
B=
\frac{\pi G D_W K_i}{F_D^2}
$$

Portanto:

$$
[B]
=
\frac{
[G][D_W][K_i]
}{
[F_D]^2
}
$$

Substituindo:

$$
[G]
=
\mathrm{Pa}
=
\frac{\mathrm{N}}{\mathrm{m^2}}
$$

$$
[D_W]=\mathrm{m}
$$

$$
[K_i]=\mathrm{N\,m}
$$

temos:

$$
[B]
=
\frac{
\left(
\frac{\mathrm{N}}{\mathrm{m^2}}
\right)
(\mathrm{m})
(\mathrm{N\,m})
}{
\mathrm{N^2}
}
$$

$$
[B]
=
\frac{\mathrm{N^2}}{\mathrm{N^2}}
$$

$$
\boxed{
[B]=1
}
$$

Portanto, a Eq. (6) é dimensionalmente consistente:

$$
\boxed{
\frac{1+e^2}{(1-e^2)^2}
=
A P_G+B
}
$$

com ambos os lados adimensionais.

---

# 3. Derivação algébrica da forma equivalente explícita para $e$

A equação impressa no artigo fornece implicitamente $e$ em função da pressão:

$$
\frac{1+e^2}{(1-e^2)^2}
=
A P_G+B
$$

Para uma implementação computacional, é útil resolver a expressão explicitamente para $e$.

Defina:

$$
Y=A P_G+B
$$

Como:

$$
[A P_G]=1
$$

e:

$$
[B]=1
$$

temos:

$$
[Y]=1
$$

ou seja, $Y$ é adimensional.

Agora:

$$
\frac{1+e^2}{(1-e^2)^2}
=
Y
$$

---

## Passo 1 — eliminar o denominador

$$
1+e^2
=
Y(1-e^2)^2
$$

---

## Passo 2 — expandir o quadrado

$$
(1-e^2)^2
=
1-2e^2+e^4
$$

portanto:

$$
1+e^2
=
Y
\left(
1-2e^2+e^4
\right)
$$

---

## Passo 3 — distribuir $Y$

$$
1+e^2
=
Y-2Ye^2+Ye^4
$$

---

## Passo 4 — levar todos os termos para um lado

$$
Ye^4
-
(2Y+1)e^2
+
(Y-1)
=
0
$$

Essa é uma equação quadrática em $e^2$.

Defina:

$$
q=e^2
$$

Então:

$$
Yq^2
-
(2Y+1)q
+
(Y-1)
=
0
$$

---

## Passo 5 — aplicar a fórmula quadrática

Para:

$$
aq^2+bq+c=0
$$

temos:

$$
a=Y
$$

$$
b=-(2Y+1)
$$

$$
c=Y-1
$$

Logo:

$$
q
=
\frac{
2Y+1
\pm
\sqrt{
(2Y+1)^2
-
4Y(Y-1)
}
}{
2Y
}
$$

---

## Passo 6 — simplificar o discriminante

$$
(2Y+1)^2
=
4Y^2+4Y+1
$$

e:

$$
4Y(Y-1)
=
4Y^2-4Y
$$

portanto:

$$
(2Y+1)^2-4Y(Y-1)
=
4Y^2+4Y+1-4Y^2+4Y
$$

$$
=
8Y+1
$$

Assim:

$$
q
=
\frac{
2Y+1
\pm
\sqrt{8Y+1}
}{
2Y
}
$$

Como:

$$
q=e^2
$$

temos:

$$
e^2
=
\frac{
2Y+1
\pm
\sqrt{8Y+1}
}{
2Y
}
$$

---

## Passo 7 — escolher o ramo físico

Para uma colisão passiva comum:

$$
0\le e\le1
$$

O ramo com sinal positivo produz a solução não física para esse domínio. Portanto utiliza-se o ramo negativo:

$$
e^2
=
\frac{
2Y+1-\sqrt{8Y+1}
}{
2Y
}
$$

e finalmente:

$$
\boxed{
e=
\sqrt{
\frac{
2Y+1-\sqrt{8Y+1}
}{
2Y
}
}
}
$$

com:

$$
Y=A P_G+B
$$

Portanto, a forma explícita equivalente é:

$$
\boxed{
e(P_G)=
\sqrt{
\frac{
2(A P_G+B)+1
-
\sqrt{
8(A P_G+B)+1
}
}{
2(A P_G+B)
}
}
}
$$

> [!important]
> Essa expressão explícita para $e(P_G)$ é uma **derivação algébrica da Eq. (6)**. Ela não é apresentada dessa forma no artigo; o artigo imprime a relação implícita/linearizada em $P_G$.

---

# 4. Forma equivalente usando diretamente os parâmetros mecânicos

A Eq. (6) também pode ser escrita sem introduzir $A$ e $B$:

$$
\frac{1+e^2}{(1-e^2)^2}
=
\frac{
2\pi R K_iP_G
+
4\pi G D_WK_i
}{
4F_D^2
}
$$

Separando os dois termos:

$$
\frac{1+e^2}{(1-e^2)^2}
=
\frac{
2\pi R K_iP_G
}{
4F_D^2
}
+
\frac{
4\pi G D_WK_i
}{
4F_D^2
}
$$

Simplificando o primeiro termo:

$$
\frac{2}{4}
=
\frac{1}{2}
$$

então:

$$
\frac{
2\pi R K_iP_G
}{
4F_D^2
}
=
\frac{
\pi R K_i
}{
2F_D^2
}P_G
$$

No segundo:

$$
\frac{4}{4}=1
$$

logo:

$$
\frac{
4\pi G D_WK_i
}{
4F_D^2
}
=
\frac{
\pi G D_WK_i
}{
F_D^2
}
$$

Portanto:

$$
\frac{1+e^2}{(1-e^2)^2}
=
\underbrace{
\frac{\pi R K_i}{2F_D^2}
}_{A}
P_G
+
\underbrace{
\frac{\pi G D_WK_i}{F_D^2}
}_{B}
$$

que reproduz exatamente:

$$
\boxed{
A=
\frac{\pi R K_i}{2F_D^2}
}
$$

e:

$$
\boxed{
B=
\frac{\pi G D_WK_i}{F_D^2}
}
$$

---

# 5. O fator numérico importante

O coeficiente associado à pressão contém explicitamente:

$$
\boxed{
\frac{1}{2}
}
$$

porque:

$$
\frac{
2\pi R K_iP_G
}{
4F_D^2
}
=
\frac{
\pi R K_i
}{
2F_D^2
}P_G
$$

Enquanto o termo associado à parede não contém esse fator:

$$
\frac{
4\pi G D_WK_i
}{
4F_D^2
}
=
\frac{
\pi G D_WK_i
}{
F_D^2
}
$$

Daí também resulta:

$$
\frac{B}{A}
=
\frac{
\frac{\pi G D_WK_i}{F_D^2}
}{
\frac{\pi R K_i}{2F_D^2}
}
$$

Cancelando $\pi$, $K_i$ e $F_D^2$:

$$
\frac{B}{A}
=
G D_W
\frac{2}{R}
$$

portanto:

$$
\boxed{
\frac{B}{A}
=
\frac{2GD_W}{R}
}
\tag{7}
$$

A própria análise dimensional confirma:

$$
\left[
\frac{B}{A}
\right]
=
\frac{1}{\mathrm{Pa^{-1}}}
=
\mathrm{Pa}
$$

e:

$$
\left[
\frac{2GD_W}{R}
\right]
=
\mathrm{Pa}
\frac{\mathrm{m}}{\mathrm{m}}
=
\mathrm{Pa}
$$

---

# 6. Comparação com a transcrição antiga

## Versão final corrigida

A versão final do editor contém:

$$
\boxed{
\frac{1+e^2}{(1-e^2)^2}
=
A P_G+B
}
$$

com:

$$
\boxed{
A=
\frac{\pi R K_i}{2F_D^2}
}
$$

e:

$$
\boxed{
B=
\frac{\pi G D_WK_i}{F_D^2}
}
$$

A transcrição que já estávamos usando anteriormente nesta pesquisa possui **essa mesma estrutura**, inclusive o fator:

$$
\boxed{\frac{1}{2}}
$$

na definição de $A$. 

Além disso, um material anterior dos próprios autores, intitulado **Final Model**, também apresenta:

$$
\frac{1+e^2}{(1-e^2)^2}
=
\frac{
(2\pi RP_G+4\pi GD_W)K_i
}{
4F_D^2
}
$$

e:

$$
A=
\frac{\pi RK_i}{2F_D^2},
\qquad
B=
\frac{\pi GD_WK_i}{F_D^2}
$$

bem como:

$$
\frac BA=\frac{2GD_W}{R}
$$

ou seja, **não encontrei diferença de fator entre esse material dos autores e a versão final publicada**. [Indico](https://indico.global/event/424/contributions/3153/attachments/1149/1904/The_Coefficient_of_Restitution_of_Inflatable_Balls.pdf?utm_source=chatgpt.com)

> [!warning]
> O editor confirma que houve uma correção em **9 de outubro de 2015**, mas não especifica publicamente, na página editorial encontrada, qual termo, frase, equação ou número foi alterado. Portanto, não é correto afirmar que a correção editorial introduziu o fator $1/2$, alterou $(1-e^2)^2$, mudou $A$, mudou $B$ ou modificou a Eq. (6) sem localizar documentação editorial que diga isso. [DOI](https://doi.org/10.1139/cjp-2015-0378?urlappend=%3Futm_source%3Dresearchgate.net%26utm_medium%3Darticle\&utm_source=chatgpt.com)

Assim, para registro rigoroso:

**Diferença de fator confirmada entre a transcrição antiga verificável e a versão final:**

$$
\boxed{\text{nenhuma identificada}}
$$

**Correção editorial confirmada:**

$$
\boxed{\text{sim, em 9 de outubro de 2015}}
$$

**Conteúdo específico da correção identificado publicamente:**

$$
\boxed{\text{não}}
$$

---

# 7. Bolas usadas na validação experimental

O artigo testa três bolas comerciais identificadas na **Tabela 1**. [ResearchGate](https://www.researchgate.net/publication/281791329_The_coefficient_of_restitution_of_pressurized_balls_a_mechanistic_model)

| Tipo | Fabricante | Modelo |
|---|---|---|
| Basquete | Wilson | **WTB0935** |
| Futebol de campo | Nike | **SC2400-471** |
| Vôlei | Wilson | **WTH3501** |

Os experimentos consistiram em quedas sobre um **piso rígido**, utilizando duas alturas:

$$
H=0{,}75\ \mathrm{m}
$$

e:

$$
H=1{,}50\ \mathrm{m}
$$

A faixa experimental de pressão manométrica foi:

$$
\boxed{
0\le P_G\le100\ \mathrm{kPa}
}
$$ :chatgpt-content-reference{index="8"}


---

# 8. Faixa efetivamente usada para avaliar o ajuste

É importante separar **faixa experimental** de **faixa em que o modelo apresentou boa concordância**.

## Faixa experimental

$$
\boxed{
P_G=0\text{–}100\ \mathrm{kPa}
}
$$

Porém, os pontos com:

$$
P_G=0
$$

**não foram incluídos nos ajustes da Eq. (6)**. Isso é indicado explicitamente na legenda da Fig. 3. :chatgpt-content-reference{index="9"}

---

## Região de melhor validação

Os autores destacam:

$$
\boxed{
P_G>25\ \mathrm{kPa}
}
$$

Nessa região, a diferença entre valores observados e previstos de $e$ apresentou dispersão inferior a aproximadamente:

$$
2{,}5\%
$$

e nenhum ponto individual ficou além de aproximadamente:

$$
1{,}5\%
$$

do valor previsto. :chatgpt-content-reference{index="10"}

Portanto, a maneira mais rigorosa de registrar é:

> **Georgallas & Landry testaram as bolas entre 0 e 100 kPa de pressão manométrica; os pontos em 0 kPa não entraram nos ajustes e os autores consideram a concordância do modelo particularmente boa para $P_G>25$ kPa.**

---

# 9. Limite físico do modelo

O resultado não deve ser tratado como uma lei universal de COR para qualquer colisão.

A derivação utiliza a aproximação de pequena deformação:

$$
x\ll R
$$

e também assume:

$$
\frac{1}{2}kx^2\gg mgx
$$

O próprio artigo explica que, em pressões baixas, a bola deforma mais e a hipótese:

$$
x\ll R
$$

deixa de funcionar bem. Os autores relatam deformações da ordem de:

$$
x\approx2\ \mathrm{cm}
$$

nas baixas pressões, correspondendo aproximadamente a:

$$
\frac{x}{R}\approx0{,}2
$$

para as bolas do ensaio. Isso ajuda a explicar por que a concordância piora abaixo de aproximadamente $25$ kPa. :chatgpt-content-reference{index="11"}

---

# 10. Resultado para guardar no modelo

> [!summary] Equação de Georgallas–Landry — versão final corrigida
> **Localização:** p. 44, Eq. (6), *Canadian Journal of Physics* 94(1), 42–46.
>
> $$
> \frac{1+e^2}{(1-e^2)^2}
> =
> A P_G+B
> $$
>
> com:
>
> $$
> A=
> \frac{\pi R K_i}{2F_D^2}
> $$
>
> $$
> B=
> \frac{\pi G D_WK_i}{F_D^2}
> $$
>
> e:
>
> $$
> \frac BA=
> \frac{2GD_W}{R}
> $$
>
> Forma explícita derivada:
>
> $$
> e(P_G)=
> \sqrt{
> \frac{
> 2(A P_G+B)+1
> -
> \sqrt{8(A P_G+B)+1}
> }{
> 2(A P_G+B)
> }
> }
> $$
>
> **Bolas:** Wilson WTB0935, Nike SC2400-471 e Wilson WTH3501.
>
> **Faixa ensaiada:** $0$–$100$ kPa gauge.
>
> **$P_G=0$:** não incluído nos ajustes.
>
> **Região em que os autores reportam melhor concordância:** $P_G>25$ kPa.
>
> **Correção editorial:** confirmada em 09/10/2015, mas o editor não identifica publicamente no registro encontrado qual elemento específico foi alterado. :chatgpt-content-reference{index="12"}

**Dica para o seu projeto:** eu salvaria no banco de física duas coisas separadas: `GeorgallasLandryEquation` como a **equação documental original** e `solveGeorgallasLandryCOR()` como a **forma explícita derivada para código**. Assim você nunca mistura uma equação realmente publicada com uma transformação matemática feita depois para implementação.