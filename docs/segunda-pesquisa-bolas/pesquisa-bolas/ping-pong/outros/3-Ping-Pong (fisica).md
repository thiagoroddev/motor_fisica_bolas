> [!NOTE]
> Localize dados experimentais e técnicos de bolas de tênis de mesa competitivas reais que sejam suficientes para criar uma simulação física convincente em um jogo indie estilo Besiege.
> 
> O objetivo NÃO é reproduzir cientificamente toda a mecânica da casca ou do polímero, mas obter parâmetros úteis para simular lançamento, queda, quique, impactos, contato com mesa e raquete, rotação, deslizamento e voo.
> 
> Priorize bolas ITTF 40+ comerciais bem identificadas, especialmente modelos de DHS, Nittaku, Butterfly, Double Fish, Xushaofa e outros fabricantes relevantes.
> 
> Mantenha separados:
> 
> - ABS;
>     
> - outros plásticos;
>     
> - celuloide legado;
>     
> - bolas 40 e 40+;
>     
> - seamed e seamless;
>     
> - fabricantes e modelos diferentes.
>     
> 
> Não atribua propriedades de uma bola genérica de ABS a uma marca específica.
> 
> Como a bola é uma casca esférica fina e oca, normalmente não pressurizada, pressão interna pode ser considerada NÃO APLICÁVEL salvo evidência experimental relevante.
> 
> Extraia principalmente:
> 
> - massa;
>     
> - diâmetro;
>     
> - espessura da parede, quando medida;
>     
> - momento de inércia, se medido ou calculável;
>     
> - material/polímero;
>     
> - construção seamed ou seamless;
>     
> - rigidez global da bola;
>     
> - curva força–deformação, quando disponível;
>     
> - deformação máxima antes e durante impactos;
>     
> - início de flambagem ou colapso da casca, quando relevante;
>     
> - recuperação da forma após deformação;
>     
> - deformação permanente em impactos fortes;
>     
> - coeficiente de restituição (COR);
>     
> - COR em diferentes velocidades de impacto;
>     
> - velocidade incidente e velocidade de rebote;
>     
> - duração do contato;
>     
> - força máxima, quando publicada;
>     
> - perda de energia/amortecimento;
>     
> - coeficiente de atrito bola–mesa;
>     
> - coeficiente de atrito bola–borracha da raquete;
>     
> - comportamento de impactos oblíquos;
>     
> - transferência e reversão de spin;
>     
> - relação entre velocidade tangencial, atrito e spin após colisão;
>     
> - slip/stick, quando houver dados úteis;
>     
> - coeficiente de arrasto aerodinâmico CD;
>     
> - influência da velocidade/Reynolds sobre o arrasto;
>     
> - coeficiente de sustentação CL ou dados para efeito Magnus;
>     
> - comportamento aerodinâmico em spins elevados;
>     
> - torque aerodinâmico e redução do spin durante o voo;
>     
> - influência da seam na aerodinâmica apenas se tiver efeito perceptível;
>     
> - diferenças relevantes entre ABS e celuloide somente quando experimentalmente demonstradas.
>     
> 
> Para contato bola–mesa, priorize:
> 
> - velocidade antes e depois do impacto;
>     
> - ângulo de entrada e saída;
>     
> - spin antes e depois;
>     
> - COR;
>     
> - atrito;
>     
> - duração do contato.
>     
> 
> Para contato bola–raquete, procure dados úteis para jogo, como:
> 
> - velocidade da bola antes do contato;
>     
> - velocidade da raquete;
>     
> - velocidade de saída;
>     
> - spin antes/depois;
>     
> - duração do contato;
>     
> - atrito efetivo;
>     
> - energia transferida.
>     
> 
> Não é necessário caracterizar detalhadamente módulo de Young, Poisson, DMA, séries de Prony, tensão de escoamento ou outras propriedades avançadas do polímero, exceto quando forem necessárias para estimar a rigidez ou deformação global da bola.
> 
> Também não é necessário modelar detalhadamente blade, sponge e rubber da raquete. Para o jogo, priorize o efeito resultante do conjunto sobre:
> 
> - COR;
>     
> - atrito;
>     
> - velocidade de saída;
>     
> - geração de spin.
>     
> 
> No final, produza uma tabela compacta para uso em um motor de física:
> 


> |Parâmetro|Valor/faixa|Unidade|Condição|Fonte|
> |---|---|---|---|---|
> |Massa||kg|||
> |Raio||m|||
> |Espessura da parede||mm|||
> |Momento de inércia||kg·m²|||
> |COR baixa velocidade|||||
> |COR média velocidade|||||
> |COR alta velocidade|||||
> |Rigidez efetiva||N/m|||
> |Deformação máxima típica||mm|||
> |Tempo de contato||ms|||
> |Atrito bola–mesa|||||
> |Atrito bola–borracha|||||
> |CD|||velocidade/Re||
> |CL / Magnus|||spin/Re||
> |Spin decay|||||
> 
> Depois dos dados científicos, proponha um **modelo simplificado para videogame**, indicando quais propriedades realmente precisam ser implementadas.
> 
> Forneça valores, curvas ou aproximações para:
> 
> 1. gravidade e movimento balístico;
>     
> 2. arrasto do ar;
>     
> 3. efeito Magnus;
>     
> 4. redução do spin durante o voo;
>     
> 5. quique dependente da velocidade;
>     
> 6. atrito bola–mesa;
>     
> 7. impacto oblíquo e alteração do spin;
>     
> 8. contato bola–raquete;
>     
> 9. deformação/amortecimento durante impactos fortes.
>     
> 
> Quando COR, atrito, deformação ou aerodinâmica variarem significativamente com velocidade ou spin, prefira uma pequena tabela, curva simplificada ou função em vez de uma única constante.
> 
> Separe claramente:
> 
> - **DADO MEDIDO** — resultado experimental;
>     
> - **REGULAMENTAR/FABRICANTE** — especificação oficial;
>     
> - **DERIVADO** — calculado a partir de dados publicados;
>     
> - **APROXIMAÇÃO PARA JOGO** — parâmetro simplificado recomendado para o motor de física.
>     
> 
> Não:
> 
> - modele automaticamente a bola como esfera maciça;
>     
> - transfira propriedades de celuloide para ABS;
>     
> - transfira COR, atrito ou rigidez entre fabricantes sem indicar que são bolas diferentes;
>     
> - trate a seam como relevante se os dados mostrarem efeito desprezível para a escala da simulação.
>     
> 
> Priorize uma simulação perceptualmente convincente, estável e barata computacionalmente, em vez de uma reprodução completa da mecânica de cascas finas.



Sim. Para um jogo estilo **Besiege**, já dá para montar um modelo de bola de tênis de mesa bastante convincente sem resolver a casca fina por elementos finitos.

A ideia central é esta: trate a bola como um **rigid body esférico oco para massa e inércia**, mas faça colisões com **COR dependente da velocidade + impulso tangencial dependente do deslizamento/spin**. No voo, use drag + Magnus. Flambagem, deformação real e ruptura só precisam aparecer em impactos extremos.

E manteria `pressãoInterna = NÃO APLICÁVEL`: nada nas bolas competitivas estudadas justifica tratá-las como bolas pneumáticas infladas.

---

# 1. Quais bolas reais dão os melhores dados

Hoje, os conjuntos mais úteis para um jogo são estes:

|Bola|Material|Construção|Dados úteis para jogo|
|---|---|---|---|
|**DHS D40+ 3-Star**|ABS segundo o artigo; não houve análise química do lote|seamed|quique dinâmico em várias velocidades, dano, golpes reais|
|**Nittaku 40+ 3-Star**|ABS segundo o artigo; não houve análise química do lote|seamed|idem|
|**Nittaku 3-Star Premium plástico**|plástico não-celuloide, polímero exato não identificado|seamed|massa, diâmetro, COR, atrito, spin após mesa|
|**Nittaku 3-Star Premium celuloide**|celuloide|seamed|massa, diâmetro, COR, atrito e excelente aerodinâmica|
|**Double Fish V40+ Volant 3-Star**|ABS declarado pelo fabricante|seamed|construção + estudo estático de dureza/quique|
|**Butterfly A40+ 3-Star**|plástico|seamed|dureza/quique; polímero exato não confirmado|
|**Yinhe S40+**|plástico|seamless|dureza/quique|
|**729 40+**|plástico|seamless|dureza/quique|
|**Joola Flash 40+**|plástico|seamless|dureza/quique|
|**Xushaofa 40+ 3-Star**|“poly plastic” declarado pelo fabricante|seamless|construção; faltam bons dados dinâmicos publicados|

Lu et al. testaram nove bolas competitivas aprovadas pela ITTF, cobrindo DHS, Nittaku, Double Fish, Butterfly, Yinhe, 729 e Joola, justamente com modelos seamed e seamless. O trabalho confirma que marca, processo de fabricação e material afetam dureza e quique, mas não publica uma caracterização dinâmica completa para cada bola. [PLOS](https://journals.plos.org/plosone/article?id=10.1371%2Fjournal.pone.0301560&utm_source=chatgpt.com)

A Xushaofa identifica sua 3-Star 40+ como **poly plastic seamless**, aprovada ITTF/USATT, mas não encontrei um conjunto experimental comparável aos estudos de DHS/Nittaku. [Xushaofa Sports](https://www.xushaofa-sports.com/shop/3-star-ball?utm_source=chatgpt.com) A Double Fish, por outro lado, identifica explicitamente a V40+ Volant 3-Star como **ABS seamed**. [Double Fish](https://www.doublefish.com/best-quality-double-fish-v40-volant-3-stars-table-tennis-ball_p28.html?utm_source=chatgpt.com)

---

# 2. Massa, raio e inércia

A regra ITTF usa:

\[ d=40\text{ mm} \]\[ m=2,7\text{ g}. \]

A mesa regulamentar deve produzir aproximadamente 23 cm de rebound quando a bola padrão cai de 30 cm. [Federação Internacional de Tênis de Mesa](https://db.ittf.com/sites/default/files/public/2024-02/2024_ITTF_Statutes_clean_version.pdf?utm_source=chatgpt.com)

Para física do jogo:

\[ m=0,0027\ {\rm kg} \]\[ R=0,020\ {\rm m}. \]

## Não use a inércia de esfera sólida

Para esfera sólida:

\[ I_\text{sólida}=\frac25mR^2 \]

seria aproximadamente:

\[ 4,32\times10^{-7}\ {\rm kg\,m^2}. \]

Isso concentra massa demais perto do centro.

Uma bola de tênis de mesa é muito mais próxima de uma **casca esférica fina**:

\[ I\simeq\frac23mR^2 \]

portanto:

\[ \boxed{ I\simeq7,20\times10^{-7}\ {\rm kg\,m^2} } \]

**DERIVADO — aproximação de casca uniforme.**

Isso é importante para spin. A mesma força tangencial produz uma resposta angular diferente se você usar \(2/5mR^2\) em vez de \(2/3mR^2\).

No experimento Nittaku plástico, a massa medida foi:

\[ 2,726\pm0,008\text{ g} \]

e o diâmetro:

\[ 40,0\pm0,2\text{ mm}. \]

Isso daria, sob a mesma aproximação de casca fina:

\[ I\approx7,27\times10^{-7}\ {\rm kg\,m^2}. \]

Para a Nittaku de celuloide:

\[ m=2,742\pm0,007\text{ g}, \qquad d=39,6\text{ mm}, \]

dando aproximadamente:

\[ I\approx7,17\times10^{-7}\ {\rm kg\,m^2}. \]

As massas e diâmetros são **MEDIDOS**; os momentos de inércia são **DERIVADOS**, não medidos. [PubMed Central (PMC)](https://pmc.ncbi.nlm.nih.gov/articles/PMC5304273/?utm_source=chatgpt.com)

---

# 3. Espessura da parede

Aqui existe uma lacuna importante.

Para **DHS D40+, Nittaku 40+, Butterfly A40+, Double Fish V40+ etc.**, não encontrei uma espessura de parede publicada e medida diretamente na mesma amostra dos ensaios dinâmicos.

Portanto:

> **não coloque “0,38 mm” como espessura da DHS D40+.**

Existe, porém, uma excelente medição em uma bola comercial antiga de **celuloide, marca não identificada**:

\[ t=0,38\pm0,02\text{ mm}. \]

A mesma amostra tinha:

\[ d_\text{meridiano}=39,70\pm0,05\text{ mm} \]

e:

\[ d_\text{equador}=39,60\pm0,05\text{ mm}. \]

Era formada por duas meias-cascas de celuloide sobrepostas na região equatorial. [ScienceDirect](https://www.sciencedirect.com/science/article/abs/pii/S002074030500216X?utm_source=chatgpt.com)

**DADO MEDIDO — celuloide genérico legado.**

Para seu jogo, isso serve para entender a escala da casca, mas **não é necessário usar a espessura na dinâmica** se você já fornece massa e momento de inércia diretamente.

---

# 4. O dado mais importante: quique depende muito da velocidade

Esse provavelmente é o parâmetro que mais melhora o realismo.

Tian et al. testaram explicitamente:

- **DHS D40+ 3-Star**;
- **Nittaku 40+ 3-Star**;

em colisões verticais com uma mesa. Cada modelo foi testado repetidamente em diferentes velocidades. [DOI](https://doi.org/10.1038/s41598-024-73829-3?utm_source=chatgpt.com)

## DHS D40+ 3-Star

|Regime|Velocidade incidente média|Rebote médio|\(v_r/v_i\) derivado|
|---|---|---|---|
|baixa|5,06 m/s|4,47 m/s|**0,883**|
|média|13,23 m/s|10,14 m/s|**0,766**|
|alta|23,86 m/s|12,59 m/s|**0,528**|

## Nittaku 40+ 3-Star

|Regime|Velocidade incidente média|Rebote médio|\(v_r/v_i\) derivado|
|---|---|---|---|
|baixa|6,29 m/s|5,35 m/s|**0,851**|
|média|13,06 m/s|11,09 m/s|**0,849**|
|alta|21,42 m/s|14,06 m/s|**0,656**|

As velocidades são **MEDIDAS**. A última coluna é minha razão entre as médias, então classifico como **DERIVADO**, e não como o COR instantâneo publicado pelos autores. [PubMed Central (PMC)](https://pmc.ncbi.nlm.nih.gov/articles/PMC11442490/?utm_source=chatgpt.com)

Isso deixa uma coisa muito clara:

> usar `restitution = 0.88` para todo impacto ficaria errado em pancadas fortes.

A dissipação cresce bastante com a velocidade.

---

# 5. Uma curva de COR ótima para videogame

Há um resultado particularmente interessante de 2026: o modelo usado para um robô autônomo real de tênis de mesa usa experimentalmente:

\[ \boxed{ e_\text{mesa}(v_n)=0,98-0,02v_n } \]

e:

\[ \boxed{\mu_\text{mesa}=0,25}. \]

O sistema também distingue **sliding** e **rolling** durante a colisão. [DOI](https://doi.org/10.1038/s41586-026-10338-5?utm_source=chatgpt.com)

Isso é quase perfeito para um videogame.

Aplicando a função:

|\(v_n\)|COR|
|---|---|
|2 m/s|0,94|
|5 m/s|0,88|
|10 m/s|0,78|
|15 m/s|0,68|
|20 m/s|0,58|
|25 m/s|0,48|

Eu colocaria um limite para evitar comportamento estranho:

\[ \boxed{ e(v_n)= \operatorname{clamp}(0,98-0,02|v_n|,\;0,45,\;0,92) } \]

**APROXIMAÇÃO PARA JOGO.**

Ela também bate muito bem com o DHS D40+ no regime lento:

- função → 0,88 em 5 m/s;
- DHS experimental → ~0,883.

Em média/alta velocidade, cada fabricante começa a divergir mais.

---

# 6. Presets DHS e Nittaku

Se quiser que modelos diferentes realmente tenham “personalidade”, eu usaria interpolação de lookup table, em vez de uma equação universal.

### DHS D40+ 3-Star

```
vn        e
0         0.90
5.06      0.883
13.23     0.766
23.86     0.528
30        0.48
35        DAMAGE
```

### Nittaku 40+ 3-Star

```
vn        e
0         0.90
6.29      0.851
13.06     0.849
21.42     0.656
27.5      DAMAGE
```

**APROXIMAÇÃO PARA JOGO baseada em DADOS MEDIDOS/DERIVADOS.**

Não extrapolaria as regressões lineares do artigo até zero, porque elas têm intercepto não físico para esse propósito.

---

# 7. Colapso e dano da bola

Tian et al. encontraram limiares interessantes.

### DHS D40+

Início de dano:

\[ 34,53-36,71\ {\rm m/s}. \]

O dano típico foi uma **concavidade/groove para dentro**.

### Nittaku 40+

Início de dano:

\[ 27,57-29,30\ {\rm m/s}. \]

A Nittaku apresentou ruptura/deformação maior, com aspecto mais frágil. [DOI](https://doi.org/10.1038/s41598-024-73829-3)

Isso dá uma implementação muito barata:

```
normalImpactSpeed < 25 m/s:
    comportamento normal

25–30 m/s:
    impacto extremo
    maior perda de energia

> 28 m/s Nittaku:
    chance de dano

> 35 m/s DHS:
    chance de dano
```

Para um jogo estilo Besiege, você pode inclusive fazer a bola **amassar visualmente ou quebrar**.

Durante uma partida normal isso quase nunca aparece, mas em máquinas malucas e lançadores do jogador vira uma mecânica divertida.

---

# 8. Rigidez, deformação e duração do impacto

Não temos uma rigidez dinâmica confiável e publicada para a mesma DHS D40+ do experimento acima.

Mas existe uma excelente ordem de grandeza experimental numa bola genérica de 40 mm, 2,49 g.

A \(3,13\,m/s\):

- deformação máxima do centro:\[ 0,68\text{ mm} \]
- duração:\[ 0,66\text{ ms} \]
- pico de força:\[ 40\text{ N}. \] :chatgpt-content-reference{index="10"} \]

Uma rigidez secante bem simplificada seria:

\[ k_{\rm eff}\approx\frac{40}{0,00068} \]\[ \boxed{k_{\rm eff}\approx5,9\times10^4\ {\rm N/m}}. \]

**DERIVADO — bola genérica, não DHS/Nittaku.**

É bom como escala para animação/spring model, mas não atribua isso a uma D40+.

## Para o jogo

Eu nem resolveria essa mola em tempo real.

Use:

\[ k_\text{visual}\approx60\,000\ {\rm N/m} \]

somente para calcular um `squash` visual:

\[ \delta=\frac{F}{k}. \]

Limite:

```
squash normal: 0–1 mm
squash exagerado visual: 0–2 mm
```

Depois restaure rapidamente.

---

# 9. Contato de ~1 ms: não tente resolver literalmente

Uma colisão rígida pode durar menos de 1 ms.

Isso significa que, a 60 FPS:

\[ \Delta t=16,7\text{ ms} \]

ou mesmo num physics tick de 240 Hz:

\[ \Delta t=4,17\text{ ms}, \]

o impacto real ocorre inteiro dentro de uma fração de um tick.

Então, para jogo:

> **não tente reproduzir a deformação da casca durante cada milissegundo. Use impulso.**

Use CCD para impedir tunnelling.

Se quiser deformação visual, faça o squash durar artificialmente alguns frames.

---

# 10. Atrito bola–mesa: temos dados muito bons

O estudo Nittaku é excelente porque compara:

- Nittaku 3-Star Premium celuloide;
- Nittaku 3-Star Premium plástico;
- mesma fabricante;
- mesma classificação;
- ambas seamed;
- cinco bolas de cada tipo. [PubMed Central (PMC)](https://pmc.ncbi.nlm.nih.gov/articles/PMC5304273/?utm_source=chatgpt.com)

O coeficiente efetivo de atrito depende da velocidade do ponto de contato.

Para celuloide:

\[ \boxed{ \mu=0,0017v_{cp}+0,1635 } \]

Para a Nittaku plástica:

\[ \boxed{ \mu=0,0011v_{cp}+0,2526 } \]

onde \(v_{cp}\) caracteriza a velocidade tangencial inicial no contato. [PubMed Central (PMC)](https://pmc.ncbi.nlm.nih.gov/articles/PMC5304273/?utm_source=chatgpt.com)

Exemplos da curva da bola plástica:

|\(v_{cp}\)|\(\mu\)|
|---|---|
|0 m/s|0,253|
|5|0,258|
|10|0,264|
|20|0,275|

Para jogo, a diferença é pequena o bastante para simplificar:

\[ \boxed{\mu_\text{mesa}=0,25} \]

Isso é interessante porque o modelo de robótica de 2026 chegou independentemente exatamente a **0,25** para sua dinâmica mesa–bola. [DOI](https://doi.org/10.1038/s41586-026-10338-5?utm_source=chatgpt.com)

---

# 11. A melhor parte: não aplique atrito diretamente à velocidade do centro

O que determina o sliding é a velocidade **do ponto da esfera que encosta na mesa**.

Se:

- \(\vec v\) = velocidade linear;
- \(\vec\omega\) = spin;
- \(\vec r=-R\vec n\);

então:

\[ \boxed{ \vec u= \vec v_t+\vec\omega\times\vec r } \]

é a velocidade de deslizamento na superfície.

Isso permite naturalmente:

- topspin acelerar a bola depois do quique;
- backspin desacelerá-la;
- sidespin desviar lateralmente;
- spin ser perdido ou até invertido;
- transição sliding → rolling.

Isso é bem mais importante que simular a deformação da casca.

---

# 12. Um algoritmo barato de slip/stick

Para a mesa rígida:

Normal:

\[ J_n=-(1+e)m v_n. \]

O impulso tangencial necessário para zerar completamente o sliding é:

\[ J_t^* = -\frac{u_t} { 1/m+R^2/I }. \]

Usando:

\[ I=\frac23mR^2, \]

temos:

\[ \frac{1}{ 1/m+R^2/I } = 0,4m. \]

Logo:

\[ \boxed{ J_t^*=-0,4m\,u_t } \]

Depois basta aplicar Coulomb:

\[ |J_t|\le\mu J_n. \]

Então:

\[ J_t= \operatorname{clampMagnitude} (J_t^*,\mu J_n). \]

Atualizações:

\[ \vec v'= \vec v+ \frac{J_n\vec n+\vec J_t}{m} \]

e:

\[ \vec\omega'= \vec\omega+ I^{-1}(\vec r\times\vec J_t). \]

Esse pequeno modelo entrega praticamente tudo que interessa para o jogo:

- slip;
- stick;
- rolling;
- transferência entre velocidade e rotação;
- topspin;
- backspin;
- sidespin.

Sem elementos finitos.

---

# 13. E isso realmente reproduz comportamento observado?

Sim.

No estudo Nittaku foi simulada uma condição de saque:

antes:

\[ v_x=21,0\ {\rm km/h} \]\[ v_z=-8,0\ {\rm km/h} \]\[ \omega=60\ {\rm rps} \]

backspin.

Depois do contato:

### Celuloide

\[ v_x=17,2\ {\rm km/h} \]\[ v_z=7,7\ {\rm km/h} \]\[ \omega=47\ {\rm rps}. \]

### Plástico

\[ v_x=16,3\ {\rm km/h} \]\[ v_z=7,7\ {\rm km/h} \]\[ \omega=44\ {\rm rps}. \]

São resultados **DERIVADOS pelos autores a partir das regressões experimentais**, não um único lançamento medido nessas condições. [ResearchGate](https://www.researchgate.net/publication/312344216_Effect_of_Changing_Table_Tennis_Ball_Material_from_Celluloid_to_Plastic_on_the_Post-Collision_Ball_Trajectory?utm_source=chatgpt.com)

É exatamente o comportamento que queremos num jogo: no backspin, parte da energia de translação e rotação é dissipada/redistribuída no contato.

---

# 14. Bola–borracha da raquete

Aqui é diferente da mesa.

Uma borracha ofensiva moderna é macia e altamente aderente. Não basta tratar tudo como Coulomb simples.

Trabalhos experimentais mostram que a superfície pode:

1. parar o sliding relativo;
2. deformar-se tangencialmente;
3. armazenar energia;
4. devolver essa energia;
5. produzir uma velocidade tangencial de saída oposta à de entrada.

Ou seja, existe um efeito parecido com **restituição tangencial**. [SAS Sports Science](https://sasportssience.blob.core.windows.net/ijtts/IJTTS_2_pdf%20files/IJTTS_2_1_14_Tiefenbacher_The%20Impact.pdf?utm_source=chatgpt.com)

Rinaldi et al. testaram impactos em coatings de raquete com:

\[ v=14\ {\rm m/s} \]

ângulos:

\[ 0^\circ,\;30^\circ,\;60^\circ \]

e spins:

\[ 0,\;-33,\;-66\ {\rm rps}. \]

O estudo mostra justamente que supor aderência tangencial perfeita não reproduz todos os ângulos de rebound e spin. [MDPI](https://www.mdpi.com/2076-3417/9/1/158?utm_source=chatgpt.com)

## Para seu jogo

Eu faria a colisão da raquete no **referencial da superfície da raquete**.

Calcule:

\[ \vec v_\text{rel} = \vec v_\text{bola} - \vec v_\text{raquete-no-contato}. \]

Depois aplique:

- COR normal;
- impulso tangencial;
- velocidade da própria raquete;
- spin resultante.

Não precisa simular sponge.

---

# 15. Quanto colocar de atrito na borracha?

Aqui eu evitaria fingir que existe um único \(\mu\) universal.

Um estudo tribológico com bola plástica 40+ encontrou, por exemplo:

|Rubber|CoF com bola 40+ plástica|
|---|---|
|pimples-in / inverted|**1,669**|
|raw pimples-out|0,722|
|pimples-out|0,547|
|long pips|0,499|

Mas as bolas não foram identificadas por fabricante/modelo e o teste foi tribológico, não uma colisão completa de raquete. Portanto esses números **não devem virar “μ da DHS D40+”**. [SAS Sports Science](https://sasportssience.blob.core.windows.net/proceedings/BOOK_OF_ABSTRACTS_2015_FINAL.pdf?utm_source=chatgpt.com)

Para jogo eu usaria presets:

```
inverted offensive:
    grip = 1.0

short pips:
    grip = 0.65

long pips:
    grip = 0.45
```

e trataria isso como um **parâmetro relativo de aderência**, não literalmente o coeficiente tribológico.

---

# 16. Aerodinâmica — aqui a bola é tão leve que importa muito

Para a força de arrasto:

\[ \boxed{ \vec F_D = -\frac12\rho C_D A|\vec v|\vec v } \]

onde:

\[ A=\pi R^2. \]

Para \(R=0,02\):

\[ A=1,2566\times10^{-3}\ {\rm m^2}. \]

A bola pesa só 2,7 g, então drag não é um detalhe: ele altera bastante a trajetória.

---

# 17. Dados aerodinâmicos reais — Nittaku 3-Star Premium de celuloide

Este é um dos conjuntos mais completos e rastreáveis.

A amostra foi explicitamente:

> **Nittaku 3-Star Premium — celluloid**

com:

\[ d=39,8\text{ mm} \]

e:

\[ m=2,74\text{ g}. \]

O estudo cobriu:

\[ 3\times10^4<Re<9\times10^4 \]

e:

\[ 0<S<1. \] :chatgpt-content-reference{index="18"} ## Drag medido Sem spin, em: \[ Re=4\times10^4 \]

foi medido:

\[ \boxed{C_D=0,421}. \]

Com:

\[ Re=4\times10^4,\quad S=1 \]

:

\[ C_D=0,419. \]

Em:

\[ Re=9\times10^4,\quad S\approx0,48 \]

:

\[ C_D\approx0,354-0,358. \] :chatgpt-content-reference{index="19"} Portanto, para o jogo: \[ \boxed{C_D\approx0,42} \]

é um excelente ponto inicial.

Mas atenção:

> esses valores são **MEDIDOS em Nittaku de celuloide**, não em DHS D40+ ABS.

Para uma bola 40+ genérica no jogo, usar 0,42 é uma **APROXIMAÇÃO PARA JOGO baseada numa esfera real de tamanho e massa quase idênticos**.

---

# 18. Magnus — não é simplesmente linear

Defina o spin parameter:

\[ \boxed{ S=\frac{R|\omega|}{|\vec v|} } \]

com \(\omega\) em rad/s.

Força Magnus:

\[ \boxed{ \vec F_M= \frac12\rho C_LA v^2 \frac{\vec\omega\times\vec v} {|\vec\omega\times\vec v|} } \]

Na Nittaku de celuloide:

em:

\[ Re=4\times10^4,\quad S=1 \]

foi medido:

\[ \boxed{C_L=0,322}. \]

Mas em:

\[ Re=9\times10^4,\quad S\approx0,5 \]

:

\[ C_L=-0,005\approx0. \]

É a chamada **lift crisis**. [Scribd](https://www.scribd.com/document/767675849/1361-6404-aa51ea?utm_source=chatgpt.com)

Nos spins pequenos:

\[ S<0,3, \]

o trabalho encontrou aproximadamente:

\[ C_L\approx0,8S. \]

Depois o crescimento satura e pode entrar numa região de queda abrupta. [Scribd](https://www.scribd.com/document/767675849/1361-6404-aa51ea?utm_source=chatgpt.com)

---

# 19. Magnus simplificado para o jogo

Eu começaria com:

\[ C_L= \begin{cases} 0,8S,&S<0,3\\ 0,24+0,13\frac{S-0,3}{0,7},&0,3\le S<1\\ 0,37,&S\ge1 \end{cases} \]

e um clamp:

\[ 0\le C_L\le0,38. \]

**APROXIMAÇÃO PARA JOGO.**

Isso preserva:

- crescimento rápido em spin baixo;
- saturação em spin alto;
- ausência de Magnus absurdo.

Se quiser física mais sofisticada depois, adicione a lift crisis somente em:

```
Re > 70 000
0.4 < S < 0.6
```

reduzindo temporariamente \(C_L\).

Para um indie, eu começaria **sem** lift crisis. É um fenômeno legal, mas não é essencial para o feeling básico.

---

# 20. Spin decay durante o voo

Esse é curioso.

No experimento de voo Nittaku, durante cada trajetória:

- a velocidade translacional chegou a cair ~25%;
- a rotação permaneceu aproximadamente constante, dentro de cerca de **2%**. [Scribd](https://www.scribd.com/document/767675849/1361-6404-aa51ea?utm_source=chatgpt.com)

Isso resolve nosso problema de forma elegante:

> durante o voo curto de uma bola de tênis de mesa, você praticamente pode **não aplicar spin decay**.

Para um rally típico:

```
angularDrag = 0
```

é perfeitamente aceitável como aproximação.

Ou, para evitar spin eterno caso a bola fique voando por vários segundos:

\[ \omega(t)=\omega_0e^{-t/8} \]

**APROXIMAÇÃO PARA JOGO.**

Em 0,5 s isso preserva cerca de 94% do spin.

Mas minha escolha inicial seria simplesmente:

```
spinDecay = 0
```

durante voo normal.

---

# 21. Seam: vale a pena simular?

Na escala de um jogo como Besiege:

**não inicialmente**.

O estudo com nove modelos encontrou diferenças entre polos/equador em algumas bolas seamed, mas não uma regra universal em que a costura domina o comportamento. Butterfly, Nittaku e algumas DHS apresentaram níveis diferentes de uniformidade. [PLOS](https://journals.plos.org/plosone/article?id=10.1371%2Fjournal.pone.0301560&utm_source=chatgpt.com)

Nos estudos antigos de casca de celuloide, a região sobreposta não alterou fortemente o regime global de post-buckling daquela amostra. [ScienceDirect](https://www.sciencedirect.com/science/article/abs/pii/S002074030500216X?utm_source=chatgpt.com)

Então:

```
seamAerodynamics = false
seamCollisionModifier = false
```

inicialmente.

Você ganha muito mais realismo implementando COR(v), spin e Magnus.

---

# 22. Tabela compacta para o motor

Esta tabela é um **preset de jogo para uma 40+ competitiva genérica**. Quando um valor vem de outra bola, deixo explícito.

|Parâmetro|Valor/faixa|Unidade|Condição|Fonte|
|---|---|---|---|---|
|Massa|**0,0027**|kg|ITTF 40+|**REGULAMENTAR** [Federação Internacional de Tênis de Mesa](https://db.ittf.com/sites/default/files/public/2024-02/2024_ITTF_Statutes_clean_version.pdf?utm_source=chatgpt.com)|
|Raio|**0,020**|m|ITTF 40+|**REGULAMENTAR** [Federação Internacional de Tênis de Mesa](https://db.ittf.com/sites/default/files/public/2024-02/2024_ITTF_Statutes_clean_version.pdf?utm_source=chatgpt.com)|
|Espessura da parede|**NR para bolas ABS modernas identificadas**; 0,38±0,02 apenas celuloide genérico|mm|legado|**MEDIDO**, não transferir [ScienceDirect](https://www.sciencedirect.com/science/article/abs/pii/S002074030500216X?utm_source=chatgpt.com)|
|Momento de inércia|**7,20×10⁻⁷**|kg·m²|casca fina, 2,7 g/40 mm|**DERIVADO**|
|Pressão interna|**N/A**|—|casca oca não pneumática|**APROX. FÍSICA**|
|COR baixa velocidade|**≈0,88**|—|~5 m/s|DHS medido/derivado; modelo genérico 0,98−0,02v|
|COR média|**≈0,77–0,85**|—|~13 m/s|DHS/Nittaku [PubMed Central (PMC)](https://pmc.ncbi.nlm.nih.gov/articles/PMC11442490/?utm_source=chatgpt.com)|
|COR alta|**≈0,53 DHS / 0,66 Nittaku**|—|~21–24 m/s|**DERIVADO de velocidades médias** [PubMed Central (PMC)](https://pmc.ncbi.nlm.nih.gov/articles/PMC11442490/?utm_source=chatgpt.com)|
|Rigidez efetiva|**≈6×10⁴**|N/m|bola genérica, ~3,1 m/s|**DERIVADO; não marca específica** [ResearchGate](https://www.researchgate.net/publication/315474128_Impact_of_a_ping-pong_ball?utm_source=chatgpt.com)|
|Deformação máxima típica|**≈0,5–1,0**|mm|impacto normal moderado|**APROX.**, 0,68 mm medido em bola genérica [ResearchGate](https://www.researchgate.net/publication/315474128_Impact_of_a_ping-pong_ball?utm_source=chatgpt.com)|
|Tempo de contato mesa rígida|**≈0,66**|ms|~3,1 m/s, bola genérica|**MEDIDO**, não marca específica [ResearchGate](https://www.researchgate.net/publication/315474128_Impact_of_a_ping-pong_ball?utm_source=chatgpt.com)|
|Atrito bola–mesa|**≈0,25**|—|plástico moderno, simplificado|**MEDIDO/modelado** [PubMed Central (PMC)](https://pmc.ncbi.nlm.nih.gov/articles/PMC5304273/?utm_source=chatgpt.com)|
|Atrito bola–borracha|não há scalar universal; ~0,5–1+ dependendo de rubber|—|contato compliant|**MEDIDO genérico/APROX. jogo** [SAS Sports Science](https://sasportssience.blob.core.windows.net/proceedings/BOOK_OF_ABSTRACTS_2015_FINAL.pdf?utm_source=chatgpt.com)|
|\(C_D\)|**≈0,42**|—|Re ~4×10⁴|**MEDIDO Nittaku celuloide; fallback de jogo** [Scribd](https://www.scribd.com/document/767675849/1361-6404-aa51ea?utm_source=chatgpt.com)|
|\(C_L\) / Magnus|**≈0,8S para S<0,3; ~0,32 em S=1**|—|Nittaku celuloide|**MEDIDO + APROX.** [Scribd](https://www.scribd.com/document/767675849/1361-6404-aa51ea?utm_source=chatgpt.com)|
|Spin decay|**≈0 durante voo curto**|—|trajetória experimental|rotação mudou <~2% no voo Nittaku celuloide [Scribd](https://www.scribd.com/document/767675849/1361-6404-aa51ea?utm_source=chatgpt.com)|
|Dano DHS D40+|**34,53–36,71**|m/s|impacto forte|**MEDIDO** [DOI](https://doi.org/10.1038/s41598-024-73829-3)|
|Dano Nittaku 40+|**27,57–29,30**|m/s|impacto forte|**MEDIDO** [DOI](https://doi.org/10.1038/s41598-024-73829-3)|

---

# 23. Modelo simplificado que eu realmente implementaria

## 1. Gravidade

Normal:

\[ \boxed{ \vec a_g=(0,-9,81,0) } \]

Sem truque.

---

## 2. Arrasto

A cada physics step:

\[ \vec F_D= -\frac12\rho A C_D |\vec v|\vec v \]

com:

```
rho = 1.20 kg/m³
Cd  = 0.42
A   = PI * 0.02²
m   = 0.0027
```

Primeira versão: `Cd = 0.42` constante.

Depois, se quiser:

```
low Re       Cd = 0.45
normal play  Cd = 0.42
very fast    Cd = 0.36–0.40
```

---

## 3. Magnus

Calcule:

\[ S=\frac{R|\omega_\perp|}{v}. \]

Depois lookup de \(C_L(S)\).

Força:

\[ \vec F_M= \frac12\rho A C_L v^2 \hat{(\omega\times v)}. \]

Isso vai fazer topspin, backspin e sidespin aparecerem naturalmente.

---

## 4. Spin decay

Versão 1:

```
omega = constante durante o voo
```

Versão 2:

```
omega *= exp(-dt / 8.0)
```

Eu usaria a primeira.

---

# 24. Quique

Em vez de:

```
vy *= -0.9
```

faça:

```
const vn = abs(dot(velocity, normal));

const restitution = clamp(
  0.98 - 0.02 * vn,
  0.45,
  0.92
);
```

Depois calcule o impulso normal.

Só isso já vai deixar:

- drops → bem elásticos;
- drives → dissipativos;
- smashes → muito dissipativos.

Muito mais convincente que um COR constante.

---

# 25. Atrito/spin na mesa

Use:

```
mu = 0.25
```

e calcule a velocidade do ponto de contato.

Se há sliding:

```
|Jt_required| > mu * Jn
```

então limite:

```
Jt = direction * mu * Jn
```

Se não:

```
Jt = Jt_required
```

e o contato atinge stick/rolling.

Isso automaticamente dá um quique diferente para:

- topspin;
- backspin;
- sidespin;
- bola sem rotação.

---

# 26. Raquete

Trate a raquete como uma **superfície móvel**.

Entrada:

```
ball velocity
ball spin
racket linear velocity
racket angular velocity
racket normal
rubber grip
```

Calcule tudo no referencial do ponto da raquete.

Eu criaria três propriedades abstratas para a cobertura:

```
normalRestitution
tangentialGrip
spinReturn
```

Por exemplo:

### Inverted ofensiva

```
normalRestitution = 0.82
tangentialGrip    = 1.00
spinReturn        = 0.75
```

### Short pips

```
normalRestitution = 0.85
tangentialGrip    = 0.65
spinReturn        = 0.45
```

### Long pips

```
normalRestitution = 0.75
tangentialGrip    = 0.40
spinReturn        = -0.20
```

Esses três presets são **APROXIMAÇÕES PARA JOGO**, não dados de uma borracha comercial específica.

A vantagem é que você consegue simular equipamentos diferentes sem precisar modelar sponge e pips.

---

# 27. Deformação

Eu não daria soft-body à bola.

O rigid body continua esférico para colisão.

Só no render:

```
impact < 5 m/s:
    squash 0–0.5 mm

5–15 m/s:
    squash 0.5–1.0 mm

15–25 m/s:
    squash 1–2 mm visual

> damageThreshold:
    permanentDent / crack
```

O squash verdadeiro acontece rápido demais para ser claramente visto; então um jogo pode exagerar um pouco visualmente sem mudar a física.

---

# 28. Arquitetura final que eu usaria

A bola teria algo próximo disto:

```
TableTennisBall
│
├── mass = 0.0027 kg
├── radius = 0.020 m
├── inertia = 7.2e-7 kg·m²
│
├── aerodynamics
│   ├── Cd(v, spin)
│   ├── Cl(spinParameter, Re)
│   └── angularDrag ≈ 0
│
├── tableContact
│   ├── COR(vNormal)
│   ├── mu = 0.25
│   └── slipStickSolver
│
├── racketContact
│   ├── surfaceVelocity
│   ├── normalCOR
│   ├── tangentialGrip
│   └── spinReturn
│
└── damage
    ├── normalImpactThreshold
    └── visualDentOrBreak
```

Não teria:

```
Young modulus solver
shell FEM
internal pressure solver
finite element mesh
local wall buckling solver
seam collision geometry
```

para a física normal do jogo.

---

# Prioridade real de implementação

Se eu estivesse fazendo esse jogo, a ordem seria:

1. **massa + inércia de casca**, não esfera sólida;
2. **CCD** para não atravessar mesa/raquete;
3. drag;
4. COR dependente da velocidade;
5. velocidade do ponto de contato;
6. impulso tangencial + spin;
7. Magnus;
8. superfície móvel da raquete;
9. diferentes rubbers;
10. damage/deformação visual.

Os itens 1–8 já entregariam uns **90% da sensação física importante**.

O detalhe mais surpreendente da pesquisa é que a física convincente não exige uma simulação cara de casca fina. A parte difícil está muito mais em modelar corretamente a **troca entre translação e rotação nos impactos** e o **Magnus no voo**.

**Dica:** para o seu projeto, eu escolheria inicialmente a **DHS D40+ 3-Star como preset principal**, porque é uma 40+ comercial moderna, seamed, com dados dinâmicos diretamente medidos em várias velocidades e limite de dano conhecido. Depois criaria Nittaku como segundo preset. Xushaofa/Butterfly/Double Fish entrariam só quando tivermos curvas dinâmicas próprias — assim você evita transformar marcas diferentes em simples “skins” usando física inventada.