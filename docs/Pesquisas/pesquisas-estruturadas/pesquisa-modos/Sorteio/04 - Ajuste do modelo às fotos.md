# Ajuste do modelo às fotos · F6b

## Estado

**Parcial.** O modelo foi revisto a partir das referências, mas as câmeras das fotos ainda não foram reconstruídas e não há erro de sobreposição medido. O critério de até 3% do diâmetro do aro em quatro fotos continua **não verificado**. O esboço do mantenedor complementa as fotos, sem ser uma medida oficial.

## Perfil abaulado e borda de coleta — referências 36–38 (estado atual)

O perfil frontal em `assets/sorteio/globo_stresa.json` e `src/physics/kinematic.rs` foi atualizado de dois segmentos lineares (que produziam vinco angular e rampa cônica reta) para uma curva suave $C^1$ em formato de taça deitada: raio interno de 345 mm na transição traseira, junção/divisão das duas partes do globo recuada para $z = -58\text{ mm}$ (com dois anéis metálicos colados um no outro e colunas de apoio abaixo, deixando a metade frontal maior que a traseira e atrás das saídas dos tubos), bojo de maior diâmetro com raio de 352 mm em $z = 52\text{ mm}$ (onde se posicionam os 10 tubos superiores em $z = 49\text{ mm}$ e o furo inferior de saída em $z = 52\text{ mm}$) e curva contínua até 312 mm na boca ($z = 270\text{ mm}$). No Blender (`ferramentas/blender/globo_stresa.py`), a câmara é gerada como superfície de revolução única com 84 anéis axiais suaves, eliminando vincos e emendas poligonais.

As 4 hélices traseiras cruzam por cima da divisão ($z = -58\text{ mm}$) e sobram além dela até $z = +20\text{ mm}$ (com arredondamento), enquanto as 3 pás das hastes dianteiras operam entre $z = 87\text{ mm}$ e $z = 203\text{ mm}$, deixando um vão axial livre de $\sim 67\text{ mm}$ sobre a entrada superior dos tubos ($z = 49\text{ mm}$) e o furo inferior de saída ($z = 52\text{ mm}$) onde nenhuma pá passa por cima ou por baixo. No modelo 3D, as pás dianteiras e suas abas de $10^\circ$ formam malha única moldada à curvatura da taça e conectam-se às pontas das hastes por uma sapata baixa ($3{,}8\text{ mm}$) chanfrada em rampa nos quatro lados para que as bolas deslizem sem prender; as 4 hélices traseiras encaixam-se por luvas no cubo tronco-cônico interno; e os 10 tubos superiores e o bocal inferior contornam a superfície 3D do globo com buchas moldadas. O mecanismo basculante ("poltrona/cadeira" com mola) ficou separado para a etapa seguinte a pedido do mantenedor.

As hastes chegam a raio 346 mm. Cada pá dianteira tem duas faces que acompanham os declives e uma linha-base 4 mm para dentro da parede; a espessura de 4 mm deixa cerca de 2 mm na borda idealizada, aumentando no meio da corda. O teste verifica margem superior a 1 mm e inferior a 15 mm sob a placa nos pontos amostrados, sem atravessar o acrílico. Isso não mede toda a superfície visual continuamente. As abas se prendem às extremidades dessas faces; a torção traseira permanece em 5 graus. Os números das passagens abaixo são históricos e não substituem este perfil.

Validação: 186 testes aprovados, zero falhas, 3 ignorados. Inclui bola solta perto da frente escoando por gravidade com rotores sem contato, normais dirigidas à saída, folgas, carga, captura e mistura. Tipos, lint e build aprovados pelo Mentor; release e GLB atualizados, captura do Bevy inspecionada. Sorteio completo com semente 2026: seis bolas distintas na bandeja, zero escapes e zero capturas vazias/múltiplas. 55,25 s simulados em 36,19 s decorridos (razão 0,655, meta 0,50): desempenho continua pendente. A aprovação visual do mantenedor e a comparação dimensional quantitativa continuam abertas.

## Base e hipóteses

- A [página da Stresa](https://www.ryo-catteau.com/pt/stresa.htm) informa uma esfera nominal de 700 mm, sem esclarecer se o diâmetro é interno ou externo.
- O arquivo `02 - Geometria da Stresa medida em fotos.md` documenta as estimativas anteriores, o tamanho dos arquivos, as variantes e os limites das vistas.
- O esboço `fotos/24-esboco-pa-do-mantenedor.png` sugere uma abertura das abas. Seus contornos projetados indicam cerca de 8,8° e 10,6°; o protótipo adota 10° nas duas abas como hipótese ajustável, não como medição tridimensional.
- O perfil cotado `06 - Perfil estimado da pa na haste.svg` usa os 120 mm da placa e 30 mm das abas configurados no modelo. Tais dimensões são provisórias.
- `assets/sorteio/globo_stresa.json` fornece as dimensões à física e ao gerador Blender. A mesma inclinação e posição das abas são usadas nas duas representações. A abertura do modelo pode ser revista quando houver vistas ou medidas melhores.
- Na captura `fotos/28-correcao-orientacao-pa-mantenedor.png`, o mantenedor indicou a direção pretendida para a pá. A tentativa anterior girou a placa em torno do eixo do globo e alterou o ponto de fixação; o mantenedor rejeitou o resultado e pediu que fosse desfeito. Na passagem seguinte, o conjunto foi girado em torno do eixo radial pela ponta da haste, preservando a fixação e levando o comprimento à tangente do movimento. A mesma transformação é aplicada no Blender e nos contatos; a confirmação de equivalência com a intenção do mantenedor ainda depende de sua avaliação visual.

## O que falta para comparar quantitativamente

Selecionar imagens de uma mesma variante e identificar em cada uma a borda do aro, a silhueta, marcos das hastes e das pás, com coordenadas e margem de erro. Reconstruir a câmera e comparar pontos de controle independentes dos usados no ajuste. Fotos da versão branca e da Caixa não podem ser tratadas como exemplares dimensionalmente idênticos sem verificação. Registrar câmeras, parâmetros, resíduos e limites em `telemetry/ajuste_fotos.json` somente depois de fazer essas medições.

## Mecanismo de saída

As imagens mostram a sequência externa de uma bola sob o globo e no canal; as superfícies internas responsáveis pelo isolamento de uma bola não são identificáveis. A gaveta e o sensor permanecem hipótese funcional, discutida em `01 - Globo Stresa, mistura e captura.md`. As marcações originais do mantenedor estão na ficha 03, mas a precisão da parte fracionária dos tempos ainda precisa ser esclarecida antes de recalcular intervalos.

## Passagem visual com comparação direta

Aro: removido o aumento de raio que só existia no gerador; abertura estimada de 630 mm, espessura axial de 12 mm. Colunas verticais sob a flange, largura estimada de 28 mm. Pedestal de 800 mm de largura. Esses ajustes são estimativas de modelagem, não dimensões oficiais. Os materiais transparentes tiveram a opacidade reduzida e os tubos ganharam bordas e fixadores. Tampas de cilindros agora têm normais planas, eliminando o falso aspecto de domo.

Foi produzida captura real do Bevy e render isolado da pá. A foto 10 confirma colunas verticais, motor cilíndrico e peças transparentes, mas pertence à variante branca: não basta para validar dimensões da Caixa. A curva das pás traseiras e os detalhes internos da captura continuam aproximados.

A rotação da pá revelou uma obstrução transitória na carga: o controle aguardava tubos vazios antes de ligar os rotores. A partida passou a respeitar o atraso configurado de 1,8 s independentemente de uma bola apoiada na pá parada. O teste existente de esvaziamento detectou a regressão antes dessa correção.

## Quatro pás traseiras e cubo — referências 29–33

As hastes e pás das pontas foram aprovadas pelo mantenedor e preservadas. As pás traseiras passaram de caixas visuais separadas para cascas contínuas, de raiz estreita e largura variável, acompanhando a calota até 72 graus. Os contatos são aproximações em trechos de 8 graus. A inclinação inicial de 55 graus reprovou o mínimo de bolas acima do centro (14%); com 40 graus a suíte completa passou, mantendo a exigência de mistura. O cubo visual foi interpretado como tronco de cone, seguindo o perfil lateral trapezoidal do esboço, sem deslocar a saída das hastes. O contato central continua arredondado e não representa exatamente esse cone.

Foram renderizadas vistas ortográficas frontal e lateral com opacidade aumentada apenas no diagnóstico, para permitir ler o contorno. O GLB mantém as pás transparentes. O benchmark anterior não mede esta geometria; desempenho precisa de nova medição release.

Medição posterior com o novo release: seis bolas na bandeja, nenhuma fora/repetida, zero capturas vazias/múltiplas; razão de tempo decorrido 0,612, acima da meta 0,50. Resultado funcional não confirma fidelidade dimensional nem resolve a aproximação do contato central.

## Correção de folga — referências 34 e 35

A folga anterior de dezenas de milímetros sob a pá foi rejeitada pelo mantenedor. As pontas das hastes passam a raio 337 mm (antes 275 mm), z 195 mm (antes 135 mm). A placa de 120 mm é orientada como corda da seção circular: duas pontas no mesmo raio, evitando que a ponta tangencial atravesse a casca. Folga geométrica nominal sob a placa cerca de 6 a 11,4 mm, menor que a bola de 50 mm; borda dianteira próxima da janela. Não são medidas do fabricante.

O parâmetro de torção traseira passa a ter referência explícita: 5 graus em relação à face meridional, quase frontal; no código anterior 40 graus eram medidos a partir da orientação de aresta. Não é uma redução numérica na mesma convenção. A linha-base acompanha a calota com recuo nominal de 10 mm; a folga real da superfície deve ser conferida considerando largura e torção, pois não é igual ao recuo da linha-base. Aproximações dos contatos e ajuste do ciclo precisam de validação nesta geometria.

Validação final desta passagem: 183 testes aprovados, 3 ignorados e uma falha preservada, globo_60_bolas_contidas_e_energia_em_patamar: 14,63% acima do centro, mínimo 15%. Geometria, carga, captura isolada e sorteio completo passaram. Lint aprovado; build de desenvolvimento e release gerados. Benchmark com carga real: seis bolas distintas na bandeja, nenhuma fora, nenhuma captura vazia/múltipla, 55,0 s simulados em 35,34 s decorridos (0,643; acima do orçamento 0,50). A estatística de mistura do ciclo completo foi 16%, cenário diferente do teste com bolas inicialmente na câmara. Não houve ajuste artificial do limiar nem mudança adicional da orientação para aprovar a suíte. Captura da geometria no aplicativo inspecionada. Tarefa segue aberta; desempenho, critério de mistura e validação humana permanecem pendentes.
