Sim. O erro foi meu: entrou um marcador interno de citação **dentro do bloco LaTeX**, algo parecido com:

```
\boxed{...} :chatgpt-content-reference...
```

O KaTeX tenta interpretar aquilo como matemática e quebra. No seu print aparece exatamente isso.

Use a versão limpa abaixo. Ela é segura para **Obsidian/KaTeX/Markdown**:

## Elasticidade da parede

Para a contribuição da parede da bola, o modelo utiliza o módulo de cisalhamento \(G\).

Após desenvolver a geometria da deformação da parede e novamente assumir pequenas deformações, Georgallas e Landry obtêm:

\[ F_W = 4\pi G D_W x \tag{4} \]

onde:

- \(F_W\) = força elástica associada à parede da bola;
- \(G\) = módulo de cisalhamento do material da parede;
- \(D_W\) = espessura da parede;
- \(x\) = deformação da bola.

A contribuição da pressão interna havia sido aproximada por:

\[ F_P = 2\pi R P_G x \tag{3} \]

onde \(R\) é o raio da bola e \(P_G\) é a pressão manométrica interna.

Somando a contribuição da pressão com a contribuição da parede:

\[ F_R = F_P + F_W \]

portanto:

\[ F_R = \left( 2\pi R P_G + 4\pi G D_W \right)x \tag{5} \]

Como essa expressão tem a forma de uma mola linear,

\[ F_R = kx \]

podemos identificar a rigidez efetiva aproximada como:

\[ k = 2\pi R P_G + 4\pi G D_W \]

Assim, conceitualmente:

\[ k = k_{\mathrm{pressao}} + k_{\mathrm{parede}} \]

com:

\[ k_{\mathrm{pressao}} = 2\pi R P_G \]

e

\[ k_{\mathrm{parede}} = 4\pi G D_W \]

---

## Dissipação e restituição

O modelo introduz uma força dissipativa média \(F_D\), considerada aproximadamente constante em magnitude durante compressão e restituição.

Na fase de compressão:

\[ K_i = \frac{1}{2}kx^2 - mgx + F_Dx \]

Na restituição:

\[ K_f = e^2K_i = \frac{1}{2}kx^2 - mgx - F_Dx \]

Somando as duas relações:

\[ K_i(1+e^2) = kx^2 - 2mgx \]

Subtraindo:

\[ K_i(1-e^2) = 2F_Dx \]

Da segunda expressão:

\[ x = \frac{K_i(1-e^2)}{2F_D} \]

Substituindo na primeira e desprezando o termo gravitacional quando:

\[ \frac{1}{2}kx^2 \gg mgx \]

obtém-se:

\[ \frac{1+e^2}{(1-e^2)^2} = \frac{kK_i}{4F_D^2} \]

Como:

\[ k = 2\pi RP_G + 4\pi GD_W \]

então:

\[ \frac{1+e^2}{(1-e^2)^2} = \frac{\pi R K_i}{2F_D^2}P_G + \frac{\pi G D_W K_i}{F_D^2} \]

Definindo:

\[ A = \frac{\pi R K_i}{2F_D^2} \]

e:

\[ B = \frac{\pi G D_W K_i}{F_D^2} \]

chega-se à equação principal:

\[ \boxed{ \frac{1+e^2}{(1-e^2)^2} = A P_G + B } \tag{6} \]

E:

\[ \boxed{ \frac{B}{A} = \frac{2GD_W}{R} } \tag{7} \]

### O que causou especificamente o erro

No texto anterior ficou algo equivalente a:

```
\boxed{F_W=4\pi GD_Wx}\tag{4} :chatgpt-content-reference...
```

O problema não está em:

```
\tag{4}
```

nem em:

```
\boxed{...}
```

O problema foi o **marcador de referência parar dentro da matemática**.

Para o seu material no Obsidian, eu recomendo usar sempre este padrão:

```
$$
F_W = 4\pi G D_W x
\tag{4}
$$
```

e colocar fonte/citação **depois do bloco**, nunca dentro dele.

**Dica:** para esse seu banco de física das bolas, eu usaria `$$ ... $$` em todas as equações importantes. É bem mais resistente a erros de renderização do que misturar `\[` `\]`, `\boxed{}` e referências no mesmo trecho.

---------------

# Georgallas & Landry — equação final corrigida para restituição de bolas pressurizadas

## Referência

**Georgallas, A.; Landry, G.** _The coefficient of restitution of pressurized balls: a mechanistic model_. **Canadian Journal of Physics**, v. 94, n. 1, p. 42–46, 2016. DOI: `10.1139/cjp-2015-0378`.

O editor informa explicitamente que uma **correção foi feita na versão e-First em 9 de outubro de 2015**, antes da publicação da edição final. A versão online atual e a versão impressa são declaradas idênticas e ambas já contêm essa correção. Não localizei um _corrigendum_ separado descrevendo qual expressão ou trecho foi alterado. [DOI](https://doi.org/10.1139/cjp-2015-0378?urlappend=%3Futm_source%3Dresearchgate.net%26utm_medium%3Darticle&utm_source=chatgpt.com)

> [!important]  
> Portanto, a referência autoritativa deve ser a **versão final corrigida**, e não uma reconstrução secundária da fórmula. Também não é justificável atribuir a correção editorial a um fator específico da equação sem documentação do editor dizendo isso.

---

# 1. Equação principal exatamente como aparece na versão final

A forma final do modelo aparece na seção **2.3 — Energy considerations at the impact**, na **página 44**, como **equação (6)**. O texto tipografado chega primeiro à forma mecânica expandida e, na mesma equação, escreve a forma linear em pressão: [ResearchGate](https://www.researchgate.net/publication/281791329_The_coefficient_of_restitution_of_pressurized_balls_a_mechanistic_model)

\[ \frac{1+e^2}{(1-e^2)^2} = \frac{ 2\pi R K_i P_G + 4\pi G D_W K_i }{ 4F_D^2 } \quad \mathrm{or} \quad \frac{1+e^2}{(1-e^2)^2} = A P_G+B \tag{6} \]

Imediatamente abaixo, o artigo define:

\[ A= \frac{\pi R K_i}{2F_D^2} \]

e

\[ B= \frac{\pi G D_W K_i}{F_D^2} \]

e então fornece:

\[ \frac{B}{A} = \frac{2GD_W}{R} \tag{7} \]

Essas são as formas presentes no artigo final corrigido. [ResearchGate](https://www.researchgate.net/publication/281791329_The_coefficient_of_restitution_of_pressurized_balls_a_mechanistic_model)

---

## 1.1 Variáveis

|Símbolo|Significado|Unidade SI|
|---|---|---|
|$e$|coeficiente de restituição|adimensional|
|$P_G$|pressão manométrica interna da bola|Pa|
|$R$|raio da bola|m|
|$K_i$|energia cinética imediatamente antes do impacto|J|
|$G$|módulo de cisalhamento da parede|Pa|
|$D_W$|espessura da parede|m|
|$F_D$|força dissipativa média adotada pelo modelo|N|
|$A$|coeficiente angular do ajuste em função de $P_G$|Pa$^{-1}$|
|$B$|intercepto do ajuste|adimensional|

O artigo define anteriormente a força restauradora total como:

\[ F_R= \left( 2\pi R P_G + 4\pi G D_W \right)x = kx \tag{5} \]

de modo que:

\[ k= 2\pi R P_G + 4\pi G D_W \]

O primeiro termo representa a contribuição associada à **pressão interna**, enquanto o segundo representa a contribuição da **deformação da parede**. [ResearchGate](https://www.researchgate.net/publication/281791329_The_coefficient_of_restitution_of_pressurized_balls_a_mechanistic_model)

---

# 2. Verificação dimensional da equação publicada

O lado esquerdo da Eq. (6) é:

\[ \frac{1+e^2}{(1-e^2)^2} \]

Como $e$ é adimensional:

\[ \left[ \frac{1+e^2}{(1-e^2)^2} \right] =1 \]

Portanto, todo o lado direito também precisa ser adimensional.

---

## 2.1 Unidade de $A$

Da definição publicada:

\[ A= \frac{\pi R K_i}{2F_D^2} \]

Ignorando os fatores adimensionais $\pi$ e $2$:

\[ [A] = \frac{[R][K_i]}{[F_D]^2} \]

Como:

\[ [R]=\mathrm{m} \]\[ [K_i]=\mathrm{J} = \mathrm{N\,m} \]\[ [F_D]=\mathrm{N} \]

temos:

\[ [A] = \frac{ \mathrm{m} \left(\mathrm{N\,m}\right) }{ \mathrm{N^2} } \]\[ [A] = \frac{\mathrm{m^2}}{\mathrm{N}} \]

Como:

\[ 1\ \mathrm{Pa} = \frac{\mathrm{N}}{\mathrm{m^2}} \]

então:

\[ \boxed{ [A]=\mathrm{Pa^{-1}} } \]

Logo:

\[ [A P_G] = \mathrm{Pa^{-1}}\mathrm{Pa} = 1 \]

---

## 2.2 Unidade de $B$

Pela expressão publicada:

\[ B= \frac{\pi G D_W K_i}{F_D^2} \]

Portanto:

\[ [B] = \frac{ [G][D_W][K_i] }{ [F_D]^2 } \]

Substituindo:

\[ [G] = \mathrm{Pa} = \frac{\mathrm{N}}{\mathrm{m^2}} \]\[ [D_W]=\mathrm{m} \]\[ [K_i]=\mathrm{N\,m} \]

temos:

\[ [B] = \frac{ \left( \frac{\mathrm{N}}{\mathrm{m^2}} \right) (\mathrm{m}) (\mathrm{N\,m}) }{ \mathrm{N^2} } \]\[ [B] = \frac{\mathrm{N^2}}{\mathrm{N^2}} \]\[ \boxed{ [B]=1 } \]

Portanto, a Eq. (6) é dimensionalmente consistente:

\[ \boxed{ \frac{1+e^2}{(1-e^2)^2} = A P_G+B } \]

com ambos os lados adimensionais.

---

# 3. Derivação algébrica da forma equivalente explícita para $e$

A equação impressa no artigo fornece implicitamente $e$ em função da pressão:

\[ \frac{1+e^2}{(1-e^2)^2} = A P_G+B \]

Para uma implementação computacional, é útil resolver a expressão explicitamente para $e$.

Defina:

\[ Y=A P_G+B \]

Como:

\[ [A P_G]=1 \]

e:

\[ [B]=1 \]

temos:

\[ [Y]=1 \]

ou seja, $Y$ é adimensional.

Agora:

\[ \frac{1+e^2}{(1-e^2)^2} = Y \]

---

## Passo 1 — eliminar o denominador

\[ 1+e^2 = Y(1-e^2)^2 \]

---

## Passo 2 — expandir o quadrado

\[ (1-e^2)^2 = 1-2e^2+e^4 \]

portanto:

\[ 1+e^2 = Y \left( 1-2e^2+e^4 \right) \]

---

## Passo 3 — distribuir $Y$

\[ 1+e^2 = Y-2Ye^2+Ye^4 \]

---

## Passo 4 — levar todos os termos para um lado

\[ Ye^4 - (2Y+1)e^2 + (Y-1) = 0 \]

Essa é uma equação quadrática em $e^2$.

Defina:

\[ q=e^2 \]

Então:

\[ Yq^2 - (2Y+1)q + (Y-1) = 0 \]

---

## Passo 5 — aplicar a fórmula quadrática

Para:

\[ aq^2+bq+c=0 \]

temos:

\[ a=Y \]\[ b=-(2Y+1) \]\[ c=Y-1 \]

Logo:

\[ q = \frac{ 2Y+1 \pm \sqrt{ (2Y+1)^2 - 4Y(Y-1) } }{ 2Y } \]

---

## Passo 6 — simplificar o discriminante

\[ (2Y+1)^2 = 4Y^2+4Y+1 \]

e:

\[ 4Y(Y-1) = 4Y^2-4Y \]

portanto:

\[ (2Y+1)^2-4Y(Y-1) = 4Y^2+4Y+1-4Y^2+4Y \]\[ = 8Y+1 \]

Assim:

\[ q = \frac{ 2Y+1 \pm \sqrt{8Y+1} }{ 2Y } \]

Como:

\[ q=e^2 \]

temos:

\[ e^2 = \frac{ 2Y+1 \pm \sqrt{8Y+1} }{ 2Y } \]

---

## Passo 7 — escolher o ramo físico

Para uma colisão passiva comum:

\[ 0\le e\le1 \]

O ramo com sinal positivo produz a solução não física para esse domínio. Portanto utiliza-se o ramo negativo:

\[ e^2 = \frac{ 2Y+1-\sqrt{8Y+1} }{ 2Y } \]

e finalmente:

\[ \boxed{ e= \sqrt{ \frac{ 2Y+1-\sqrt{8Y+1} }{ 2Y } } } \]

com:

\[ Y=A P_G+B \]

Portanto, a forma explícita equivalente é:

\[ \boxed{ e(P_G)= \sqrt{ \frac{ 2(A P_G+B)+1 - \sqrt{ 8(A P_G+B)+1 } }{ 2(A P_G+B) } } } \]

> [!important]  
> Essa expressão explícita para $e(P_G)$ é uma **derivação algébrica da Eq. (6)**. Ela não é apresentada dessa forma no artigo; o artigo imprime a relação implícita/linearizada em $P_G$.

---

# 4. Forma equivalente usando diretamente os parâmetros mecânicos

A Eq. (6) também pode ser escrita sem introduzir $A$ e $B$:

\[ \frac{1+e^2}{(1-e^2)^2} = \frac{ 2\pi R K_iP_G + 4\pi G D_WK_i }{ 4F_D^2 } \]

Separando os dois termos:

\[ \frac{1+e^2}{(1-e^2)^2} = \frac{ 2\pi R K_iP_G }{ 4F_D^2 } + \frac{ 4\pi G D_WK_i }{ 4F_D^2 } \]

Simplificando o primeiro termo:

\[ \frac{2}{4} = \frac{1}{2} \]

então:

\[ \frac{ 2\pi R K_iP_G }{ 4F_D^2 } = \frac{ \pi R K_i }{ 2F_D^2 }P_G \]

No segundo:

\[ \frac{4}{4}=1 \]

logo:

\[ \frac{ 4\pi G D_WK_i }{ 4F_D^2 } = \frac{ \pi G D_WK_i }{ F_D^2 } \]

Portanto:

\[ \frac{1+e^2}{(1-e^2)^2} = \underbrace{ \frac{\pi R K_i}{2F_D^2} }_{A} P_G + \underbrace{ \frac{\pi G D_WK_i}{F_D^2} }_{B} \]

que reproduz exatamente:

\[ \boxed{ A= \frac{\pi R K_i}{2F_D^2} } \]

e:

\[ \boxed{ B= \frac{\pi G D_WK_i}{F_D^2} } \]

---

# 5. O fator numérico importante

O coeficiente associado à pressão contém explicitamente:

\[ \boxed{ \frac{1}{2} } \]

porque:

\[ \frac{ 2\pi R K_iP_G }{ 4F_D^2 } = \frac{ \pi R K_i }{ 2F_D^2 }P_G \]

Enquanto o termo associado à parede não contém esse fator:

\[ \frac{ 4\pi G D_WK_i }{ 4F_D^2 } = \frac{ \pi G D_WK_i }{ F_D^2 } \]

Daí também resulta:

\[ \frac{B}{A} = \frac{ \frac{\pi G D_WK_i}{F_D^2} }{ \frac{\pi R K_i}{2F_D^2} } \]

Cancelando $\pi$, $K_i$ e $F_D^2$:

\[ \frac{B}{A} = G D_W \frac{2}{R} \]

portanto:

\[ \boxed{ \frac{B}{A} = \frac{2GD_W}{R} } \tag{7} \]

A própria análise dimensional confirma:

\[ \left[ \frac{B}{A} \right] = \frac{1}{\mathrm{Pa^{-1}}} = \mathrm{Pa} \]

e:

\[ \left[ \frac{2GD_W}{R} \right] = \mathrm{Pa} \frac{\mathrm{m}}{\mathrm{m}} = \mathrm{Pa} \]

---

# 6. Comparação com a transcrição antiga

## Versão final corrigida

A versão final do editor contém:

\[ \boxed{ \frac{1+e^2}{(1-e^2)^2} = A P_G+B } \]

com:

\[ \boxed{ A= \frac{\pi R K_i}{2F_D^2} } \]

e:

\[ \boxed{ B= \frac{\pi G D_WK_i}{F_D^2} } \]

A transcrição que já estávamos usando anteriormente nesta pesquisa possui **essa mesma estrutura**, inclusive o fator:

\[ \boxed{\frac{1}{2}} \]

na definição de $A$.

Além disso, um material anterior dos próprios autores, intitulado **Final Model**, também apresenta:

\[ \frac{1+e^2}{(1-e^2)^2} = \frac{ (2\pi RP_G+4\pi GD_W)K_i }{ 4F_D^2 } \]

e:

\[ A= \frac{\pi RK_i}{2F_D^2}, \qquad B= \frac{\pi GD_WK_i}{F_D^2} \]

bem como:

\[ \frac BA=\frac{2GD_W}{R} \]

ou seja, **não encontrei diferença de fator entre esse material dos autores e a versão final publicada**. [Indico](https://indico.global/event/424/contributions/3153/attachments/1149/1904/The_Coefficient_of_Restitution_of_Inflatable_Balls.pdf?utm_source=chatgpt.com)

> [!warning]  
> O editor confirma que houve uma correção em **9 de outubro de 2015**, mas não especifica publicamente, na página editorial encontrada, qual termo, frase, equação ou número foi alterado. Portanto, não é correto afirmar que a correção editorial introduziu o fator $1/2$, alterou $(1-e^2)^2$, mudou $A$, mudou $B$ ou modificou a Eq. (6) sem localizar documentação editorial que diga isso. [DOI](https://doi.org/10.1139/cjp-2015-0378?urlappend=%3Futm_source%3Dresearchgate.net%26utm_medium%3Darticle&utm_source=chatgpt.com)

Assim, para registro rigoroso:

**Diferença de fator confirmada entre a transcrição antiga verificável e a versão final:**

\[ \boxed{\text{nenhuma identificada}} \]

**Correção editorial confirmada:**

\[ \boxed{\text{sim, em 9 de outubro de 2015}} \]

**Conteúdo específico da correção identificado publicamente:**

\[ \boxed{\text{não}} \]

---

# 7. Bolas usadas na validação experimental

O artigo testa três bolas comerciais identificadas na **Tabela 1**. [ResearchGate](https://www.researchgate.net/publication/281791329_The_coefficient_of_restitution_of_pressurized_balls_a_mechanistic_model)

|Tipo|Fabricante|Modelo|
|---|---|---|
|Basquete|Wilson|**WTB0935**|
|Futebol de campo|Nike|**SC2400-471**|
|Vôlei|Wilson|**WTH3501**|

Os experimentos consistiram em quedas sobre um **piso rígido**, utilizando duas alturas:

\[ H=0{,}75\ \mathrm{m} \]

e:

\[ H=1{,}50\ \mathrm{m} \]

A faixa experimental de pressão manométrica foi:

\[ \boxed{ 0\le P_G\le100\ \mathrm{kPa} } $$ :chatgpt-content-reference{index="8"} --- # 8. Faixa efetivamente usada para avaliar o ajuste É importante separar **faixa experimental** de **faixa em que o modelo apresentou boa concordância**. ## Faixa experimental \]

\boxed{  
P_G=0\text{–}100\ \mathrm{kPa}  
}

\[ Porém, os pontos com: \]

P_G=0

\[ **não foram incluídos nos ajustes da Eq. (6)**. Isso é indicado explicitamente na legenda da Fig. 3. :chatgpt-content-reference{index="9"} --- ## Região de melhor validação Os autores destacam: \]

\boxed{  
P_G>25\ \mathrm{kPa}  
}

\[ Nessa região, a diferença entre valores observados e previstos de $e$ apresentou dispersão inferior a aproximadamente: \]

2{,}5%

\[ e nenhum ponto individual ficou além de aproximadamente: \]

1{,}5%

\[ do valor previsto. :chatgpt-content-reference{index="10"} Portanto, a maneira mais rigorosa de registrar é: > **Georgallas & Landry testaram as bolas entre 0 e 100 kPa de pressão manométrica; os pontos em 0 kPa não entraram nos ajustes e os autores consideram a concordância do modelo particularmente boa para $P_G>25$ kPa.** --- # 9. Limite físico do modelo O resultado não deve ser tratado como uma lei universal de COR para qualquer colisão. A derivação utiliza a aproximação de pequena deformação: \]

x\ll R

\[ e também assume: \]

\frac{1}{2}kx^2\gg mgx

\[ O próprio artigo explica que, em pressões baixas, a bola deforma mais e a hipótese: \]

x\ll R

\[ deixa de funcionar bem. Os autores relatam deformações da ordem de: \]

x\approx2\ \mathrm{cm}

\[ nas baixas pressões, correspondendo aproximadamente a: \]

\frac{x}{R}\approx0{,}2

\[ para as bolas do ensaio. Isso ajuda a explicar por que a concordância piora abaixo de aproximadamente $25$ kPa. :chatgpt-content-reference{index="11"} --- # 10. Resultado para guardar no modelo > [!summary] Equação de Georgallas–Landry — versão final corrigida > **Localização:** p. 44, Eq. (6), *Canadian Journal of Physics* 94(1), 42–46. > > $$ > \frac{1+e^2}{(1-e^2)^2} > = > A P_G+B > $$ > > com: > > $$ > A= > \frac{\pi R K_i}{2F_D^2} > $$ > > $$ > B= > \frac{\pi G D_WK_i}{F_D^2} > $$ > > e: > > $$ > \frac BA= > \frac{2GD_W}{R} > $$ > > Forma explícita derivada: > > $$ > e(P_G)= > \sqrt{ > \frac{ > 2(A P_G+B)+1 > - > \sqrt{8(A P_G+B)+1} > }{ > 2(A P_G+B) > } > } > $$ > > **Bolas:** Wilson WTB0935, Nike SC2400-471 e Wilson WTH3501. > > **Faixa ensaiada:** $0$–$100$ kPa gauge. > > **$P_G=0$:** não incluído nos ajustes. > > **Região em que os autores reportam melhor concordância:** $P_G>25$ kPa. > > **Correção editorial:** confirmada em 09/10/2015, mas o editor não identifica publicamente no registro encontrado qual elemento específico foi alterado. :chatgpt-content-reference{index="12"} **Dica para o seu projeto:** eu salvaria no banco de física duas coisas separadas: `GeorgallasLandryEquation` como a **equação documental original** e `solveGeorgallasLandryCOR()` como a **forma explícita derivada para código**. Assim você nunca mistura uma equação realmente publicada com uma transformação matemática feita depois para implementação. \]