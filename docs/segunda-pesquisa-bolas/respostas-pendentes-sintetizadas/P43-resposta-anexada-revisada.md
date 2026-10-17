# P43 — Auditoria do relatório e da resposta do NotebookLM

Data da revisão: 2026-10-16  
Arquivos conferidos: [relatório](../relatorios-6-pesquisas/relatorio-pesquisas-pendentes/relatorio-p43.md) e [resposta](resposta-p43.md).  
Escopo: esta avaliação usa os dois arquivos atuais do repositório. O texto colado na conversa veio de outra fonte e não foi usado como resposta do NotebookLM.

**Situação: parcialmente respondida, mas não pronta para entrar como dado confirmado.** A equação exponencial atribuída à Eq. (10) é plausível e compatível com literatura posterior; a comparação com Sawicki está errada, e o relatório acrescenta domínio de validade e explicações físicas sem apoio identificável no artigo original.

## O que os arquivos acertam

- Identificam o artigo de Garry e Ian Robinson, *The motion of an arbitrarily rotating spherical projectile and its application to ball games*, *Physica Scripta* 88 (2013), 018101, DOI [10.1088/0031-8949/88/01/018101](https://doi.org/10.1088/0031-8949/88/01/018101).
- O artigo assume a força de sustentação na direção de \(\vec\omega\times\vec V\), proporcional a \(V^2\sin\theta\). A prévia editorial também diz que \(C_L\) é função de \(\omega\) e possivelmente de \(\vec V\); não autoriza dizer que depende exclusivamente de \(\omega\).
- A Fig. 5 associa a curva contínua à Eq. (10) e a linha tracejada à aproximação linear em baixa rotação. A figura reúne médias de Davies para bolas de golfe a 105 ft/s, dados de golfe não publicados reproduzidos por Daish e médias de Briggs para beisebol a 1200 e 1800 rpm, com velocidades de túnel de 75–150 ft/s.
- A resposta transcreve \(C_L(\omega)=0{,}319[1-\exp(-2{,}48\times10^{-3}\omega)]\). Os cálculos derivados estão corretos: \(1/(2{,}48\times10^{-3})\approx403{,}23\,\mathrm{rad/s}\) e a inclinação inicial é aproximadamente \(7{,}91\times10^{-4}\) por rad/s.

**Limite da conferência:** a prévia editorial acessível confirma que a curva contínua da Fig. 5 representa a Eq. (10), que a linha tracejada é a aproximação linear para baixa rotação e que dados de Davies, Daish e Briggs compõem a figura. A prévia não expõe a forma matemática nem os coeficientes numéricos no texto extraído. A equação exponencial com esses coeficientes aparece em literatura posterior que a atribui a Robinson. Portanto, mantenho a fórmula numérica como **corroborada por fonte secundária, ainda sem transcrição direta conferida no artigo integral**. O relatório aponta página 6; não consegui confirmar visualmente essa página na cópia integral. A localização segura por enquanto é “Eq. (10), Fig. 5”; registrar “p. 6” somente após checagem do PDF original.

As marcações internas `[cite: N]` do relatório não bastam para validar cada afirmação: é necessário ligar cada alegação à passagem da fonte indicada. Algumas fontes da lista são secundárias ou institucionais, e várias afirmações fortes aparecem sem trecho ou página identificável.

## Erros e afirmações sem suporte

| Alegação no relatório/resposta do NotebookLM | Avaliação |
|---|---|
| Sawicki et al. usam \(C_L=S/(1+2S)\), com saturação em 0,5. | **Atribuição incorreta.** Sawicki, Hubbard & Stronge (2003), Eq. (29), p. 1156, usam um ajuste bilinear: \(C_L=1{,}5S\) para \(S\le0{,}1\); \(C_L=0{,}09+0{,}6S\) para \(S>0{,}1\). O segundo ramo não satura. Os autores dizem que o ajuste reúne dados de Watts–Ferrer, Alaways–Hubbard e dados não publicados de Sikorsky–Lightfoot. |
| Watts–Ferrer mostram crescimento inicialmente linear e depois inflexão/sublinear ou saturação. | **Não demonstrado.** Nathan (2008) resume os dados de Watts–Ferrer como aproximadamente compatíveis com \(C_L\approx S\), para \(0{,}4\le S\le1{,}0\) e velocidades até cerca de 37 mph. Isso é um resumo aproximado de dados, não prova de uma curva saturante nem de uma equação exata escrita por Watts–Ferrer. |
| Robinson estabelece que \(C_L\) depende exclusivamente de \(\omega\), com dependência de \(V\) insignificante em velocidades esportivas. | **Generalização excessiva.** O texto da prévia diz “\(\omega\) e possivelmente \(\vec V\)”. A Fig. 5 combina medições de condições específicas; ela não demonstra independência universal de velocidade, Reynolds, bola ou superfície. |
| Domínio de validade: \(\omega=100–450\,\mathrm{rad/s}\), \(V=25–50\,\mathrm{m/s}\), \(Re=3\times10^3–10^5\), \(S\le0{,}5\), aplicável a bolas lisas, de golfe, críquete, beisebol e tênis. | **Não sustentado como domínio publicado por Robinson.** O próprio conjunto da Fig. 5 deve ser descrito pelas condições de cada estudo, não convertido em um intervalo universal. Há ainda inconsistência numérica: para uma bola de beisebol de diâmetro 0,0732 m, \(V=25–50\,\mathrm{m/s}\) e \(\nu\approx1{,}5\times10^{-5}\,\mathrm{m^2/s}\), \(Re=VD/\nu\approx1{,}22–2{,}44\times10^5\), fora do intervalo declarado. Para \(R=0{,}0366\,\mathrm m\), \(\omega=450\,\mathrm{rad/s}\) e \(V=25\,\mathrm{m/s}\), \(S=\omega R/V\approx0{,}66\), acima do limite alegado de 0,5. |
| A saturação decorre de a separação da camada limite atingir o ponto de estagnação e impor um teto à circulação. | **Mecanismo não atribuído ao artigo.** O relatório apresenta essa explicação física como se fosse a fundamentação dos autores, mas as citações listadas não localizam esse argumento no artigo de Robinson. A curva empírica não basta para provar esse mecanismo. |
| O decaimento de spin \(\omega(t)=\omega_0e^{-t/\tau}\), \(C_D\approx0{,}45\), a precisão do modelo e seu uso universal fazem parte da validação de Eq. (10). | **Mistura de assuntos e extrapolação.** \(C_D\approx0{,}45\) refere-se à hipótese de arrasto para esfera lisa em faixa própria de Reynolds; não valida a curva de sustentação. O decaimento de spin é assunto separado (P45), e o símbolo \(\omega_0\) da curva de saturação não deve ser confundido com spin inicial. Remover também as conclusões sobre “alta precisão”, rajadas e aplicação universal, que não são demonstradas pela Fig. 5. |

## Comparação correta, sem misturar modelos

| Trabalho | O que a fonte sustenta | Limite |
|---|---|---|
| **Robinson & Robinson (2013)** | Eq. (10) representada pela curva contínua da Fig. 5; a resposta NotebookLM transcreve a forma exponencial em \(\omega\). A figura compara dados anteriores de golfe e beisebol. | Não declarar domínio universal em \(S\), Reynolds, velocidades e modalidades; a dependência explícita pode incluir \(V\). Coeficientes e página ainda requerem conferência direta do artigo integral. |
| **Watts–Ferrer (1987)** | Medição de força lateral em beisebol girando em túnel de vento. Nathan resume os dados em faixa limitada como aproximadamente \(C_L\approx S\). | Não chamar esse resumo de lei exata saturante; não atribuir a eles \(S/(1+2S)\) sem localizar a fórmula no artigo original. |
| **Sawicki, Hubbard & Stronge (2003)** | Eq. (29), p. 1156: ajuste bilinear acima transcrito, baseado em dados de vários estudos. | Específico ao modelo de voo de beisebol e às fontes reunidas; não é uma lei saturante, nem universal para outras bolas. |
| **\(S/(1+2S)\)** | É uma função racional que tende matematicamente a 0,5 quando \(S\to\infty\). | A atribuição a Sawicki é falsa; nesta conferência não foi localizada fonte primária que confirme sua autoria por Watts–Ferrer ou Robinson. Manter como fórmula de autoria **não confirmada**. |

## O que fazer com P43

1. Manter os dois arquivos do NotebookLM como registros brutos, sem copiar o domínio de validade ou as explicações especulativas para as tabelas confirmadas.
2. Refazer a resposta selecionando os textos primários de Robinson & Robinson, Watts–Ferrer e Sawicki. Pedir transcrição literal da Eq. (10), página impressa, condições e origem de cada ponto; separar dado medido, ajuste e hipótese.
3. Corrigir a comparação com Sawicki usando a Eq. (29) bilinear. Tratar Watts–Ferrer pela descrição experimental e pelo resumo delimitado de Nathan; não preencher a fórmula racional por inferência.
4. Até conferir o PDF integral de Robinson, registrar a localização como “Eq. (10), Fig. 5” e deixar a página impressa pendente.

## Fontes usadas na auditoria

- Robinson & Robinson (2013), [DOI e prévia editorial](https://doi.org/10.1088/0031-8949/88/01/018101) e [prévia editorial com Fig. 5](https://www.researchgate.net/publication/258303995_The_motion_of_an_arbitrarily_rotating_spherical_projectile_and_its_application_to_ball_games).
- Chudinov, Eltyshev & Barykin (2025), [artigo posterior que reproduz a expressão numérica e a atribui a Robinson](https://arxiv.org/pdf/2409.15110). Corroboração secundária, não substitui o original.
- Watts & Ferrer (1987), [DOI 10.1119/1.14969](https://doi.org/10.1119/1.14969); Nathan (2008), [artigo do autor em PDF](https://baseball.physics.illinois.edu/AJPFeb08.pdf), resumo dos dados de Watts–Ferrer na p. 120.
- Sawicki, Hubbard & Stronge (2003), [PDF do artigo](https://baseball.physics.illinois.edu/AJP-Nov03.pdf), Eq. (29), p. 1156.
- Jensen (2014), comentário sobre a dependência dimensional em Reynolds/velocidade, [DOI 10.1088/0031-8949/89/6/067001](https://doi.org/10.1088/0031-8949/89/6/067001), e resposta dos Robinson, [DOI 10.1088/0031-8949/89/6/067002](https://doi.org/10.1088/0031-8949/89/6/067002).
