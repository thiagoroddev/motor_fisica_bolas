Encontrei o núcleo das **publicações originais** dessa família de modelos. E tem uma separação importante: **Hertz é puramente elástico; Hunt–Crossley, Lankarani–Nikravesh, Flores e Kuwabara–Kono introduzem dissipação de maneiras diferentes; Nathan usa uma histerese por dois ramos, não um dashpot Hertziano.**

Também separei o que consegui conferir no texto integral do que ficou apenas localizado bibliograficamente.

|Modelo|Publicação original relevante|Situação do texto|
|---|---|---|
|**Hertz**|H. Hertz, _Ueber die Berührung fester elastischer Körper_, 1882, pp. 156–171|✅ original integral|
|**Hunt–Crossley**|K. H. Hunt & F. R. E. Crossley, _Coefficient of Restitution Interpreted as Damping in Vibroimpact_, 1975, pp. 440–445|⚠️ artigo/DOI confirmado; PDF do editor bloqueado nesta sessão|
|**Lankarani–Nikravesh**|H. M. Lankarani & P. E. Nikravesh, _A Contact Force Model With Hysteresis Damping for Impact Analysis of Multibody Systems_, 1990, pp. 369–376|✅ cópia integral do autor|
|**Flores**|P. Flores et al., _On the continuous contact force models for soft materials in multibody dynamics_, 2011, pp. 357–375|✅ texto integral do autor|
|**Kuwabara–Kono**|G. Kuwabara & K. Kono, _Restitution Coefficient in a Collision between Two Spheres_, 1987, pp. 1230–1233|⚠️ original/DOI confirmado; PDF primário não recuperado|
|**Nathan**|A. M. Nathan, _Dynamics of the Baseball–Bat Collision_, 2000, pp. 979–990|✅ PDF integral hospedado pelo próprio autor/universidade|

## 1. Hertz — 1882

A fonte original é:

**Heinrich Hertz, “Ueber die Berührung fester elastischer Körper”, Journal für die reine und angewandte Mathematik, vol. 92, pp. 156–171, 1882. DOI 10.1515/crll.1882.92.156.** O registro do periódico dá 1882 como ano de publicação; é comum encontrar o arquivo digital chamado `Hertz1881.pdf`, daí a variação “1881/1882” em bibliografias. [De Gruyter Brill](https://www.degruyterbrill.com/document/doi/10.1515/crll.1882.92.156/html?utm_source=chatgpt.com)

[PDF integral digitalizado de Hertz](https://home.uni-leipzig.de/pwm/web/download/Hertz1881.pdf?utm_source=chatgpt.com)

O próprio início do artigo estabelece as hipóteses essenciais: são **dois corpos elásticos isotrópicos**, cujo contato ocupa uma região muito pequena comparada às dimensões globais; as superfícies são consideradas **perfeitamente lisas**, portanto só há pressão normal na região de contato. [Universität Leipzig](https://home.uni-leipzig.de/pwm/web/download/Hertz1881.pdf?utm_source=chatgpt.com)

Para duas esferas, a forma moderna normalizada da solução é

\[ F_H=K\delta^{3/2}, \]

com

\[ K=\frac{4}{3}E^*\sqrt{R^*}. \]

Importante: essa é a **forma moderna condensada da solução de Hertz**, não uma transcrição literal da notação alemã de 1882.

Hertz não introduz coeficiente de restituição, amortecimento, viscosidade ou perda de energia. É uma solução de **contato elástico**. Portanto, usar

\[ F=K\delta^{3/2} \]

para uma bola real com \(e<1\) exige adicionar outro mecanismo dissipativo.

A convenção mais conveniente hoje é \(\delta>0\) para indentação/compressão, mas não se deve fingir que Hertz escreveu a teoria exatamente nessa notação moderna.

---

## 2. Hunt–Crossley — 1975

A publicação original é:

**K. H. Hunt & F. R. E. Crossley, “Coefficient of Restitution Interpreted as Damping in Vibroimpact”, Journal of Applied Mechanics, 42(2), 440–445, junho de 1975. DOI 10.1115/1.3423596.** [CiNii Research](https://cir.nii.ac.jp/crid/1363107371180601344?utm_source=chatgpt.com)

[Registro do artigo original Hunt–Crossley](https://cir.nii.ac.jp/crid/1363107371180601344?utm_source=chatgpt.com)

O resumo original é bastante informativo. Hunt e Crossley atacam diretamente o modelo Kelvin–Voigt porque ele pode prever **força de tração imediatamente antes da separação**, algo incompatível com dois corpos simplesmente em contato. Também argumentam que a perda de energia do Kelvin–Voigt tem dependência inadequada com a velocidade de impacto. [CiNii Research](https://cir.nii.ac.jp/crid/1363107371180601344?utm_source=chatgpt.com)

O ponto central confirmado no original é a introdução explícita do termo dissipativo

\[ \lambda x^n\dot{x}, \]

e o próprio resumo diz que, para **uma esfera impactando uma placa**, a solução de Hertz fornece

\[ n=\frac32. \] :chatgpt-content-reference{index="6"} Isso conduz à família normalmente escrita como \[ F = kx^n+\lambda x^n\dot{x} = x^n(k+\lambda\dot{x}). \]

Mas faço uma distinção importante aqui: o termo \(\lambda x^n\dot x\) está confirmado diretamente no registro do artigo original; **não vou atribuir neste estágio uma fórmula específica \(\lambda(e,v_0)\)** ao Hunt–Crossley de 1975 usando apenas versões reproduzidas por autores posteriores.

Isso é relevante porque fórmulas do tipo

\[ \frac{3(1-e)}{2v_0} \]

aparecem muito em literatura posterior sob o rótulo “Hunt–Crossley”, mas precisamos conferir a página e a notação do artigo de 1975 antes de chamá-las de “equação original de Hunt e Crossley”.

O PDF da ASME está identificado no registro bibliográfico, mas o servidor retornou bloqueio de acesso nesta sessão. [CiNii Research](https://cir.nii.ac.jp/crid/1363107371180601344?utm_source=chatgpt.com)

---

## 3. Lankarani–Nikravesh — 1990

Aqui consegui conferir o texto completo.

A publicação é:

**H. M. Lankarani & P. E. Nikravesh, “A Contact Force Model With Hysteresis Damping for Impact Analysis of Multibody Systems”, Journal of Mechanical Design, 112(3), 369–376, setembro de 1990. DOI 10.1115/1.2912617.** [University of Arizona](https://experts.arizona.edu/en/publications/a-contact-force-model-with-hysteresis-damping-for-impact-analysis/?utm_source=chatgpt.com)

[Texto integral enviado pelo próprio Lankarani](https://www.researchgate.net/publication/230554857_A_Contact_Force_Model_With_Hysteresis_Damping_for_Impact_Analysis_of_Multibody_Systems?utm_source=chatgpt.com)

Eles começam explicitamente com duas esferas em **impacto direto-central**. Na Eq. (1):

\[ f=K\delta^n, \qquad n=\frac32, \]

onde \(\delta\) é definida como a **penetração/indentação relativa local entre as superfícies**. [ResearchGate](https://www.researchgate.net/publication/230554857_A_Contact_Force_Model_With_Hysteresis_Damping_for_Impact_Analysis_of_Multibody_Systems)

Depois acrescentam dissipação:

\[ f=K\delta^n+D\dot{\delta}, \]

Eq. (4), com o coeficiente de amortecimento escrito na Eq. (5) de modo dependente da deformação,

\[ D=\mu\delta^n. \]

Logo,

\[ f = K\delta^n+\mu\delta^n\dot{\delta}. \] :chatgpt-content-reference{index="11"} O passo decisivo vem da equivalência energética com o coeficiente de restituição. A Eq. (26) fornece \[ \mu= \frac{3K(1-e^2)} {4\dot{\delta}^{(-)}}. \]

E a Eq. (27) resulta em

\[ \boxed{ f = K\delta^n \left[ 1+ \frac{3(1-e^2)}{4} \frac{\dot{\delta}} {\dot{\delta}^{(-)}} \right] } \] :chatgpt-content-reference{index="12"} ### Hipótese que muita gente esquece O próprio artigo diz que a dedução assume que a energia dissipada é pequena comparada à energia elástica máxima armazenada. Eles traduzem isso explicitamente como: \[ e\approx1. \]

Ou seja, a forma clássica Lankarani–Nikravesh não nasceu como uma lei universal para qualquer \(e\), especialmente \(e\to0\). [ResearchGate](https://www.researchgate.net/publication/230554857_A_Contact_Force_Model_With_Hysteresis_Damping_for_Impact_Analysis_of_Multibody_Systems)

### Convenção de sinal

A Eq. (12) define a velocidade inicial de indentação como

\[ \dot{\delta}^{(-)} = V_i^{(-)}-V_j^{(-)}. \]

No impacto direto considerado, ela representa a **velocidade relativa de aproximação**, tomada positiva nessa formulação. [ResearchGate](https://www.researchgate.net/publication/230554857_A_Contact_Force_Model_With_Hysteresis_Damping_for_Impact_Analysis_of_Multibody_Systems)

Então:

\[ \dot{\delta}^{(-)}>0 \]

na entrada/compressão, enquanto durante restituição \(\dot\delta\) troca de sinal.

Isso é extremamente importante ao implementar a equação.

---

# 4. Flores et al. — 2011

A fonte para o modelo normalmente chamado de **“Flores contact force model”** é:

**Paulo Flores, Margarida Machado, Miguel T. Silva & Jorge M. Martins, “On the continuous contact force models for soft materials in multibody dynamics”, Multibody System Dynamics 25, 357–375 (2011). DOI 10.1007/s11044-010-9237-4.** O artigo foi publicado online em 7 de dezembro de 2010 e aparece no volume de 2011. [ResearchGate](https://www.researchgate.net/publication/225871744_On_the_continuous_contact_force_models_for_soft_materials_in_multibody_dynamics?utm_source=chatgpt.com)

[Texto integral enviado por Paulo Flores](https://www.researchgate.net/publication/225871744_On_the_continuous_contact_force_models_for_soft_materials_in_multibody_dynamics?utm_source=chatgpt.com)

A derivação mantém a estrutura

\[ F_N=K\delta^n+\chi\delta^n\dot{\delta}. \]

Mas Flores recalcula o fator de histerese para representar melhor impactos com restituição menor.

Na Eq. (43):

\[ \boxed{ \chi= \frac{8K(1-c_r)} {5c_r\dot{\delta}^{(-)}} } \]

e, substituindo isso na lei de contato, chega à Eq. (44):

\[ \boxed{ F_N = K\delta^n \left[ 1+ \frac{8(1-c_r)} {5c_r} \frac{\dot{\delta}} {\dot{\delta}^{(-)}} \right] } \] :chatgpt-content-reference{index="17"} Aqui temos algo especialmente útil para sua pesquisa: a convenção de velocidade é explícita. Durante a aproximação, \[ \dot{\delta}^{(-)}>0, \]

enquanto o artigo afirma expressamente que a velocidade pós-impacto

\[ \dot{\delta}^{(+)}<0 \]

porque as esferas estão se separando. [ResearchGate](https://www.researchgate.net/publication/225871744_On_the_continuous_contact_force_models_for_soft_materials_in_multibody_dynamics)

O coeficiente obtido numericamente depois do impacto é escrito como

\[ c_r^{post} = -\frac{\dot{\delta}^{(+)}} {\dot{\delta}^{(-)}}. \] :chatgpt-content-reference{index="19"} Isso elimina bastante ambiguidade de sinal. Flores também compara explicitamente os modelos e observa que Hunt–Crossley e Lankarani–Nikravesh funcionam melhor para restituição elevada, enquanto o modelo proposto tenta aproximar melhor a faixa mais ampla \(0\le c_r\le1\). :chatgpt-content-reference{index="20"} --- # 5. Kuwabara–Kono — 1987 A publicação original é: **Goro Kuwabara & Kimitoshi Kono, “Restitution Coefficient in a Collision between Two Spheres”, Japanese Journal of Applied Physics, 26(8), 1230–1233, 1987. DOI 10.1143/JJAP.26.1230.** :chatgpt-content-reference{index="21"} [DOI do artigo original Kuwabara–Kono](https://doi.org/10.1143/JJAP.26.1230?utm_source=chatgpt.com) Aqui preciso manter a separação que você pediu: **não consegui recuperar nesta sessão o PDF original do JJAP de forma que eu pudesse auditar cada equação**. O que pode ser confirmado bibliograficamente e pelo resumo do trabalho é que Kuwabara e Kono tratam a colisão de **duas esferas viscoelásticas** e derivam \(e\) em função das propriedades elásticas, raios, massas e velocidade de colisão. Para restituição próxima de 1, encontram a relação assintótica \[ 1-e\propto v^{1/5}. \] :chatgpt-content-reference{index="23"} A literatura posterior normalmente apresenta a estrutura Kuwabara–Kono como \[ F_N \sim K\delta^{3/2} + C\delta^{1/2}\dot{\delta}, \]

isto é, o termo viscoso tem dependência

\[ \delta^{1/2}\dot\delta, \]

e **não** \(\delta^{3/2}\dot\delta\) como no Hunt–Crossley.

Mas, como essa forma exata veio nesta busca de textos posteriores e não das páginas 1230–1233 do original, **não vou fixar aqui o coeficiente multiplicativo, a letra usada pelos autores nem a convenção de sinal como se já estivessem confirmados no original**. Uma fonte posterior, por exemplo, reproduz precisamente essa estrutura Hertz + \(\sqrt{\delta}\dot\delta\), mas ela não substitui a publicação de 1987. [Repositório da UnB](https://repositorio.unb.br/bitstream/10482/48500/1/GabrielNobregaBufolo_TESE.pdf?utm_source=chatgpt.com)

Esse é um dos dois artigos que ainda merece uma busca arquivística específica pelo PDF original.

---

# 6. Nathan — 2000

Aqui a situação é excelente porque Alan Nathan mantém o PDF do artigo em seu próprio site da University of Illinois.

**Alan M. Nathan, “Dynamics of the Baseball–Bat Collision”, American Journal of Physics 68(11), 979–990, 2000. DOI 10.1119/1.1286119.** [Física do Beisebol](https://baseball.physics.illinois.edu/nathan-papers.html?utm_source=chatgpt.com)

[PDF integral no site de Alan Nathan / University of Illinois](https://baseball.physics.illinois.edu/AJP-Nov2000.pdf?utm_source=chatgpt.com)

Nathan não usa uma força Hertziana acrescida de dashpot.

Ele representa a bola como uma **mola não linear com perdas**, criando uma curva de histerese com um ramo para compressão e outro para expansão. [Física do Beisebol](https://baseball.physics.illinois.edu/AJP-Nov2000.pdf)

A energia perdida é a área do ciclo:

\[ E_{\rm lost} = \oint F(u)\,du. \tag{7} \]

A Eq. (8) usa:

\[ \boxed{ F(u)=k_1u^\alpha } \qquad \text{compressão} \]

e

\[ \boxed{ F(u)=k_2u^\beta } \qquad \text{expansão}. \]

O artigo deriva

\[ \boxed{ \beta= \frac{1+\alpha}{e_0^2}-1 } \]

e \(k_2\) é escolhido fazendo as duas forças coincidirem no ponto de compressão máxima. [Física do Beisebol](https://baseball.physics.illinois.edu/AJP-Nov2000.pdf)

Assim, a dissipação não vem de um termo

\[ C\dot u \]

ou

\[ C u^n\dot u. \]

Ela surge porque o caminho de descarregamento é diferente do caminho de carregamento.

Isso é **histerese geométrica no plano força–compressão**.

### E há uma convenção de sinal peculiar

Nathan define na Eq. (12)

\[ u(t) = R_{\rm ball} - [y_{\rm ball}(t)-y_k(t)]. \]

No sistema de coordenadas usado nas equações de movimento, o texto afirma explicitamente:

\[ \dot u<0 \]

para o ramo que ele chama de compressão, e

\[ \dot u>0 \]

para expansão/separação.

Também estabelece contato inicial em

\[ u=0,\qquad \dot u<0, \]

e separação em

\[ u=0,\qquad \dot u>0. \] :chatgpt-content-reference{index="29"} Isso é justamente um exemplo de por que **não dá para copiar uma fórmula de um artigo para outro sem conferir a convenção de sinal**. --- # A árvore histórica fica aproximadamente assim Matematicamente, eu organizaria as fontes desta maneira: \[ \boxed{\text{Hertz}} \]

contato elástico:

\[ F\propto\delta^{3/2} \]

↓

\[ \boxed{\text{Hunt–Crossley}} \]

Hertz + dissipação proporcional a

\[ \delta^n\dot\delta \]

↓

\[ \boxed{\text{Lankarani–Nikravesh}} \]

mesma estrutura, mas relacionando explicitamente o fator dissipativo a \(e\) e à velocidade inicial:

\[ F= K\delta^n \left[ 1+ \frac{3(1-e^2)}4 \frac{\dot\delta}{\dot\delta^-} \right]. \]

↓

\[ \boxed{\text{Flores}} \]

nova calibração energética:

\[ F= K\delta^n \left[ 1+ \frac{8(1-e)} {5e} \frac{\dot\delta}{\dot\delta^-} \right]. \]

Já **Kuwabara–Kono** segue outra rota viscoelástica, com a estrutura característica

\[ F_{\rm diss}\propto\delta^{1/2}\dot\delta, \]

e **Nathan** está em outra família ainda:

\[ F_{\rm carga}=k_1u^\alpha, \qquad F_{\rm descarga}=k_2u^\beta. \]

Então eu **não colocaria Nathan como simplesmente mais uma variante Hunt–Crossley**. A física da dissipação é parametrizada de forma diferente. [Física do Beisebol](https://baseball.physics.illinois.edu/AJP-Nov2000.pdf)

## O que ainda não considero confirmado no original

Há duas lacunas reais nesta busca: no **Hunt–Crossley (1975)**, confirmei diretamente no registro original o termo \(\lambda x^n\dot x\), as críticas ao Kelvin–Voigt e \(n=3/2\) para esfera–placa, mas ainda não uma transcrição página por página da relação entre \(\lambda\), \(e\) e velocidade. No **Kuwabara–Kono (1987)**, confirmei publicação, DOI, problema físico e a dependência assintótica \(1-e\propto v^{1/5}\), mas não a equação completa diretamente do PDF original. [CiNii Research](https://cir.nii.ac.jp/crid/1363107371180601344?utm_source=chatgpt.com)

Para um trabalho rigoroso, eu deixaria esses campos **em aberto**, em vez de preenchê-los usando uma revisão moderna.

**Dica:** para o seu jogo e para a síntese das bolas, vale criar uma tabela com duas colunas diferentes: **“notação original do artigo”** e **“notação normalizada do motor”**. No motor você pode padronizar \(\delta>0\) = compressão e \(\dot\delta>0\) = aproximação; na coluna original você preserva exatamente o sinal de cada autor. Isso evita um dos erros mais traiçoeiros desses modelos: inverter o sinal do termo dissipativo e acabar criando energia ou força atrativa durante a restituição.