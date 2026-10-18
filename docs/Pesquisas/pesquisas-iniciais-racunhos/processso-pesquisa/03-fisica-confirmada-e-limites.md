# Física útil confirmada e limites de aplicação

As equações abaixo são definições ou modelos básicos, não parâmetros calibrados para uma bola específica. Os relatórios 2–6 ajudam a formular o problema, mas não oferecem dados suficientes para fixar todas as constantes do simulador.

## Impacto normal e quique

Para velocidades relativas normais ao plano de contato, o coeficiente de restituição é

\[
e_n = \frac{|v^+_{rel,n}|}{|v^-_{rel,n}|}.
\]

Se a superfície está fixa e o movimento é puramente normal, pode-se escrever $e_n=|v_n^+|/|v_n^-|$. O valor pode depender da velocidade de impacto, temperatura, pressão interna, material, envelhecimento e superfície; não deve ser tratado como propriedade constante sem ensaio.

Em uma queda e rebote vertical, a aproximação

\[
e \approx \sqrt{h/H}
\]

vem da conversão ideal entre energia potencial e cinética. Ela pressupõe que as alturas $H$ e $h$ usam o mesmo datum (por exemplo, a base da bola), que os efeitos do ar são desprezíveis e que não há troca relevante com rotação ou movimento tangencial. Em estudos comparáveis, preferir COR obtido por velocidades imediatamente antes e depois do contato; quando a fonte fornecer apenas alturas, manter o resultado identificado como derivado.

No caso ideal de uma bola translacional colidindo normalmente com uma parede rígida parada, a fração de perda da energia cinética **normal translacional** é $1-e_n^2$. Isso não é, em geral, a perda da energia mecânica total: rotação, deformação recuperável, calor, vibração e movimento tangencial também podem participar. O artigo de Rod Cross discute a resposta dinâmica e a histerese em quiques de bolas: [The bounce of a ball, American Journal of Physics (1999)](https://www.physics.usyd.edu.au/~cross/PUBLICATIONS/BallBounce.pdf).

## Contato elástico de Hertz

Para dois corpos isotrópicos, elásticos, lisos, não aderentes e com pequenas deformações locais, uma forma da relação de Hertz é

\[
F_n = \frac{4}{3} E^* \sqrt{R^*}\,\delta^{3/2}, \qquad
\frac{1}{E^*}=\frac{1-\nu_1^2}{E_1}+\frac{1-\nu_2^2}{E_2}, \qquad
\frac{1}{R^*}=\frac{1}{R_1}+\frac{1}{R_2}.
\]

É um modelo de contato ideal. Uma bola oca pressurizada pode apresentar flambagem local, snap-through, flexão da carcaça e resposta viscoelástica; portanto não se deve presumir que Hertz descreva o impacto inteiro. Para a pesquisa deste projeto, usar propriedades publicadas por modelo/amostra; se não houver valores rastreáveis, marcar a propriedade como ausente em vez de solicitar medição local. Mooney–Rivlin e Ogden são famílias possíveis para sólidos hiperelásticos, não valores de material confirmados pelos relatórios.

## Arrasto e Reynolds

O número de Reynolds baseado no diâmetro $D$ é

\[
Re = \frac{\rho V D}{\mu} = \frac{V D}{\nu}.
\]

Uma representação vetorial do arrasto é

\[
\mathbf F_D = -\frac12\rho A C_D |\mathbf v_{rel}|\,\mathbf v_{rel},
\qquad A=\frac{\pi D^2}{4}
\]

para uma esfera, onde $\rho$ é a densidade do ar, $\mathbf v_{rel}$ é a velocidade da bola em relação ao ar e $C_D$ depende do escoamento e da bola. A força de sustentação/Magnus precisa de um modelo e coeficientes próprios; não decorre automaticamente de $C_D$. A página da NASA apresenta a equação de arrasto e observa a dependência experimental de $C_D$: [NASA Glenn — Drag Equation](https://www1.grc.nasa.gov/beginners-guide-to-aeronautics/drag-equation/).

Costuras, painéis, sulcos, feltro, rugosidade, rotação e orientação podem alterar a transição da camada limite e as forças. Assim, os valores de $C_D$, $C_L$ e $Re_{crit}$ não são parâmetros universais da modalidade.

### Evidência experimental de futebol: alcance e cautela

Asai e Seo testaram em túnel de vento quatro modelos específicos de bola de futebol, a velocidades de aproximadamente 7–30 m/s: Roteiro, Teamgeist II, Jabulani e Tango 12 ([artigo revisado por pares, 2013](https://doi.org/10.1186/2193-1801-2-171)). A publicação discute diferenças de crise de arrasto e de superfície entre aquelas amostras; isso é evidência de que o desenho importa, não uma tabela padrão de “bola de futebol”. O valor crítico de Reynolds da Jabulani é reportado perto de $3,3×10⁵$, mas a publicação apresenta valores de $C_D$ conflitantes para esse modelo em trechos diferentes. Por isso, esta síntese não adota um único $C_D$ para Jabulani nem transfere os demais valores a bolas atuais.

### Medida experimental de uma superball específica

Rod Cross mediu uma superball grande de 102,5 g e 60,0 mm, quicando em baixa velocidade sobre madeira lisa e rígida. Para um dos quiques analisados, o artigo reporta COR normal $e_y=0,86$ e COR horizontal $e_x=0,76$; resultados semelhantes foram obtidos em dois outros quiques. O coeficiente de atrito estático dessa superball sobre o piso de madeira foi medido como $0,52\pm0,04$. São resultados de uma amostra e condições específicas; $e_x$ é do ponto de contato no sentido horizontal, não o COR normal, e não deve ser transferido à bola-pula de 30 mm do catálogo. [Cross, Measurements of the horizontal coefficient of restitution for a superball and a tennis ball, American Journal of Physics 70 (2002)](https://doi.org/10.1119/1.1450571) ([PDF do autor](https://www.physics.usyd.edu.au/~cross/PUBLICATIONS/20.%20HorizCOR.PDF)).

## Lançador de duas rodas: relação cinemática ideal

Sob contato simétrico, rolamento sem escorregamento nas duas rodas, raios e geometria compatíveis, e velocidades tangenciais das rodas $V_{top}$ e $V_{bottom}$, a aproximação cinemática é

\[
V_{ball}\approx\frac{V_{top}+V_{bottom}}{2}, \qquad
|\omega|\approx\frac{|V_{bottom}-V_{top}|}{2R_{ball}}.
\]

O sinal da rotação depende da convenção dos eixos e de qual roda é chamada de superior. A relação não inclui deformação, deslizamento, perdas, controle do motor ou trajetória de contato. As eficiências numéricas mencionadas no relatório 6 não foram confirmadas; devem ser medidas em protótipo.

## Impulso tangencial, atrito e rotação

O quique de uma bola girando pode alternar entre escorregamento e aderência. A razão $J_t/J_n$, entre os impulsos tangencial e normal medidos, descreve o evento observado; **não é automaticamente** o coeficiente de atrito estático ou dinâmico do par de materiais. É necessário especificar superfície, estado, pressão, velocidade normal e tangencial, rotação inicial e procedimento. Os relatórios não confirmam uma tabela transferível de atrito para as bolas do projeto.

## Parâmetros físicos que ainda não estão validados

Não foram confirmados por fonte primária e ensaio correspondente: $e_n(V)$, coeficiente de restituição tangencial, atrito bola–piso, $C_D(Re,\omega)$, $C_L(Re,\omega)$, decaimento de spin, módulo/fator de perda dos materiais, espessura e rigidez da carcaça, eficiência do lançador e mudanças por temperatura, desgaste ou pressão. Ver [`04-pendencias-de-validacao.md`](Pesquisas/pesquisas-iniciais-racunhos/processso-pesquisa/04-pendencias-de-validacao.md).
