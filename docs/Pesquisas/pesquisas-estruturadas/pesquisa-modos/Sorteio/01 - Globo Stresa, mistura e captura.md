# Globo Stresa, mistura e captura

## Continuação F6b · evidências da captura

Nos quadros locais `fotos/23-video-virada-2025-captura-a-cada-0-15-s.png`, a bola amarela aparece abaixo do globo entre os quadros rotulados 301.450 e 302.200 e desce nos seguintes; no quadro 302.500 já não está visível na mesma região. A montagem `fotos/21-video-virada-2025-fase-lenta-bola-no-bloco.png` mostra outra bola no bloco e, depois, mais abaixo. Estes rótulos pertencem ao vídeo dessa montagem; não são automaticamente equivalentes às anotações do mantenedor sobre a Happy 8.

**Limite:** essas vistas mostram a trajetória externa, mas não revelam com clareza as superfícies internas nem demonstram qual peça isola a segunda bola. A gaveta com bolso e comporta que o código atual emprega é uma hipótese funcional, não uma descrição comprovada do mecanismo real. A identificação de S5 como respondida no roteiro é válida apenas para a sequência externa; o mecanismo interno permanece parcial.

**Patente:** na descrição da variante da figura 4, a [US6145836A](https://patents.google.com/patent/US6145836A/en) menciona um recorte ligado a um tubo de saída ou a um alçapão por gravidade. Ela não demonstra que a máquina observada use essa variante nem detalha uma gaveta ou uma trava que isole exatamente uma bola. Sua descrição, portanto, sustenta alternativas de extração, não a geometria interna escolhida para o protótipo.

**Hipótese funcional do protótipo, em corte:** (1) com o furo bloqueado, a mistura mantém as bolas na câmara; (2) uma gaveta desloca um bolso sob o furo para receber uma bola; (3) a detecção da bola comanda o fechamento, isolando a câmara da passagem; (4) o bolso retorna sobre o canal e a bola desce até uma comporta de exibição; (5) a comporta libera a bola para as rampas, independentemente da mistura seguinte. O bolso, a gaveta e os sensores são decisões de simulação, não partes observadas com certeza. O fechamento tem velocidade finita: a contenção de uma segunda bola não decorre simplesmente do comando, precisa ser comprovada nos testes de geometria e contato em diferentes condições.

**Verificação necessária:** o mantenedor esclareceu que as marcações da ficha 03 foram lidas no editor sobre um recorte não exportado, com segundos e fração de segundo; os tempos são úteis para durações, não para localizar posições no vídeo original. Confirmar a precisão da fração antes de recalcular os intervalos: os números anteriormente anotados na ficha não conferem com as interpretações em milissegundos ou centésimos. Comparar abertura, desaceleração, chegada ao suporte, fechamento e início de rolagem antes de calibrar o ciclo. A observação de um só sorteio não demonstra a garantia física de uma bola por ciclo; testar diferentes posições de contato no modelo.

Arquivo do modo Sorteio no modelo de pesquisa por modo (`01 - Modelo de pesquisa por modo de jogo.md`). Responde às perguntas S1 a S7 de `00 - Roteiro de pesquisa do modo Sorteio.md`.

## Identificação e estado

- **Tarefa:** `TASK-RF-026` (F3 do épico `TASK-RF-023`), levantamento feito em 15/11/2026.
- **Estado:** pronto para fundamentar a F4 e o plano da F6, com as lacunas da seção 7.
- **Correção de 16/11/2026:** a estrutura das peças de mistura foi revista com o mantenedor e com dez fotos, em `02 - Geometria da Stresa medida em fotos.md`:
  - o cubo com as 3 hastes vem de trás, e não fica na frente;
  - as 4 pás transparentes ficam na calota de trás, que gira.
  
  As linhas marcadas abaixo valem com essa correção.
- **Globo de referência:** a Stresa da Ryo-Catteau, escolhida na resposta à pergunta P3 do épico.
- **A Caixa:** o mantenedor informou que a Caixa usa essa máquina nas loterias federais. As máquinas das transmissões oficiais da Caixa têm o mesmo desenho das fotos da Stresa no site do fabricante (§3). Nenhum documento da Caixa encontrado nomeia o modelo.

Situações usadas: **patente**, **fabricante**, **observado em vídeo** (com o método), **observado em foto**, **derivado**, **hipótese** e **desconhecido**. Fontes numeradas no fim.

## 1. Objetivo e sequência de controle

O modo demonstra a física de um sorteio por globo mecânico. Ninguém controla as bolas. A sequência observada nas transmissões da Caixa [6] [7] [8] é esta:
1. **Carga:** as bolas entram pelos tubos verticais no alto da máquina e caem na esfera.
2. **Mistura:** as barras internas giram e golpeiam as bolas que estão no fundo, jogando-as para cima.
3. **Captura:** uma bola sai pelo fundo da esfera, desce por um tubo vertical transparente, passa por uma comporta e para numa rampa de exibição na frente da máquina.
4. **Repetição:** a mistura continua e a captura se repete até completar o sorteio (seis dezenas na Mega-Sena).
5. **Esvaziamento:** depois do sorteio, o operador abre uma comporta transparente no fundo e esvazia a esfera [9].

Na transmissão de 15/11/2026 (concurso 3.086 da Mega-Sena) [6], a primeira dezena aparece por volta de 13 min 10 s e a sexta por volta de 13 min 55 s. Isso dá de 7 a 9 s entre capturas. **Observado em vídeo** (tempos lidos nos quadros da transmissão, com resolução de cerca de 5 s).

## 2. Corpos, objetos e apoio

| Corpo | O que se sabe | Situação | Fonte |
|---|---|---|---|
| Esfera | 700 mm de diâmetro | fabricante | [2] |
| Esfera | transparente, parada; só as peças de mistura giram | patente (a esfera não gira na descrição) e observado em foto e vídeo | [1] [2] [6] |
| Esfera | montada em pé, com o eixo das peças de mistura horizontal (de frente para trás) e um aro frontal aparafusado | observado em foto e vídeo | [2] [6] [7] |
| Material da esfera | não informado para a Stresa; a Myosotis, da mesma linha e com esfera de 700 mm, é de "plexiglass" (acrílico, PMMA) | fabricante (para a Myosotis); hipótese para a Stresa | [3] |
| Espessura da parede | desconhecida | desconhecido | — |
| Peças de mistura | duas peças concêntricas que giram em sentidos opostos e em velocidades que podem ser diferentes, cada uma com barras radiais salientes; o exemplo da patente tem três barras na peça central e oito no anel | patente | [1] |
| Peças de mistura na máquina | na frente, um cubo central com três barras largas; atrás, um segundo conjunto de barras mais finas no mesmo eixo, acionado por trás da esfera. *Corrigido em 16/11/2026 (arquivo 02): o cubo, com 3 hastes finas inclinadas, vem de um eixo por trás; a calota de trás gira no sentido oposto, com 4 pás transparentes* | observado em foto e vídeo; correção do mantenedor | [2] [6] |
| Material das peças | "advantageously made of transparent material" | patente | [1] |
| Dimensões das barras e do cubo | o cubo tem cerca de um terço do diâmetro da esfera; as barras vão do cubo até perto da parede | observado em vídeo (proporção nos quadros); medidas exatas desconhecidas | [6] |
| Capacidade | até 100 bolas | fabricante | [2] |
| Bolas usadas aqui | 60 bolas de 66 g e 50 mm (Caixa) | decisão de projeto; dados no dossiê da bola | `pesquisa-bolas/bola-de-sorteio/` |
| Bolas de 50 mm na Stresa | não declarado; a tabela de bolas da Ryo-Catteau marca 50 mm como "Multi" | desconhecido; a Caixa usa bolas de 50 mm nessas máquinas | [6] e dossiê da bola, arquivo 1, §2 |
| Tubos de entrada | dez tubos verticais no alto da máquina (2026); uma grade de tubos com as 60 bolas no vídeo de 2017 | observado em vídeo | [6] [8] |
| Captura | saída no fundo da esfera, tubo vertical transparente com comporta e rampa de exibição na frente | observado em vídeo; a patente prevê saída por recorte com tubo ou por alçapão por gravidade | [1] [8] |
| Base | estrutura transparente com motores e mecanismo de captura; eletrônica na base ou em gabinete remoto | fabricante e observado em foto | [2] |

**Desenho de 1999.** O vídeo promocional da Ryo-Catteau [4] mostra uma Stresa anterior, com estrutura dourada e o mesmo conceito: esfera em pé, cubo com barras e tubos no alto. O desenho atual é o das fotos do site [2] e das transmissões da Caixa.

**Detalhes das imagens do site oficial enviadas pelo mantenedor (15/11/2026)** [2], todos **observados em foto**:
- **Frente:** um cubo central cinza, com recortes na borda, carrega as três barras largas. *Corrigido em 16/11/2026: o cubo fica perto do centro, num eixo vindo de trás, e só parece estar na frente nas fotos frontais (arquivo 02).*
- **Atrás:** o segundo conjunto tem várias barras finas radiais, perto de oito nas fotos da versão branca, e placas transparentes curvas perto da parede, que aparecem borradas em movimento. O número exato de barras finas continua sem contagem segura. *Corrigido em 16/11/2026: o mantenedor contou 4 pás transparentes na calota de trás, que gira (arquivo 02).*
- **Suporte do cubo:** numa versão com aro cinza, o cubo é sustentado por dois braços curvos que sobem do fundo da esfera.
- **Lateral:** de lado, a esfera é presa ao aro frontal e ligada por trás a uma caixa de acionamento com correia.
- **Tubos de entrada:** cinco ou dez tubos verticais no alto, conforme a versão.
- **Captura:** um bloco transparente sob a esfera recebe a bola e a solta num canal curvo transparente, que a leva a uma bandeja de exibição alongada. Há versões com uma e com duas bandejas.
- **Pés:** a esfera se apoia em duas colunas cinza com pés em "V".

## 3. Evidência e dados

| Fonte | Tipo | O que mostra | Limite |
|---|---|---|---|
| US6145836A / EP0917111B1, Ryo-Catteau, prioridade de 17/11/1997 [1] | patente | mecanismo de duas peças concêntricas com barras, girando em sentidos opostos; saída por recorte com tubo ou por alçapão por gravidade | sem medidas, rotações nem tempos |
| Página da Stresa [2] | fabricante | esfera de 700 mm, "double reverse rotation mixing system", até 100 bolas; fotos em alta resolução | sem material, rotações nem dimensões |
| Página da Myosotis [3] | fabricante | esfera de 700 mm de "plexiglass", bandejas de rotação reversa, extração por baixo | é outro modelo da linha |
| Página da Ipomée [10] | fabricante | o mesmo sistema patenteado "by trays at the base"; extração por tubo que sobe | é outro modelo |
| Vídeo promocional da Ryo-Catteau, 1999 [4] | vídeo do fabricante | a Stresa e a Myosotis girando; as bandejas transparentes | baixa resolução (384 × 288) |
| Transmissão oficial da Caixa, 15/11/2026 [6] | vídeo, 1080p a 30 quadros/s | close da esfera da Mega-Sena misturando; fileira de máquinas iguais; captura e rampa | rotação das barras de trás borrada |
| Mega da Virada 2022, transmissão oficial [7] | vídeo, 1080p | close mais aberto, com escala humana ao lado da máquina | — |
| "Sorteio mega sena em camera lenta", 2017 [8] | vídeo de terceiros, câmera lenta, 1080p | tubo de captura, comporta, rampa e grade de tubos de entrada | fator de câmera lenta desconhecido |
| Vídeo de terceiros sobre os equipamentos da Caixa [9] | vídeo de terceiros | comporta de esvaziamento sob a esfera, maleta das bolas | sem medidas |

## 4. Contatos e técnicas avaliadas

| Contato | Situação | Onde está a física |
|---|---|---|
| Bola–bola | lei de contato da Pesquisa 12 (Hertz com grandezas do par, mola tangencial, rolamento e pivô) | `pesquisa-fisica-geral/Pesquisa 12. Contato entre bolas/` |
| Bola–barra | barras rígidas que se movem (corpos cinemáticos girando em torno de um eixo horizontal); a bola recebe o golpe na velocidade da barra no ponto de contato | técnica nova para o motor (F6): hoje ele só move corpos no plano do piso |
| Bola–parede | parede curva, parada e transparente (provavelmente acrílico); a bola de borracha concentra quase toda a deformação, porque o acrílico é cerca de mil vezes mais rígido | restituição: dossiê da bola; atrito: sem medição (borracha contra vidro liso dá 0,90 a 1,40 cinético, dossiê da bola, arquivo 2, §3) |
| Bola–saída, tubo e comporta | a bola cai pela saída do fundo e é guiada por um tubo até a rampa | geometria e tempo da comporta desconhecidos (F6) |

**Regime das bolas (S4).** Sessenta bolas de 65,45 cm³ ocupam 3,93 L. A esfera de 700 mm tem 179,6 L, então a fração de sólido é de 2,2%. Com empacotamento aleatório de cerca de 0,6, a camada de bolas no fundo ocupa uns 6,5 L. Numa calota esférica de raio 0,35 m, isso dá uma camada de cerca de 8 cm, perto de 1,6 diâmetro de bola: V = π · h² · (3R − h) / 3 = 0,0065 m³ dá h ≈ 0,08 m. **Derivado.** Os quadros confirmam a camada rasa no fundo, com algumas bolas voando [6] [7].

**Por que a teoria do tambor rotativo serve só em parte.** Os regimes de tambor rotativo vão do deslizamento à centrifugação, mapeados pelo número de Froude e pelo grau de enchimento [5]. O mesmo trabalho registra que barras de elevação mudam o regime. Na Stresa, porém, a parede não gira: quem levanta as bolas são as barras. O regime se parece mais com um misturador de pás golpeando uma camada rasa do que com um tambor. Por isso, a rotação não é escolhida pelo diagrama de regimes; é calibrada pela distribuição de alturas das bolas observada em vídeo (§6).

**Velocidades de impacto (S4).**
- **Altura máxima:** nos quadros de 15/11/2026 [6], há bolas no alto da esfera. O centro de uma bola pode subir no máximo 0,65 m acima do fundo (700 mm menos um diâmetro de bola). A queda dessa altura chega a √(2 · 9,81 · 0,65) = 3,57 m/s. **Derivado de observação.**
- **Altura típica:** a maioria das bolas fica de 0,1 a 0,3 m acima do fundo, o que dá impactos de 1,4 a 2,4 m/s. **Observado em vídeo** (leitura visual dos quadros, sem contagem estatística).
- **Golpe da barra:** soma a velocidade da ponta da barra à da bola que cai. Com a ponta a uns 2 m/s (abaixo), o pior caso fica perto de 5,6 m/s.
- **Bola contra bola:** a maior velocidade relativa é de cerca de 7 m/s, com duas bolas a 3,6 m/s em sentidos opostos, e é rara.
- **Conclusão:** a hipótese de 0 a 6 m/s do dossiê da bola cobre o globo. A parte que mais pesa é de 0 a 3,6 m/s.

**Parede (S6).** Espessura e apoio desconhecidos. A esfera é presa pelo aro frontal e pelo eixo de trás [2]. O risco da parede fina registrado no dossiê da bola (teoria de Zener) continua aberto: a restituição contra a parede pode ser menor que contra plano rígido. Contraponto: uma placa de policarbonato de 1,5 cm bem apoiada deixa uma bola de borracha quicar com restituição perto de 1 (dossiê da bola, arquivo 2, §1). Fica para a F5 medir ou modelar.

## 5. Movimento, atuação e apresentação

**Rotação das barras (S3).**
- **Conjunto da frente:** no close de 15/11/2026, quadro a quadro a 30 quadros/s, as três barras da frente giram no sentido anti-horário visto de frente, a cerca de 0,6 volta por segundo (perto de 37 rpm) [6]. **Observado em vídeo**, com incerteza alta: a leitura supõe que não há serrilhado temporal (com três barras simétricas, a mesma imagem se repete a cada terço de volta).
- **Conjunto de trás:** gira em sentido contrário, como diz a patente [1]. A velocidade não foi medida; as barras saem borradas nos quadros.
- **Coerência:** levar uma bola ao alto da esfera exige lançá-la a cerca de 3,6 m/s. Uma barra lança a bola a até cerca de (1 + e) vezes a velocidade da ponta, ou seja, a ponta precisa de uns 2 m/s. A 37 rpm, a ponta de uma barra de 0,3 m anda a 1,2 m/s. Ou o conjunto de trás gira mais rápido, ou as pontas estão mais longe do eixo, ou a leitura da frente subestima a rotação. **Derivado.**
- **Decisão para a F6:** as duas rotações são parâmetros, calibrados para reproduzir a distribuição de alturas e o tempo entre capturas observados.

**Tempos.** De 7 a 9 s entre capturas (§1). Tempo de mistura antes da primeira captura não medido.

**Apresentação e modelo 3D (para a F6).** As referências visuais estão nas fontes [2], [6], [7] e [8]:
- fotos em alta resolução no site do fabricante;
- close do globo em [6], de 12 min 58 s a 13 min 00 s;
- close aberto com escala humana em [7], perto de 3 min 26 s;
- captura em câmera lenta em [8], de 1 min 01 s a 2 min 57 s.

O modelo 3D pode ser feito no Blender por script, com as proporções tiradas desses quadros e o diâmetro de 700 mm como escala.

## 6. Cenários de validação derivados das fontes

| Cenário | Referência | Situação |
|---|---|---|
| Camada em repouso | 60 bolas paradas formam uma camada de cerca de 8 cm no fundo | derivado (§4) |
| Distribuição de alturas | com as barras girando, a maioria das bolas fica abaixo de 0,3 m e algumas chegam ao alto da esfera | observado em vídeo [6]; a F6 transforma isso numa métrica (fração de bolas acima da metade da altura) medida em quadros de vídeo da Caixa |
| Tempo entre capturas | de 7 a 9 s na Mega-Sena | observado em vídeo [6] |
| Captura | a bola capturada desce pelo tubo e para na rampa sem travar | observado em vídeo [8] |
| Nenhuma bola escapa | nenhuma bola sai da esfera fora da captura | requisito físico |
| Energia limitada | sem barras girando, a energia total só cai; com barras, ela se estabiliza num patamar | contrato do épico (telemetria) |
| Determinismo | a mesma semente dá o mesmo sorteio bit a bit | D5 do épico |

## 7. Síntese

### Achados sustentados

- A Stresa é uma esfera transparente de 700 mm, parada, com duas peças concêntricas de barras radiais girando em sentidos opostos (patente da Ryo-Catteau e fotos do fabricante). A esfera fica em pé, e as peças giram num eixo horizontal.
- A captura é por gravidade: saída no fundo, tubo vertical com comporta e rampa de exibição.
- As máquinas das transmissões da Caixa têm esse desenho, e a Caixa usa bolas de 50 mm nelas.
- No globo, as bolas formam uma camada rasa no fundo e são lançadas pelas barras. Os impactos ficam quase todos abaixo de 3,6 m/s.

### Decisões candidatas para implementação

- **Contrato do globo:** esfera parada com duas peças coaxiais de barras girando em sentidos opostos, num eixo horizontal. Diâmetro, número e tamanho das barras, as duas rotações, a abertura de captura e o tempo da comporta são parâmetros. *Revisto em 16/11/2026 (arquivo 02):*
  - *faixa da frente fixa;*
  - *calota de trás com 4 pás girando;*
  - *cubo com 3 hastes girando ao contrário;*
  - *se a parede de trás gira ou só as pás fica como parâmetro.*
- **Motor (F6):** corpos cinemáticos que giram em 3D (as barras como cápsulas ou caixas), contato esfera–cápsula e superfície esférica côncava. Hoje o motor só tem corpos que andam no plano do piso.
- **Calibração da rotação:** pela distribuição de alturas e pelo tempo entre capturas medidos em vídeo, não por um rpm de catálogo, que não foi encontrado.
- **Captura:** um alçapão no fundo que, ao abrir, deixa passar uma bola e fecha. A bola é guiada até a rampa.

### Hipóteses que ainda precisam de validação

- Material da esfera da Stresa: acrílico (PMMA), por analogia com a Myosotis.
- Rotação do conjunto da frente perto de 37 rpm; rotação do conjunto de trás desconhecida.
- Número de barras do conjunto de trás: perto de oito nas fotos da versão branca, coerente com o exemplo da patente; não contado com segurança. Há ainda placas transparentes curvas perto da parede, cuja forma exata a F6 tira das fotos.

### Dados ausentes e próxima pesquisa

- Espessura da parede, dimensões das barras e do cubo, rotações nominais e tempo da comporta. A fonte mais segura é a ficha técnica da Ryo-Catteau, um contato que só o mantenedor pode fazer (+33 320 758 656, página de contato do site).
- Medida mais precisa da rotação: análise quadro a quadro de um close mais longo, com contagem de voltas das barras da frente. Isso cabe no plano da F6.
- Atrito e restituição da bola contra acrílico: ensaio da F5.

### Componentes potencialmente compartilhados com outros modos

- Corpos cinemáticos que giram em 3D e o contato esfera–cápsula servem a qualquer modo com pás, braços ou rotores.
- O contato bola–bola da Pesquisa 12 serve a qualquer cena com várias bolas.

### Matriz de suficiência

| Pergunta | Evidência e condições | Proposta | Confiança | Bloqueia? | Próxima ação |
|---|---|---|---|---|---|
| S1 mecanismo | patente, fotos do fabricante, vídeos da Caixa | duas peças coaxiais de barras, sentidos opostos, eixo horizontal | alta | não | — |
| S2 geometria e material | 700 mm (fabricante); acrílico por analogia; espessura e barras desconhecidas | parâmetros com valores estimados das fotos | média | não bloqueia a F4; a F6 precisa das proporções | estimar proporções nos quadros na F6; pedir a ficha ao fabricante |
| S3 rotações e tempos | 37 rpm na frente (incerto), trás desconhecida; 7 a 9 s entre capturas | parâmetros calibrados por vídeo | baixa para rpm, média para tempos | não | medir voltas num close mais longo na F6 |
| S4 regime e velocidades | camada de cerca de 8 cm; impactos até 3,6 m/s | confirma a faixa de 0 a 6 m/s da bola | média a alta | não | — |
| S5 captura | vídeo em câmera lenta e patente | alçapão no fundo, tubo e rampa | média | não bloqueia a F4; detalhe na F6 | — |
| S6 parede | espessura desconhecida; acrílico provável | parede rígida na F4; perda por vibração avaliada na F5 | baixa | não | F5 |
| S7 mistura | os procedimentos conferidos na F1 tratam de pesagem e controle do conjunto, sem critério numérico de mistura | métrica de mistura como decisão de projeto da F7 | — | não | definir a métrica no plano da F7 |

### Veredito

**Pronto para fundamentar a F4 e o plano da F6.** O mecanismo está identificado com fonte primária (patente) e observação direta das máquinas da Caixa. As velocidades confirmam a faixa da bola. O que falta (dimensões das barras, espessura da parede, rotações nominais) não muda a lei de contato da F4 e vira parâmetro calibrado por vídeo na F6.

## Fontes

1. Toulemonde, G.; Delgrange, X. (Ryo Catteau SA). US6145836A, "Lottery ball shuffling device and drawing machine equipped with said device", prioridade FR9714586 de 17/11/1997, concedida em 14/11/2000; equivalente EP0917111B1. https://patents.google.com/patent/US6145836A/en
2. Ryo-Catteau, página da Stresa, com fotos em alta resolução. https://www.ryo-catteau.com/en/stresa.htm. O mantenedor também enviou, em 15/11/2026, oito imagens do site oficial (frente, lateral, captura e bandejas, versões cinza, preta e branca).
3. Ryo-Catteau, página da Myosotis. https://www.ryo-catteau.com/en/myosotis.htm
4. Ryo-Catteau, vídeo promocional sobre a fabricação de máquinas e bolas (setembro de 1999, publicado no YouTube pelo canal wintario). https://www.youtube.com/watch?v=1m-yRZUFhys (Stresa por volta de 7 min 56 s a 8 min 09 s)
5. Mellmann, J. (2001). "The transverse motion of solids in rotating cylinders — forms of motion and transition behavior". *Powder Technology* 118(3): 251–270. doi:10.1016/S0032-5910(00)00402-2 (só o resumo lido)
6. CAIXA, "Loterias Caixa | 15/11/2026", transmissão oficial. https://www.youtube.com/watch?v=cR-NOnjY4W0 (Mega-Sena, concurso 3.086, de 11 min 40 s a 14 min 10 s)
7. CAIXA, "Loterias CAIXA | Mega da Virada 2022", transmissão oficial. https://www.youtube.com/watch?v=jSduk8pyYqQ
8. Felipe Rezende, "Sorteio mega sena em camera lenta" (26/10/2017). https://www.youtube.com/watch?v=EYfR58b2130
9. Val Divino, "Só você que não viu! Veja até o final." (análise dos equipamentos da Caixa, concurso 2.185). https://www.youtube.com/watch?v=NBHvuNDJ964
10. Ryo-Catteau, página da Ipomée. https://www.ryo-catteau.com/en/ipomee.htm

Os links de vídeo [6] a [9] foram enviados pelo mantenedor em 15/11/2026, e ele informou que o canal oficial da Caixa tem centenas de vídeos de sorteio.
