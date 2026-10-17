# Prompts de pesquisa (rodadas seguintes)

## Regras extras para colar no início de QUALQUER prompt
Estas regras atacam os erros que apareceram nas rodadas 1–6:

```
REGRAS ADICIONAIS (obrigatórias):
A. Coloque a fonte ao lado de CADA número (autor, ano, tabela/figura). Não agrupe citações no fim do parágrafo.
B. Nunca junte numa mesma faixa valores de fontes ou condições diferentes. Se houver dois valores, escreva os dois, cada um com sua fonte.
C. Não preencha tabelas com valores "típicos" ou de "compilados". Célula sem medição publicada = "não encontrado".
D. Ao transcrever uma fórmula, confira que as unidades fecham e que ela reproduz os casos-limite citados no próprio texto. Se não fechar, diga isso em vez de corrigir por conta própria.
E. Diga explicitamente quais documentos você NÃO conseguiu abrir na íntegra (só leu resumo ou citação de terceiros).
F. Não repita respostas de rodadas anteriores. Responda só aos itens listados abaixo.
G. Não ofereça código.
H. Para cada número, diga o NOME DO DOCUMENTO do acervo de onde ele saiu e se esse documento é fonte original (artigo, norma, regulamento) ou síntese/compilado de terceiros.
```

## Cuidados com o acervo (notebook com ~120 fontes)
- **Retire do acervo as sínteses geradas por IA**, como o "Análise Metrológica e Mecânica de Esferas Esportivas…" e o "Tribologia Esportiva e Dinâmica de Contato Mecânico". A ferramenta passa a citá-las como se fossem fonte primária, e os erros delas voltam a cada rodada (foi o que aconteceu com a fórmula das bolas empilhadas, repetida idêntica duas vezes).
- **Equações em imagem não são lidas.** Em PDFs antigos ou escaneados (como o de Vella et al.), as fórmulas podem estar como figura, e a ferramenta "reconstrói" a fórmula, com erro. Para esses casos, copie a equação à mão do PDF ou mande uma captura de tela para mim.
- "Não encontrado" geralmente quer dizer que **o PDF certo não está no acervo**. Antes de perguntar de novo, vale acrescentar a fonte (o artigo original ou o regulamento).

---

## Parte 6 (corrigida): geometria das bolas e checagem de referências
Os descritores de algumas referências na versão original estavam errados e podiam levar a ferramenta ao artigo errado. Esta versão corrige isso.

```
Atue como um pesquisador em modelagem geométrica e bibliometria científica.
Projeto: modelagem gráfica de bolas esportivas e checagem de fontes para uma simulação física.

CRITÉRIOS OBRIGATÓRIOS:
1. Geometria: formulações paramétricas (x(t), y(t), z(t) ou coordenadas esféricas) e proporções reais, com a fonte de cada uma.
2. Referências: autores completos, título original exato, periódico, ano, volume, número, páginas e DOI. Se não encontrar o DOI, diga "DOI não encontrado".

ITENS:

1. Geometria
- Bola de basquete de 8 gomos: descrição geométrica das linhas pretas (os dois círculos máximos e as duas curvas laterais). Equação ou construção das curvas laterais.
- Costura da bola de tênis e da bola de beisebol: parametrização sobre a esfera e os parâmetros que reproduzem as bolas reais (por exemplo, a forma da Univ. de Pádua x = a cos t + b cos 3t, y = a sen t − b sen 3t, z = 2√(ab) sen 2t; a forma esférica de Paul Bourke com parâmetro A; ou outra publicada). Qual razão b/a ou qual A corresponde a cada bola?
- Bola de golfe: número de covinhas, diâmetro e profundidade típicos em modelos comerciais atuais (ex.: Titleist Pro V1) e o padrão de distribuição.

2. Referências (título exato, volume, páginas, DOI)
- Flores, Machado, Silva, Martins (2011): modelos contínuos de força de contato para materiais macios em dinâmica de multicorpos.
- Haron e Ismail (2012): "Coefficient of restitution of sports balls: a normal drop test", IOP Conf. Ser.
- Georgallas e Landry (2016): "The coefficient of restitution of pressurized balls: a mechanistic model", Can. J. Phys.
- Asai, Seo, Kobayashi, Sakashita (2007): aerodinâmica fundamental da bola de futebol, Sports Engineering.
- Robinson & Robinson (2013), *The motion of an arbitrarily rotating spherical projectile and its application to ball games*, Physica Scripta 88, 018101. P43 já foi sintetizada: Eq. (10) é exponencial em `ω`; ver [síntese P43](../../segunda-pesquisa-bolas/temas-pesquisa/P43.md).
- Lees e Nolan (1998): "The biomechanics of soccer: a review", J. Sports Sci.
- Hunt e Crossley (1975): "Coefficient of restitution interpreted as damping in vibroimpact", J. Appl. Mech.
- Lankarani e Nikravesh (1990): modelo de força de contato com histerese, J. Mech. Des.
- Kuwabara e Kono (1987): "Restitution coefficient in a collision between two spheres", Jpn. J. Appl. Phys.
- Cross (1999): "The bounce of a ball", Am. J. Phys. (quique de várias bolas, não só tênis).
- Cross (2002): "Grip-slip behavior of a bouncing ball", Am. J. Phys.
- Cross (2005): "Bounce of a spinning ball near normal incidence", Am. J. Phys.
- Nathan (2000): "Dynamics of the baseball-bat collision", Am. J. Phys.
- Brody (1986): "The sweet spot of a baseball bat", Am. J. Phys. (é sobre taco de beisebol, não tênis).
- Goff e Carré (2009): "Trajectory analysis of a soccer ball", Am. J. Phys.
- Mehta (1985): "Aerodynamics of sports balls", Annu. Rev. Fluid Mech.
- Keinert, Innmann, Sänger, Stamminger (2015): "Spherical Fibonacci Mapping", ACM Trans. Graph. (é sobre distribuição de pontos na esfera, não costuras).
- Também: Cross (2014) "Impact behavior of hollow balls"; Cross (2017) "Impact of a ping-pong ball"; Allen e Allen, arXiv 2202.03034; Kiratidis e Leinweber (2018); Couturier, Vella e Boudaoud (2022, EPJ Plus); Gomez, Moulton e Vella (2016, Proc. R. Soc. A); Jena et al. (2021, impacto de bola de pingue-pongue); Fuss (2012) e Fuss e Alaways (2012), atrito de bolas; Andersen et al. (2008), chute; Kajiyama (2019), colisão de bolas empilhadas.
```

---

## Parte 7: pendências das rodadas 1 a 6 (dividida em duas)

### 7A: regulamentos, materiais e cascas
```
Atue como um pesquisador técnico em metrologia esportiva e mecânica dos materiais.
Projeto: simulação física de bolas esportivas. Preciso fechar dúvidas específicas de pesquisas anteriores.
(colar aqui as REGRAS ADICIONAIS A–G)

1. ITF, Apêndice I, tabela atual: deformação para a frente e de retorno da bola Tipo 1 (rápida). É 0,56–0,74 cm ou 0,495–0,600 cm? Copie a linha da tabela.
2. USGA/R&A: como é o ensaio de velocidade inicial da bola de golfe (aparelho, velocidade de impacto, tolerância sobre 250 ft/s)? Existe ensaio oficial de restituição da BOLA (não da face do taco)?
3. Beisebol: qual condição vale hoje para o COR da bola, a da regra da MLB (58 mph contra madeira de freixo) ou a da ASTM F1887 (60 mph contra aço)? Edição de cada documento.
4. FIFA, ensaio de quique no gramado sintético: a faixa está em cm (60–100 cm) ou em porcentagem (45–70 %)? Os dois não batem para queda de 2 m.
5. FIFA, ensaio a 5 °C: a bola é recalibrada a 0,80 bar já fria, ou é calibrada a 20 °C e depois resfriada?
6. Softbol (WBSC) e vôlei de praia (FIVB): circunferência e massa oficiais.
7. Pingue-pongue: espessura de parede MEDIDA (micrômetro ou corte) de bolas de plástico atuais e módulo de Young do plástico em ensaio de tração.
8. Tênis: espessura medida da parede de borracha do núcleo e do feltro.
9. Futebol: massa da câmara e da casca separadamente, e espessura e densidade do laminado.
10. Basquete e vôlei: espessura e módulo da casca (qualquer medição).
11. Bola-pula (superball): medição direta de densidade ou de módulo de Young. Estudo de Tamiya (2010) sobre restituição × temperatura: referência completa e dados.
12. Vella, Ajdari, Vaziri, Boudaoud (2012): definição EXATA da pressão adimensional τ (com 4 ou com 2 no denominador) e a fórmula EXATA da rigidez em pequenas indentações k₁(τ). Ela contém arccos/arccosh (ou artanh), ou √(1+τ²)? Copie a equação como está no PDF.
13. Couturier, Vella, Boudaoud (2022): título exato e a fórmula da força para placa plana.
```

### 7B: contato, aerodinâmica, atrito e implementos
```
Atue como um pesquisador em física do esporte (impacto, aerodinâmica e tribologia).
Projeto: simulação física de bolas esportivas. Preciso fechar dúvidas específicas de pesquisas anteriores.
(colar aqui as REGRAS ADICIONAIS A–G)

1. Georgallas e Landry (2016): copie exatamente a equação final do modelo e explique o que é cada coluna da tabela de parâmetros (em especial a coluna chamada "B·G").
2. Allen e Allen (arXiv 2202.03034): qual bola de basquete (marca e modelo), qual superfície de impacto, e se o coeficiente foi medido por altura ou por tempo entre quiques? Os dados de temperatura são de bola de tênis?
3. Pingue-pongue: coeficiente de restituição medido entre 3 e 5 m/s em bloco de aço (abaixo do limiar de flambagem).
4. Vôlei e futebol com pressão muito baixa (perto de zero): tempo de contato e coeficiente de restituição medidos.
5. Kiratidis e Leinweber (2018): valores de v_min e v_max de cada bola (Tango 12, Teamgeist, Jabulani, Brazuca) e a tabela de C_L. Com S = 0,31, C_L é 0,33 ou 0,44?
6. Perda de spin no voo, valor MEDIDO, para tênis e pingue-pongue (tempo característico, ou % por segundo, ou % por metro, com a velocidade do ensaio).
7. C_d de bolas de basquete e de vôlei medido em túnel de vento entre 3 e 20 m/s.
8. Coeficiente de atrito bola–superfície com artigo de medição (não compilado), principalmente bola-pula sobre madeira: 0,52 ou 0,8–1,0?
9. Kajiyama (2019), colisão oblíqua de bolas empilhadas: o coeficiente da fórmula é 2(1+e) ou 4(1+e)?
10. Raquete de pingue-pongue: momentos de inércia com o eixo de cada um claramente definido.
11. EN 14904: valor exato exigido para o comportamento vertical da bola e o método de ensaio (altura relativa ao concreto).
```
