
> [!NOTE]
> Encontre o artigo original de Vella e colaboradores sobre indentação pontual de cascas elásticas pressurizadas. Procure texto integral, equações de força e rigidez, parâmetros e limites de validade; identifique a geometria do indentador.
> 

Encontrei o artigo original e, melhor ainda, há **texto integral disponível legalmente** em mais de uma fonte. O trabalho que você está procurando é:

**Dominic Vella, Amin Ajdari, Ashkan Vaziri & Arezki Boudaoud, “The indentation of pressurized elastic shells: from polymeric capsules to yeast cells”, Journal of the Royal Society Interface, 9, 448–455. DOI 10.1098/rsif.2011.0352.** Foi recebido em 4 de junho de 2011, aceito em 19 de julho e publicado online em 10 de agosto de 2011; a edição impressa é de 2012. [PubMed Central (PMC)](https://pmc.ncbi.nlm.nih.gov/articles/PMC3262421/?utm_source=chatgpt.com)

Texto integral: [PDF integral hospedado no iMechanica](https://imechanica.org/sites/default/files/Vella%20et%20al%202011-RSIF.pdf?utm_source=chatgpt.com) e [registro no Oxford University Research Archive, com PDF dos autores](https://ora.ox.ac.uk/objects/uuid%3A92dfe63b-53e8-44f3-a9c5-54b7ee0b4fa8?utm_source=chatgpt.com). O artigo também está no PubMed Central. [Oxford Research Archive](https://ora.ox.ac.uk/objects/uuid%3A92dfe63b-53e8-44f3-a9c5-54b7ee0b4fa8?utm_source=chatgpt.com)

A coisa mais importante para o seu projeto é esta: **a teoria de Vella et al. é explicitamente uma teoria de força pontual aplicada no polo de uma casca esférica fina pressurizada.** O experimento real não usa uma ponta matematicamente infinitesimal, mas um **indentador em forma de calota hemisférica**, com raio de curvatura de aproximadamente **3 mm**. Os autores justificam a aproximação pontual porque esse raio é muito menor que a escala horizontal de deformação da casca, cerca de **3 cm**. [iMechanica](https://imechanica.org/sites/default/files/Vella%20et%20al%202011-RSIF.pdf)

## 1. Geometria exata do problema

O modelo é uma casca esférica de:

\[ R = \text{raio natural da esfera}, \]\[ h = \text{espessura da parede}, \]\[ E = \text{módulo de Young}, \]\[ \nu = \text{coeficiente de Poisson}, \]

submetida a uma diferença de pressão interna

\[ p \]

e indentada no polo por uma força concentrada

\[ F. \]

A deformação vertical axisimétrica é \(w(r)\), sendo \(r\) a distância radial medida no plano tangente ao polo. O artigo representa a carga por uma **delta de Dirac na origem**, ou seja, matematicamente trata o indentador como pontual. [iMechanica](https://imechanica.org/sites/default/files/Vella%20et%20al%202011-RSIF.pdf) [iMechanica](https://imechanica.org/sites/default/files/Vella%20et%20al%202011-RSIF.pdf)

No experimento macroscópico eles usam uma **Pezzi ball**, aproximadamente esférica, com:

\[ R=18.5\ {\rm cm}, \qquad h=1\ {\rm mm}, \]\[ E=2.3\ {\rm MPa}, \qquad \nu\simeq0.5. \]

A bola é apoiada de forma a manter o polo alinhado com o indentador hemisférico, e a força é medida continuamente durante a indentação. [iMechanica](https://imechanica.org/sites/default/files/Vella%20et%20al%202011-RSIF.pdf)

Portanto, se alguém disser que Vella et al. usaram experimentalmente uma **ponta cônica, agulha ou indentador plano**, isso está errado. É:

**teoria:** carga pontual;

**experimento:** **calota hemisférica de raio \(\sim3\) mm**, considerada pequena o suficiente para aproximar uma carga pontual. [iMechanica](https://imechanica.org/sites/default/files/Vella%20et%20al%202011-RSIF.pdf)

---

# 2. Rigidez à pequena indentação

Essa é provavelmente a parte mais útil do artigo para o seu caso.

Os autores consideram inicialmente:

\[ w_0\ll h. \]

Ou seja, a profundidade de indentação deve ser **muito menor que a espessura da casca**.

A casca pressurizada, antes da indentação, possui tensão de membrana isotrópica:

\[ \sigma_{rr}=\sigma_{\theta\theta}=\sigma_\infty = \frac{pR}{2}. \]

Isso aparece na eq. (3.1). [iMechanica](https://imechanica.org/sites/default/files/Vella%20et%20al%202011-RSIF.pdf)

Linearizando as equações em torno desse estado pré-tensionado, Vella et al. chegam à eq. (3.2):

\[ B\nabla^4w -\sigma_\infty\nabla^2w +\frac{Eh}{R^2}w = -\frac{F}{2\pi}\frac{\delta(r)}{r}. \] :chatgpt-content-reference{index="10"} Aqui \(B\) é a rigidez à flexão clássica da casca: \[ \boxed{ B=\frac{Eh^3}{12(1-\nu^2)} } \]

e aparecem três mecanismos resistindo à indentação:

\[ \underbrace{B\nabla^4w}_{\text{flexão}} \quad -\quad \underbrace{\sigma_\infty\nabla^2w}_{\text{pré-tensão pela pressão}} \quad +\quad \underbrace{\frac{Eh}{R^2}w}_{\text{curvatura + alongamento}}. \]

Isso é importante conceitualmente: **a rigidez medida não é simplesmente proporcional ao módulo \(E\)**. Ela depende simultaneamente de flexão, pressão, espessura e curvatura.

---

# 3. Comprimento característico de flexão

O artigo define:

\[ \boxed{ \ell_b= \left( \frac{BR^2}{Eh} \right)^{1/4} } \tag{3.3} \]

e observa que, em ordem de grandeza,

\[ \ell_b\sim\sqrt{hR}. \] :chatgpt-content-reference{index="11"} Esse é o tamanho lateral típico da região perturbada quando a flexão é importante. É justamente esse tipo de comparação que justifica tratar um indentador físico pequeno como uma força pontual: deseja-se aproximadamente \[ a_{\rm tip}\ll \ell_{\rm deformação}. \]

No experimento:

\[ a_{\rm tip}\approx3\ {\rm mm} \]

contra escala de deformação

\[ \sim30\ {\rm mm}. \]

---

# 4. O parâmetro adimensional de pressão \(\tau\)

Vella et al. introduzem:

\[ \boxed{ \tau = \frac14 \frac{pR^2}{\sqrt{EhB}} } \tag{3.5} \] :chatgpt-content-reference{index="12"} Substituindo \[ B=\frac{Eh^3}{12(1-\nu^2)}, \]

podemos reescrever:

\[ \sqrt{EhB} = \frac{Eh^2}{\sqrt{12(1-\nu^2)}}. \]

Portanto:

\[ \boxed{ \tau= \frac{\sqrt{3(1-\nu^2)}}{2} \frac{pR^2}{Eh^2} } \]

Esse número diz, essencialmente, quão importante é a **pressurização** em comparação com a resistência elástica da casca.

Assim:

\[ \tau\ll1 \]

significa pressão fraca / comportamento próximo ao de uma casca não pressurizada;

enquanto

\[ \tau\gg1 \]

significa uma casca **fortemente pressurizada**.

---

# 5. A equação exata da rigidez \(k_1\)

No regime linear eles obtêm

\[ \boxed{F=k_1w_0} \]

e, na eq. (3.6),

\[ \boxed{ k_1 = \frac{4\pi B}{\ell_b^2} \, \frac{\sqrt{\tau^2-1}} { \operatorname{arctanh} \sqrt{1-\tau^{-2}} } } \tag{3.6} \] :chatgpt-content-reference{index="13"} Essa é a expressão central para **pequenas indentações**. Há um detalhe matemático: a forma acima é escrita de maneira mais natural para \(\tau>1\); para \(\tau<1\), usa-se a continuação equivalente real da expressão. O artigo enfatiza os dois limites assintóticos, que são fisicamente mais transparentes. --- # 6. Limite de pressão pequena Quando \[ \tau\ll1, \]

o resultado tende ao clássico resultado de Reissner para uma casca não pressurizada:

\[ \boxed{ k_1\simeq \frac{8B}{\ell_b^2} } \] :chatgpt-content-reference{index="14"} Como \[ \ell_b^2 = \left(\frac{BR^2}{Eh}\right)^{1/2}, \]

podemos escrever:

\[ k_1 = \frac{8\sqrt{BEh}}{R}. \]

Substituindo \(B\):

\[ \boxed{ k_1 \simeq \frac{8Eh^2} {R\sqrt{12(1-\nu^2)}}. } \]

Aqui, portanto, a resistência vem predominantemente da **elasticidade da própria casca**.

---

# 7. Limite fortemente pressurizado

Quando

\[ \tau\gg1, \]

a eq. (3.6) reduz-se à eq. (3.7):

\[ \boxed{ k_1 \simeq \frac{\pi pR} {\ln(2\tau)} } \tag{3.7} \]

e consequentemente

\[ \boxed{ F\simeq \frac{\pi pR} {\ln(2\tau)}w_0. } \] :chatgpt-content-reference{index="15"} Note algo interessante: \[ k_1\sim pR, \]

mas com uma dependência logarítmica da elasticidade e da espessura escondida em \(\tau\).

Isso significa que, em uma casca altamente pressurizada, aumentar \(E\) ou \(h\) não aumenta a rigidez aparente de indentação tão diretamente quanto alguém poderia imaginar. A **pré-tensão induzida pela pressão domina**.

---

# 8. Limite de validade da equação (3.6)

Este ponto precisa ser tratado com bastante cuidado.

Os próprios autores dizem explicitamente:

\[ \boxed{w_0\ll h.} \]

A condição aparece logo após a discussão da eq. (3.7): a linearização só é consistente enquanto as não linearidades geométricas são pequenas. [iMechanica](https://imechanica.org/sites/default/files/Vella%20et%20al%202011-RSIF.pdf)

Nos experimentos, eles ajustaram \(k_1\) usando dados com aproximadamente

\[ w_0<h/2, \]

justamente para permanecer nesse regime. [ResearchGate](https://www.researchgate.net/publication/51562107_The_indentation_of_pressurized_elastic_shells_From_polymeric_capsules_to_yeast_cells?utm_source=chatgpt.com)

Então **não é correto pegar a eq. (3.6) e usá-la arbitrariamente para uma indentação profunda**.

---

# 9. Grande indentação

Vella et al. mudam então de regime:

\[ w_0\gg h. \]

Agora as não linearidades geométricas não podem mais ser ignoradas. [iMechanica](https://imechanica.org/sites/default/files/Vella%20et%20al%202011-RSIF.pdf)

Para uma casca fortemente pressurizada, os autores desprezam a rigidez à flexão e usam uma teoria de membrana.

A condição essencial para isso é:

\[ \boxed{\tau\gg1}. \]

O artigo observa que o termo de flexão é menor que os demais por uma fração da ordem de

\[ \tau^{-2}. \] :chatgpt-content-reference{index="19"} As equações reduzidas são: \[ \boxed{ \frac{F}{2\pi} = \frac{pr^2}{2} + \psi \left( \frac{dw}{dr}-\frac{r}{R} \right) } \tag{4.1} \]

e

\[ \boxed{ r\frac{d}{dr} \left[ \frac1r\frac{d}{dr}(r\psi) \right] = Eh \left[ \frac rR\frac{dw}{dr} -\frac12 \left(\frac{dw}{dr}\right)^2 \right]. } \tag{4.2} \] :chatgpt-content-reference{index="20"} Agora aparece outro comprimento característico: \[ \boxed{ \ell_p = R \left( \frac{pR}{Eh} \right)^{1/2}. } \tag{4.3} \] :chatgpt-content-reference{index="21"} --- # 10. Regime de indentação muito grande Há ainda um limite mais extremo: \[ \boxed{ \frac{w_0R}{\ell_p^2}\gg1. } \]

Nesse limite a forma deformada tende ao chamado **mirror buckling**, uma calota esférica aproximadamente invertida:

\[ w(r)\simeq \begin{cases} -w_0+\dfrac{r^2}{R}, & r\lesssim \sqrt{w_0R},\\[6pt] 0, & r>\sqrt{w_0R}. \end{cases} \tag{4.7} \] :chatgpt-content-reference{index="22"} Isso é bem diferente de uma pequena deformação Hertziana localizada na ponta: aqui uma área macroscópica da casca está sendo invertida. --- # 11. A segunda lei linear força–deslocamento Surpreendentemente, depois do regime intermediário não linear, o sistema volta a ter uma relação aproximadamente linear. Vella et al. obtêm: \[ \boxed{ F\simeq\pi pRw_0. } \tag{4.8} \] :chatgpt-content-reference{index="23"} Ou seja: \[ F=k_2w_0 \]

com

\[ \boxed{ k_2\simeq\pi pR. } \]

Essa é uma das conclusões mais interessantes do artigo.

Compare:

### Pequena indentação, pressão alta

\[ k_1\simeq \frac{\pi pR}{\ln(2\tau)}. \]

### Grande indentação, pressão alta

\[ \boxed{k_2\simeq\pi pR.} \]

Portanto:

\[ \boxed{ \frac{k_2}{k_1}\simeq\ln(2\tau). } \]

O artigo resume exatamente esses dois regimes na eq. (5.1). [iMechanica](https://imechanica.org/sites/default/files/Vella%20et%20al%202011-RSIF.pdf)

---

# 12. Por que \(F=\pi pRw_0\)?

Há uma interpretação física muito bonita no artigo.

A calota invertida causa uma redução aproximadamente igual a

\[ \Delta V\simeq \frac{\pi Rw_0^2}{2}. \]

O trabalho contra a pressão é então

\[ U_p=p\Delta V \simeq \frac{\pi pRw_0^2}{2}. \]

Logo:

\[ F= \frac{dU_p}{dw_0} \]

dá

\[ \boxed{ F\simeq \pi pRw_0. } \]

Esse argumento energético aparece explicitamente imediatamente antes da eq. (4.8). [iMechanica](https://imechanica.org/sites/default/files/Vella%20et%20al%202011-RSIF.pdf)

Isso também explica por que, nesse limite:

\[ E \]

e

\[ h \]

desaparecem da rigidez principal.

A força necessária é dominada pelo **trabalho contra a pressão interna**, não pela flexão local da parede.

---

# 13. Quadro de validade

Dá para organizar o artigo assim:

|Regime|Condições principais|Lei|
|---|---|---|
|Casca não/quase não pressurizada|\(\tau\ll1,\ w_0\ll h\)|\(F\simeq(8B/\ell_b^2)w_0\)|
|Pequena indentação pressurizada|\(w_0\ll h\)|\(F=k_1w_0\), eq. (3.6)|
|Pequena indentação, pressão alta|\(w_0\ll h,\ \tau\gg1\)|\(F\simeq\dfrac{\pi pR}{\ln(2\tau)}w_0\)|
|Regime intermediário|\(w_0\sim h\) em diante|geralmente não linear|
|Grande indentação, membrana|\(w_0\gg h,\ \tau\gg1\)|resolver eqs. (4.1–4.2)|
|Grande indentação assintótica|\(\tau\gg1,\ w_0R/\ell_p^2\gg1\)|\(F\simeq\pi pRw_0\)|

---

# 14. Há outra limitação importante: instabilidade

O artigo de 2011/2012 trabalha principalmente com a solução **axisimétrica**. Porém, uma casca pressurizada suficientemente indentada pode perder a axisimetria e desenvolver **rugosidades/wrinkles azimutais**.

Os próprios autores avisam no final que grandes deformações podem sofrer uma instabilidade azimutal. [iMechanica](https://imechanica.org/sites/default/files/Vella%20et%20al%202011-RSIF.pdf)

Isso levou ao artigo imediatamente relacionado:

**Vella, Ajdari, Vaziri & Boudaoud, “Wrinkling of Pressurized Elastic Shells”, Physical Review Letters 107, 174301 (2011).** [APS Journals](https://journals.aps.org/prl/abstract/10.1103/PhysRevLett.107.174301?utm_source=chatgpt.com)

Portanto a expressão

\[ F\simeq\pi pRw_0 \]

não deve ser entendida como uma lei universal para qualquer indentação arbitrariamente profunda. Ela é um **resultado assintótico da teoria de membrana/estado aproximadamente axisimétrico**; instabilidades não axisimétricas podem intervir.

---

# 15. O que foi realmente validado experimentalmente

Isso também é importante para não exagerar a evidência.

O artigo não é exclusivamente teórico. Ele combina:

- análise analítica;
- simulações por elementos finitos no **ABAQUS**;
- experimentos macroscópicos com uma esfera de borracha pressurizada.

Nos FE eles usam, entre outros casos:

\[ R=1\ {\rm m},\qquad E=70\ {\rm GPa},\qquad \nu=0.3, \]

e espessuras como

\[ h=2\ {\rm mm} \quad\text{e}\quad 5\ {\rm mm}. \]

O carregamento é explicitamente implementado como **point load** após aplicar pressão interna uniforme e constante. [PubMed Central (PMC)](https://pmc.ncbi.nlm.nih.gov/articles/PMC3262421/?utm_source=chatgpt.com)

Nos experimentos reais, por outro lado, o indentador é hemisférico de 3 mm. Os autores encontraram boa concordância entre teoria, FE e experimento, inclusive no comportamento dos dois regimes lineares. [iMechanica](https://imechanica.org/sites/default/files/Vella%20et%20al%202011-RSIF.pdf)

Mas deve-se manter a distinção:

\[ \boxed{ \text{modelo matemático = força pontual} } \]

enquanto

\[ \boxed{ \text{experimento = ponta hemisférica finita de }R_i\approx3\text{ mm}. } \]

---

# Conclusão para uso em um modelo físico

Se o objetivo é usar Vella et al. como referência para uma **bola/casca esférica pressurizada atingida ou comprimida localmente**, eu trataria as fórmulas nesta hierarquia:

\[ \boxed{ F=k_1\delta } \]

para

\[ \delta\ll h, \]

com

\[ k_1= \frac{4\pi B}{\ell_b^2} \frac{\sqrt{\tau^2-1}} {\operatorname{arctanh}\sqrt{1-\tau^{-2}}}, \]

e apenas no limite

\[ \tau\gg1 \]

simplificaria para

\[ \boxed{ F\simeq \frac{\pi pR}{\ln(2\tau)}\,\delta. } \]

Já para indentação profunda e uma casca fortemente pressurizada:

\[ \delta\gg h, \qquad \tau\gg1, \]

e ainda mais especificamente

\[ \frac{\delta R}{\ell_p^2}\gg1, \]

surge

\[ \boxed{ F\simeq\pi pR\,\delta. } \]

**Minha dica:** não use \(F=\pi pR\delta\) como “a fórmula de Vella para indentação” sem qualificação. Ela é **a lei assintótica de grande indentação de uma casca fortemente pressurizada**. Para pequenas deformações, a fórmula correta de Vella é a eq. **(3.6)**, que contém \(E,h,\nu,p,R\) através de \(B,\ell_b,\tau\). Essa distinção pode mudar bastante um modelo quantitativo.

Se quiser, no próximo passo eu posso pegar **as equações de Vella e derivá-las do zero**, linha por linha, incluindo de onde surgem \(B\), \(\ell_b\), \(\tau\), \(k_1\) e \(k_2\), e depois avaliar **se essas fórmulas são fisicamente aplicáveis a uma bola real em colisão**, em vez de indentação quase-estática.

> [!NOTE]
> No artigo de Vella et al., transcreva a lei força–indentação e a expressão de rigidez tangente para indentação pontual de casca pressurizada. Defina os parâmetros adimensionais, condições de contorno, geometria, pressão e regime de validade indicados. Cite equações e figuras. Diga quais expressões são aproximações/ajustes e confirme que a configuração é de ponta/indentador, não de duas placas paralelas.

Sim. Conferindo o artigo original de **Vella, Ajdari, Vaziri & Boudaoud**, a configuração é inequívoca: trata-se de **indentação localizada no polo de uma casca esférica pressurizada por uma força pontual**, não de compressão da esfera entre duas placas paralelas. A Fig. 1(a) mostra exatamente essa geometria; nos experimentos, a força pontual é aproximada por um **indentador de calota hemisférica**. [iMechanica](https://imechanica.org/sites/default/files/Vella%20et%20al%202011-RSIF.pdf)

O artigo é: _The indentation of pressurized elastic shells: from polymeric capsules to yeast cells_, J. R. Soc. Interface 9, 448–455, DOI 10.1098/rsif.2011.0352. [PubMed Central (PMC)](https://pmc.ncbi.nlm.nih.gov/articles/PMC3262421/?utm_source=chatgpt.com)

## Geometria e carregamento

A casca é esférica, fina, inicialmente com raio natural \(R\), espessura \(h\), módulo de Young \(E\) e coeficiente de Poisson \(\nu\). Há uma diferença de pressão constante \(p\) entre o interior e o exterior. Uma força vertical localizada \(F\) é aplicada num dos polos.

A Fig. 1(a) define:

\[ R,\qquad r,\qquad w(r),\qquad p,\qquad F \]

e a indentação máxima é

\[ w(0)=-w_0, \]

segundo a convenção de sinais empregada nas equações: \(F>0\) atua no sentido oposto à pressão e produz deslocamento negativo. O texto explicitamente representa a carga localizada por uma **delta de Dirac na origem**. [iMechanica](https://imechanica.org/sites/default/files/Vella%20et%20al%202011-RSIF.pdf)

A equação de equilíbrio usada como ponto de partida é, na notação do artigo,

\[ B\nabla^4 w + \frac{1}{R} \frac{1}{r}\frac{d}{dr}(r\psi) - \frac{1}{r}\frac{d}{dr} \left( \psi\frac{dw}{dr} \right) = p- \frac{F}{2\pi}\frac{\delta(r)}{r}. \tag{2.1} \]

A compatibilidade geométrica é

\[ \frac{1}{Eh} \frac{1}{r}\frac{d}{dr} \left[ r\frac{d}{dr} \left( \frac{1}{r}\frac{d}{dr}(r\psi) \right) \right] = \frac{1}{R}\nabla^2 w - \frac{1}{2r} \frac{d}{dr} \left(\frac{dw}{dr}\right)^2. \tag{2.2} \]

Aqui \(\psi\) é relacionada à função de Airy, com

\[ \sigma_{\theta\theta}=\psi', \qquad \sigma_{rr}=\frac{\psi}{r}. \]

O artigo declara explicitamente que a delta de Dirac representa a força pontual. [iMechanica](https://imechanica.org/sites/default/files/Vella%20et%20al%202011-RSIF.pdf)

---

## Pressão inicial e pré-tensão

Sem a força de indentação,

\[ F=0, \]

a solução uniforme fornece

\[ \psi=\frac{pRr}{2}. \tag{3.1} \]

Logo,

\[ \boxed{ \sigma_{rr}=\sigma_{\theta\theta} = \sigma_\infty = \frac{pR}{2} } \]

é a pré-tensão isotrópica causada pela pressão. [iMechanica](https://imechanica.org/sites/default/files/Vella%20et%20al%202011-RSIF.pdf)

A pressão \(p\) é mantida **constante durante a indentação**, tanto no modelo numérico quanto na formulação teórica. Nos FE, primeiro é aplicada pressão uniforme e depois a carga pontual. [iMechanica](https://imechanica.org/sites/default/files/Vella%20et%20al%202011-RSIF.pdf)

---

# Lei força–indentação para pequena indentação

Linearizando em torno do estado pressurizado, Vella et al. obtêm

\[ \boxed{ B\nabla^4w - \sigma_\infty\nabla^2w + \frac{Eh}{R^2}w = -\frac{F}{2\pi}\frac{\delta(r)}{r} } \tag{3.2} \]

com

\[ \sigma_\infty=\frac{pR}{2}. \] :chatgpt-content-reference{index="6"} A escala de comprimento de flexão é definida na eq. (3.3): \[ \boxed{ \ell_b = \left( \frac{BR^2}{Eh} \right)^{1/4} \sim (hR)^{1/2}. } \tag{3.3} \] :chatgpt-content-reference{index="7"} O parâmetro adimensional central é a **pressão adimensional** \[ \boxed{ \tau = \frac12 \sigma_\infty \left( \frac{R^2}{EhB} \right)^{1/2} = \frac14 pR^2(EhB)^{-1/2}. } \tag{3.5} \] :chatgpt-content-reference{index="8"} Usando a rigidez flexional clássica \[ B=\frac{Eh^3}{12(1-\nu^2)}, \]

isso pode ser reescrito como

\[ \boxed{ \tau= \frac12\sqrt{3(1-\nu^2)} \frac{pR^2}{Eh^2}. } \]

Esta última forma também aparece resumida na eq. (5.1) do artigo. [iMechanica](https://imechanica.org/sites/default/files/Vella%20et%20al%202011-RSIF.pdf?utm_source=chatgpt.com)

---

# Expressão exata da rigidez inicial \(k_1\)

Integrando a eq. (3.2), o artigo encontra diretamente

\[ \boxed{ F=k_1w_0 } \]

com

\[ \boxed{ k_1= \frac{4\pi B}{\ell_b^2} \frac{\sqrt{\tau^2-1}} { \operatorname{arctanh} \sqrt{1-\tau^{-2}} }. } \tag{3.6} \]

Esta é a expressão analítica central da seção de **small indentation**. [iMechanica](https://imechanica.org/sites/default/files/Vella%20et%20al%202011-RSIF.pdf)

Como nesse regime \(F\) é linear em \(w_0\),

\[ \boxed{ \frac{dF}{dw_0}=k_1. } \]

Portanto, se por **rigidez tangente** você quer dizer

\[ K_t=\frac{dF}{dw_0}, \]

então no regime linear inicial:

\[ \boxed{ K_t=k_1 } \]

e \(k_1\) é dado pela eq. (3.6).

Há uma precisão terminológica importante: **o artigo não introduz uma nova fórmula chamada explicitamente “tangent stiffness”**. Ele fala em _effective stiffness_ \(k_1\) e \(k_2\). A identificação

\[ K_t=dF/dw_0=k_1 \]

decorre imediatamente da lei linear.

---

## Limite fortemente pressurizado

Quando

\[ \tau\gg1, \]

a eq. (3.6) é aproximada por

\[ \boxed{ k_1 \sim \frac{4\pi B}{\ell_b^2} \frac{\tau}{\ln(2\tau)} = \frac{\pi pR}{\ln(2\tau)}. } \tag{3.7} \]

Assim,

\[ \boxed{ F \sim \frac{\pi pR}{\ln(2\tau)} w_0. } \] :chatgpt-content-reference{index="11"} Essa expressão **não é um ajuste empírico**. É uma **aproximação assintótica analítica** da eq. (3.6), válida para \[ \tau\gg1. \]

A Fig. 3 deixa isso bem claro:

- curva contínua: teoria completa, eq. (3.6);
- linha tracejada: limite de baixa pressão de Reissner;
- curva pontilhada: aproximação de alta pressão, eq. (3.7);
- símbolos: FE e experimento. [iMechanica](https://imechanica.org/sites/default/files/Vella%20et%20al%202011-RSIF.pdf)

---

## Limite sem pressão

Para

\[ \tau\ll1, \]

recupera-se o resultado clássico de Reissner:

\[ \boxed{ k_1= \frac{8B}{\ell_b^2}. } \]

Também aqui não é um ajuste: é o limite assintótico da solução. [iMechanica](https://imechanica.org/sites/default/files/Vella%20et%20al%202011-RSIF.pdf)

---

# Validade da lei linear inicial

Vella et al. deixam a condição explícita:

\[ \boxed{ w_0\ll h. } \]

O motivo é que a eq. (3.2) resulta da linearização das não linearidades geométricas da eq. (2.2). O artigo diz que a lei

\[ F=k_1w_0 \]

é esperada enquanto os termos geométricos não lineares forem pequenos, o que quantitativamente exige \(w_0\ll h\). [iMechanica](https://imechanica.org/sites/default/files/Vella%20et%20al%202011-RSIF.pdf)

Nos experimentos, eles determinaram \(k_1\) por ajuste linear somente aos pontos com aproximadamente

\[ w_0<h/2. \]

Ou seja, esse **ajuste linear aos dados** é experimental; a fórmula de \(k_1\), por outro lado, vem da teoria. [PubMed Central (PMC)](https://pmc.ncbi.nlm.nih.gov/articles/PMC3262421/?utm_source=chatgpt.com)

Essa distinção é importante:

\[ \text{eq. (3.6): teoria analítica;} \]\[ \text{ajuste dos dados para extrair }k_1: \text{ regressão linear experimental.} \]

---

# Grande indentação

Para

\[ w_0\gg h, \]

Vella et al. passam a uma teoria não linear de membrana.

Eles desprezam o termo de flexão. A justificativa é que sua contribuição relativa é da ordem

\[ \tau^{-2}, \]

portanto a aproximação requer

\[ \boxed{\tau\gg1.} \] :chatgpt-content-reference{index="16"} As equações resultantes são \[ \boxed{ \frac{F}{2\pi} = \frac{pr^2}{2} + \psi \left( \frac{dw}{dr}-\frac{r}{R} \right) } \tag{4.1} \]

e

\[ \boxed{ r\frac{d}{dr} \left[ \frac1r \frac{d}{dr}(r\psi) \right] = Eh \left[ \frac rR\frac{dw}{dr} - \frac12 \left(\frac{dw}{dr}\right)^2 \right]. } \tag{4.2} \] :chatgpt-content-reference{index="17"} Surge a escala \[ \boxed{ \ell_p = R \left( \frac{pR}{Eh} \right)^{1/2}. } \tag{4.3} \] :chatgpt-content-reference{index="18"} --- # Condições de contorno Para a solução não linear de membrana, o artigo impõe, eq. (4.4), \[ \boxed{ w(0)=-w_0, } \]\[ \boxed{ \lim_{r\rightarrow0} (r\psi'-\nu\psi)=0, } \]

e, longe da indentação,

\[ \boxed{ w(\infty)=0, } \]\[ \boxed{ \psi'(\infty)=\frac{pR}{2}. } \tag{4.4} \] :chatgpt-content-reference{index="19"} A segunda condição na origem corresponde, segundo os autores, a **deslocamento horizontal nulo no centro**. As duas condições no infinito significam: 1. a casca volta à forma não perturbada; 2. a tensão retorna ao estado pressurizado uniforme, \[ \sigma_{\theta\theta}\rightarrow\frac{pR}{2}. \]

---

# Região intermediária: não existe uma fórmula algébrica simples \(F(w_0)\)

Esse é um ponto que costuma ser perdido.

Entre os dois regimes lineares, a força não é simplesmente

\[ F=k\,w_0. \]

Para grande deformação porém antes do limite assintótico extremo, os autores resolvem numericamente as eqs. (4.1)–(4.2), com as condições (4.4), usando `bvp4c`. O resultado é a **curva preta contínua da Fig. 4(a)**. [iMechanica](https://imechanica.org/sites/default/files/Vella%20et%20al%202011-RSIF.pdf)

Portanto, neste regime:

\[ F=F(w_0) \]

vem da solução numérica do problema de contorno.

Se quisermos definir uma rigidez tangente geral,

\[ \boxed{ K_t(w_0)=\frac{dF}{dw_0}, } \]

ela teria de ser obtida da curva numérica.

**Vella et al. não apresentam uma expressão fechada geral para \(K_t(w_0)\) no regime intermediário.**

---

# Segundo regime linear: indentação muito grande

Quando

\[ \boxed{ \frac{w_0R}{\ell_p^2}\gg1, } \]

a casca aproxima-se de uma calota esférica invertida, o chamado _mirror buckling_. A eq. (4.7) fornece aproximadamente

\[ w(r)= \begin{cases} -w_0+\dfrac{r^2}{R}, & r\le\sqrt{w_0R}, \\[6pt] 0, & r>\sqrt{w_0R}. \end{cases} \tag{4.7} \] :chatgpt-content-reference{index="21"} Daí surge a lei assintótica \[ \boxed{ F\sim \pi pR\,w_0. } \tag{4.8} \] :chatgpt-content-reference{index="22"} Portanto, \[ \boxed{ k_2\sim\pi pR. } \]

E, nesse regime,

\[ \boxed{ K_t=\frac{dF}{dw_0} \sim \pi pR. } \]

A eq. (5.1) resume os dois limites, para uma casca fortemente pressurizada:

\[ \boxed{ k_1\sim \frac{\pi pR}{\ln(2\tau)}, \qquad k_2\sim\pi pR, \qquad \tau\gg1. } \tag{5.1} \] :chatgpt-content-reference{index="23"} Mais uma vez: \(k_2=\pi pR\) é **resultado assintótico**, não ajuste empírico. A Fig. 4(a) compara: - solução numérica do modelo de membrana: curva preta contínua; - FE: curvas coloridas; - experimentos: pontos; - assíntota da eq. (4.8): linha preta pontilhada. :chatgpt-content-reference{index="24"} --- # De onde vem \(F\simeq\pi pRw_0\)? Os autores também dão uma interpretação energética. A calota invertida reduz aproximadamente o volume em \[ \Delta V \simeq \frac{\pi Rw_0^2}{2}. \]

O trabalho contra a pressão é

\[ p\Delta V \simeq \frac12\pi pRw_0^2. \]

Então

\[ F\simeq \frac{d(p\Delta V)}{dw_0} = \boxed{\pi pRw_0}. \] :chatgpt-content-reference{index="25"} --- # Figuras relevantes **Fig. 1(a)** é a mais importante para resolver sua dúvida de geometria. Mostra uma esfera pressurizada com **uma força \(F\) aplicada em um único polo**. Não existem duas placas envolvendo a esfera. :chatgpt-content-reference{index="26"} **Fig. 1(c)** mostra o ensaio macroscópico. O indentador experimental é uma: \[ \boxed{\text{calota hemisférica}} \]

com raio de curvatura aproximadamente

\[ \boxed{3\ {\rm mm}}. \]

A escala horizontal da deformação é \(\gtrsim 3\) cm, por isso os autores dizem que isso constitui uma aproximação satisfatória da força pontual teórica. [iMechanica](https://imechanica.org/sites/default/files/Vella%20et%20al%202011-RSIF.pdf)

**Fig. 2(a)** mostra as curvas \(F-w_0\) dos FE e evidencia os dois regimes lineares para uma casca pressurizada. **Fig. 2(b)** mostra os experimentos com a Pezzi ball. [iMechanica](https://imechanica.org/sites/default/files/Vella%20et%20al%202011-RSIF.pdf)

**Fig. 3** mostra

\[ \frac{k_1\ell_b^2}{B} \]

em função de \(\tau\): eq. (3.6) completa, limites assintóticos e dados experimentais/numerários. [iMechanica](https://imechanica.org/sites/default/files/Vella%20et%20al%202011-RSIF.pdf)

**Fig. 4(a)** apresenta toda a curva de grande indentação e a aproximação assintótica (4.8); **Fig. 4(b)** mostra a forma reescalada da calota invertida. [iMechanica](https://imechanica.org/sites/default/files/Vella%20et%20al%202011-RSIF.pdf?utm_source=chatgpt.com)

---

## O que é exato, aproximação ou ajuste

|Expressão|Status no artigo|Condição|
|---|---|---|
|\(F=k_1w_0\), eq. (3.6) para \(k_1\)|solução analítica da teoria linearizada|\(w_0\ll h\)|
|\(k_1\simeq8B/\ell_b^2\)|limite assintótico|\(\tau\ll1\)|
|\(k_1\simeq\pi pR/\ln(2\tau)\), eq. (3.7)|limite assintótico da eq. (3.6)|\(\tau\gg1\)|
|Eqs. (4.1)–(4.2)|modelo de membrana não linear|\(w_0\gg h,\ \tau\gg1\)|
|curva \(F(w_0)\) da Fig. 4(a)|solução numérica do BVP|regime não linear|
|\(F\simeq\pi pRw_0\), eq. (4.8)|limite assintótico|\(w_0R/\ell_p^2\gg1,\ \tau\gg1\)|
|ajuste experimental de \(k_1\)|regressão linear sobre os dados|autores usam \(w_0<h/2\)|

Portanto, não encontrei no artigo uma **lei empírica ajustada do tipo polinômio ou função fenomenológica** para \(F(w_0)\). As principais fórmulas são deduzidas teoricamente; os ajustes lineares são usados para **extrair a rigidez experimental** e comparar com a teoria.

### Confirmação final da geometria

Não é

\[ \boxed{\text{placa} \rightarrow \text{esfera} \leftarrow \text{placa}}. \]

É

\[ \boxed{ \text{indentador localizado} \rightarrow \text{polo de uma casca esférica pressurizada}. } \]

Matematicamente:

\[ -\frac{F}{2\pi}\frac{\delta(r)}r, \]

ou seja, **point load**.

Experimentalmente:

\[ \boxed{\text{indentador hemisférico, }R_{\rm tip}\approx3\ {\rm mm}}. \]

Os próprios autores justificam tratá-lo como pontual porque a região deformada tem escala horizontal de pelo menos \(\sim3\) cm. [iMechanica](https://imechanica.org/sites/default/files/Vella%20et%20al%202011-RSIF.pdf)

**Dica:** se você pretende usar Vella em um modelo de colisão entre bolas ou compressão esfera–esfera, eu não transportaria \(k_1\) diretamente como se fosse uma lei de contato universal. Vella resolve **uma casca pressurizada contra um indentador local muito menor que a zona deformada**. Uma segunda esfera de raio comparável muda a geometria de contato e, potencialmente, a distribuição de pressão e a relação \(F(\delta)\).