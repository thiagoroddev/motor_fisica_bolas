Encontrei a versão que você está procurando. O ponto mais importante é que **a versão final publicada no volume do periódico já contém a correção editorial**; não devemos usar uma transcrição antiga da versão e-First como referência matemática.

## 1. Identificação da versão editorial final

**Artigo:** *The coefficient of restitution of pressurized balls: a mechanistic model*  
**Autores:** Alex Georgallas; Gaëtan Landry  
**Periódico:** *Canadian Journal of Physics*  
**Volume:** 94, nº 1  
**Páginas:** 42–46  
**Ano do fascículo:** 2016  
**DOI:** `10.1139/cjp-2015-0378`

A página oficial registra o manuscrito aceito online em **14 de setembro de 2015** e traz explicitamente a nota de que houve uma correção na versão e-First em **9 de outubro de 2015**, antes da publicação do fascículo. O próprio editor afirma que as versões online e impressa atuais são idênticas e já contêm a correção. [DOI](https://doi.org/10.1139/cjp-2015-0378?urlappend=%3Futm_source%3Dresearchgate.net%26utm_medium%3Darticle\&utm_source=chatgpt.com)

[Página oficial do artigo — Canadian Science Publishing](https://doi.org/10.1139/cjp-2015-0378?urlappend=%3Futm_source%3Dresearchgate.net%26utm_medium%3Darticle&utm_source=chatgpt.com)

[PDF editorial direto — Canadian Science Publishing](https://cdnsciencepub.com/doi/pdf/10.1139/cjp-2015-0378?utm_source=chatgpt.com)

Existe também uma cópia integral fornecida pelo autor no ResearchGate; ela reproduz a paginação editorial do *Canadian Journal of Physics* e, crucialmente, contém a própria nota da correção na primeira página. [ResearchGate](https://www.researchgate.net/publication/281791329_The_coefficient_of_restitution_of_pressurized_balls_a_mechanistic_model)

[Cópia integral disponibilizada pelo autor](https://www.researchgate.net/publication/281791329_The_coefficient_of_restitution_of_pressurized_balls_a_mechanistic_model?utm_source=chatgpt.com)

### Status da correção

Nas fontes editoriais que localizei, **não aparece um corrigendum/erratum separado com outro DOI**. A correção foi feita diretamente no artigo e-First antes do fascículo final. Portanto, para equações, fatores numéricos e parâmetros, a fonte normativa é a **versão atual do DOI / PDF final**, não uma cópia e-First anterior. [DOI](https://doi.org/10.1139/cjp-2015-0378?urlappend=%3Futm_source%3Dresearchgate.net%26utm_medium%3Darticle\&utm_source=chatgpt.com)

---

# 2. Equação principal corrigida

A forma final do modelo aparece na **página 44, equação (6)**.

O artigo parte de

\[
\frac{1+e^2}{(1-e^2)^2}
\simeq
\frac{kK_i}{4F_D^2},
\]

e, usando a rigidez efetiva

\[
k=2\pi R P_G+4\pi G D_W,
\]

obtém a equação principal:

\[
\boxed{
\frac{1+e^2}{(1-e^2)^2}
=
\frac{
2\pi R K_i P_G
+
4\pi G D_W K_i
}{
4F_D^2
}
=
A P_G+B
}
\tag{6}
\]

Essa é a relação que é ajustada aos dados experimentais. [ResearchGate](https://www.researchgate.net/publication/281791329_The_coefficient_of_restitution_of_pressurized_balls_a_mechanistic_model)

Logo abaixo, ainda na página 44, o artigo define:

\[
\boxed{
A=\frac{\pi R K_i}{2F_D^2}
}
\]

e

\[
\boxed{
B=\frac{\pi G D_WK_i}{F_D^2}
}
\]

e então:

\[
\boxed{
\frac{B}{A}=\frac{2GD_W}{R}
}
\tag{7}
\] :chatgpt-content-reference{index="7"}


Esse último resultado é particularmente importante porque permite extrair o **módulo de cisalhamento efetivo da parede**, \(G\), a partir dos parâmetros experimentais \(A\) e \(B\).

---

# 3. Símbolos do modelo

O artigo **não possui uma tabela formal de nomenclatura**; os autores introduzem os símbolos durante a derivação. :chatgpt-content-reference{index="8"}

A nomenclatura relevante reconstruída diretamente do texto é:

| Símbolo | Significado | Unidade |
|---|---|---:|
| \(e\) | coeficiente de restituição, \(e=|v_f|/|v_i|\) | adimensional |
| \(v_i\) | velocidade imediatamente antes do impacto | m/s |
| \(v_f\) | velocidade imediatamente após o impacto | m/s |
| \(P_i\) | pressão interna inicial absoluta | Pa |
| \(P_0\) | pressão externa/atmosférica | Pa |
| \(P_G=P_i-P_0\) | pressão manométrica (*gauge pressure*) | Pa |
| \(R\) | raio da bola | m |
| \(D_W\) | espessura da parede | m |
| \(G\) | módulo de cisalhamento efetivo da parede | Pa |
| \(x\) | compressão/indentação da bola | m |
| \(F_P\) | força restauradora associada à pressão interna | N |
| \(F_W\) | força restauradora associada à deformação da parede | N |
| \(F_R\) | força restauradora total | N |
| \(F_D\) | força dissipativa média | N |
| \(k\) | rigidez efetiva linear do modelo | N/m |
| \(K_i\) | energia cinética imediatamente antes do impacto | J |
| \(K_f\) | energia cinética depois do impacto | J |
| \(m\) | massa da bola | kg |
| \(g\) | aceleração gravitacional | m/s² |
| \(H\) | altura inicial de queda | m |
| \(t_f\) | tempo de voo entre o primeiro e o segundo impacto | s |
| \(A\) | coeficiente de ajuste da Eq. (6) | Pa⁻¹ |
| \(B\) | intercepto da Eq. (6) | adimensional |

Há uma pequena armadilha de notação: anteriormente no artigo \(A(x)\) significa **área de contato**, enquanto o \(A\) da Eq. (6) é um **parâmetro de ajuste**. O contexto é que distingue os dois. A geometria da compressão e as definições de \(R,D_W,P_i,x,A(x)\) aparecem no início da seção teórica. :chatgpt-content-reference{index="9"}

---

# 4. Bolas usadas para validar o modelo

A validação não foi feita com bolas genéricas: os autores identificam os modelos comerciais na **Tabela 1**.

| Bola | Fabricante/modelo | Massa | Raio | Parede |
|---|---|---:|---:|---:|
| Basquete | **Wilson WTB0935** | 0,5929 kg | 0,1175 m | \(3,10\pm0,09\) mm |
| Futebol | **Nike SC2400-471** | 0,4222 kg | 0,1080 m | \(4,51\pm0,08\) mm |
| Vôlei | **Wilson WTH3501** | 0,2712 kg | 0,1035 m | \(5,07\pm0,28\) mm |

Massa e raio foram reportados na condição \(P_G=0\). :chatgpt-content-reference{index="10"}

---

# 5. Ensaio de validação

As três bolas foram soltas sobre um **piso rígido**, em duas alturas:

\[
H=0{,}75\ {\rm m}
\]

e

\[
H=1{,}50\ {\rm m}.
\]

A pressão manométrica foi variada de aproximadamente

\[
0\leq P_G\leq100\ {\rm kPa}.
\]

O COR foi determinado pelo tempo de voo entre o primeiro e o segundo impacto usando um microfone. Basquete e vôlei tiveram **cinco repetições por condição**; para a bola de futebol foram feitas **nove repetições nos quatro menores níveis de pressão**, porque ela ficava perceptivelmente poliédrica quando pouco inflada. A pressão era medida antes e depois dos ensaios. [ResearchGate](https://www.researchgate.net/publication/281791329_The_coefficient_of_restitution_of_pressurized_balls_a_mechanistic_model)

Os pontos em

\[
P_G=0
\]

**não foram usados no ajuste da Eq. (6)**. [ResearchGate](https://www.researchgate.net/publication/281791329_The_coefficient_of_restitution_of_pressurized_balls_a_mechanistic_model)

---

# 6. Parâmetros ajustados

A Tabela 2 traz os parâmetros resultantes. O \(A\) está expresso em \(10^{-4}\ {\rm Pa^{-1}}\), \(B\) é adimensional, \(G\) em \(10^5\ {\rm Pa}\) e \(F_D\) em newtons.

| Bola | \(H\) m | \(A\) \(10^{-4}\) Pa⁻¹ | \(B\) | \(G\) \(10^5\) Pa | \(F_D\) N |
|---|---:|---:|---:|---:|---:|
| Basquete | 0,75 | 2,576 ± 0,052 | 1,35 ± 0,28 | 1,01 ± 0,27 | 55,92 ± 0,93 |
| Basquete | 1,50 | 1,916 ± 0,036 | 1,29 ± 0,20 | 1,29 ± 0,27 | 91,70 ± 1,50 |
| Futebol | 0,75 | 2,760 ± 0,110 | 6,60 ± 0,65 | 2,90 ± 0,49 | 43,80 ± 1,20 |
| Futebol | 1,50 | 2,277 ± 0,088 | 4,74 ± 0,50 | 2,52 ± 0,44 | 68,10 ± 1,80 |
| Vôlei | 0,75 | 3,140 ± 0,140 | 3,50 ± 0,80 | 1,18 ± 0,39 | 32,16 ± 0,93 |
| Vôlei | 1,50 | 2,091 ± 0,074 | 3,24 ± 0,46 | 1,62 ± 0,39 | 55,70 ± 1,40 | :chatgpt-content-reference{index="13"}


O fato de as duas alturas produzirem valores relativamente próximos de \(G\) para a mesma bola é uma das verificações de consistência física apontadas pelos autores. [ResearchGate](https://www.researchgate.net/publication/281791329_The_coefficient_of_restitution_of_pressurized_balls_a_mechanistic_model)

---

# 7. Qual foi a qualidade da validação?

Esse é um dos resultados mais úteis para o seu modelo de física.

Para

\[
\boxed{P_G>25\ {\rm kPa}}
\]

o artigo informa que a dispersão entre \(e\) observado e previsto fica **abaixo de 2,5%**, e nenhum ponto individual fica mais de **1,5%** distante da previsão do modelo. [ResearchGate](https://www.researchgate.net/publication/281791329_The_coefficient_of_restitution_of_pressurized_balls_a_mechanistic_model)

Abaixo de aproximadamente 25 kPa o ajuste piora. Os próprios autores explicam o motivo: a hipótese fundamental

\[
x\ll R
\]

começa a falhar. Eles observaram deformações da ordem de

\[
x\approx2\ {\rm cm},
\qquad
\frac{x}{R}\approx0{,}2,
\]

em baixas pressões, tornando os termos de ordem superior que foram descartados na derivação relevantes. [ResearchGate](https://www.researchgate.net/publication/281791329_The_coefficient_of_restitution_of_pressurized_balls_a_mechanistic_model)

Isso é importante: **25 kPa não é uma “pressão mínima física da bola”**. É aproximadamente a região acima da qual a versão simplificada/linearizada da equação demonstrou ótima concordância nesses ensaios.

---

## Conclusão para o seu levantamento

A fonte que eu usaria como **referência-mestre** é:

**Georgallas, A.; Landry, G. (2016). *The coefficient of restitution of pressurized balls: a mechanistic model*. Canadian Journal of Physics, 94(1), 42–46. DOI 10.1139/cjp-2015-0378.**

A equação que deve entrar no seu material é a **Eq. (6) da p. 44 da versão corrigida**, com o denominador **\((1-e^2)^2\)** e com \(A\) e \(B\) definidos exatamente pelas expressões acima. A Eq. (7), particularmente o fator

\[
\boxed{\frac{B}{A}=\frac{2GD_W}{R}},
\]

também merece ser preservada porque é ela que liga o ajuste empírico à propriedade mecânica da parede. [ResearchGate](https://www.researchgate.net/publication/281791329_The_coefficient_of_restitution_of_pressurized_balls_a_mechanistic_model)

**Minha dica:** para o seu jogo, esse artigo é ótimo para justificar uma função `COR(pressure)`, mas eu não extrapolaria a Eq. (6) para \(P_G\to0\) ou para impactos com deformações enormes. O próprio experimento mostra exatamente onde a simplificação começa a quebrar.