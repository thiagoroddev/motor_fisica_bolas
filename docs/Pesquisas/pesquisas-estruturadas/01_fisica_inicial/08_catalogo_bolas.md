# 08 — Catálogo de bolas e materiais

> **Base atualizada:** use [03_tabela_bolas.md](../02_sintese/03_tabela_bolas.md) como consulta vigente; esta página também preserva auditorias e hipóteses da pesquisa 1. Dados FIBA 2026, propriedades por amostra, P30/P32, P43 e P52 foram corrigidos/sinalizados na síntese. Não utilizar as linhas históricas abaixo sem conferir o estado atualizado. A bola-pula alvo não tem massa, densidade, `e` ou `μ` confirmados; não transferir dados de superballs experimentais distintas.

Os números de cada bola. **Princípio**: o usuário escolhe **material e construção**. Massa, inércia e rigidez são **derivadas** pelas fórmulas de [01](01_dinamica_corpo_rigido.md) e [04](04_bolas_pressurizadas.md). Assim, mudar o tamanho de uma bola-pula ou a pressão de uma bola de futebol mantém tudo coerente.

Legenda: ✔ confirmado em fonte consultada (ver [referencias.md](referencias.md)); ◐ fonte primária citada por terceiros, coerente mas não aberta aqui; ⚠ confirmar na fonte primária; ⚙ parâmetro de calibração (estimado e ajustado nos testes de [09](09_validacao.md)).

## 1. Três tipos de construção

### A. Maciça
Bola-pula, golfe, beisebol, bola de borracha, bola de gude.
| Parâmetro | Símbolo | Deriva |
|---|---|---|
| raio | R | — |
| densidade do material | ρ_mat | `m = ρ_mat·(4/3)πR³`, α = 2/5 |
| módulo de Young, Poisson | E, ν | rigidez de Hertz ([03](03_contato_normal.md)) |
| perda por histerese | e(v) ou χ | dissipação |
| atrito, restituição tangencial | μ, e_x | quique oblíquo ([05](05_atrito_spin_rolamento.md)) |

Refinamento: **núcleo + capa** (golfe de várias camadas, beisebol com núcleo de cortiça, lã e couro): duas ou três camadas com ρ e E próprios; α pelas fórmulas de camadas de [01](01_dinamica_corpo_rigido.md).

### B. Casca + ar pressurizado
Futebol, basquete, vôlei, tênis.
| Parâmetro | Símbolo | Deriva |
|---|---|---|
| raio, espessura | R, t | volume interno |
| densidade da casca | ρ_casca | `m = ρ_casca·(4/3)π(R³ − (R−t)³) + m_ar` |
| módulo e Poisson da casca | E_c, ν_c | Reissner/Pogorelov ([04](04_bolas_pressurizadas.md)) |
| **pressão manométrica** | p_man | rigidez de pressão `2πR·p`, m_ar, e(p) |
| perdas | η_gás, η_casca | e(p), t_c(p) |

### C. Casca + ar à pressão ambiente
Pingue-pongue. É a construção B com `p_man = 0`: a rigidez vem só da casca. Se for **amassado** (casca com defeito), o comportamento muda; é uma extensão divertida.

## 2. Tabela das bolas

| Bola | Tipo | Diâmetro | Massa | Pressão nominal | Referência de quique | Status |
|---|---|---|---|---|---|---|
| Futebol (nº 5) | B | circunf. 68–70 cm (D ≈ 21,6–22,3 cm) | 410–450 g | 0,6–1,1 atm (teste a 0,8 bar ± 0,01) | 2,00 m (base da bola) em placa de aço sobre bloco > 1000 kg, a 20 °C → **135–155 cm** (selo Quality Pro) ou **125–155 cm** (Quality/IMS); diferença ≤ 10 cm entre quiques. A 5 °C: 125–155 (Pro) e 110–160 (Quality). e ≈ 0,79–0,88 | ◐ FIFA Test Manual 2024, via relatório (§5) |
| Futsal (tamanho 4) | B (com espuma) | circunf. 62–64 cm (D ≈ 20 cm) | 400–440 g | ensaio a 0,60 bar ± 0,01; em jogo 0,6–0,9 atm | 2,00 m em placa de aço → **50–65 cm** no 1º quique (e ≈ 0,50–0,57: bola "morta" de propósito) | ✔◐ Futsal Laws of the Game (Regra 2) + FIFA Test Manual, via pesquisa 2 |
| Basquete FIBA (nº 7) | B | circunf. 75–77 cm | 580–620 g | FIBA não fixa pressão numérica universal | queda ≈1,80 m; base retorna a 1035–1085 mm. Não chamar a conversão em `e` de COR medido. | ✔ FIBA Equipment 2026; [dados normativos](../../segunda-pesquisa-bolas/processso-pesquisa/02-dados-normativos-confirmados.md) |
| Vôlei (quadra) | B | circunf. 65–67 cm (D ≈ 20,7–21,3 cm) | 260–280 g | 0,30–0,325 kgf/cm² (29,4–31,9 kPa) | sem ensaio de quique padronizado pela FIVB | ◐ FIVB |
| Vôlei de praia | B | ⚠ | ⚠ | 0,175–0,225 kgf/cm² (17,2–22,1 kPa) | — | ◐ FIVB |
| Tênis (4 tipos ITF) | B | tipos 1, 2 e altitude: 6,54–6,86 cm; **tipo 3 (lenta): 7,00–7,30 cm** | 56,0–59,4 g | 70–90 kPa (10–13 psi) manométricos, quando nova | 254 cm (base) em bloco rígido, a 20 °C e 60 % UR → tipo 1: **138–151 cm** (e ≈ 0,74–0,77); tipos 2 e 3: **135–147 cm** (e ≈ 0,73–0,76); altitude: **122–135 cm** (e ≈ 0,69–0,73). Deformação sob +80,07 N (após pré-carga de 15,57 N): tipos 2, 3 e altitude, para a frente 0,56–0,74 cm, retorno 0,80–1,08 cm; tipo 1 ⚠ conflito (0,56–0,74 ou 0,495–0,600 cm) | ◐ ITF Apêndice I, via pesquisa 2 |
| Pingue-pongue | C | 40 mm | 2,7 g | ambiente | 30,5 cm em bloco de aço padrão → **24–26 cm** (e ≈ 0,89–0,92). Na mesa oficial: 30 cm → ~23 cm (e ≈ 0,88) | ✔◐ Leis ITTF + Technical Leaflet T1; espessura de parede: não encontrada |
| Golfe | A (camadas) | ≥ 42,67 mm (1,680 pol) | ≤ 45,93 g (1,620 oz) | — | Velocidade inicial máxima 250 ft/s (76,2 m/s) no aparelho USGA. ⚠ O limite de COR 0,830 é da **face do taco** (com uma bola de referência), não da bola | ◐ USGA/R&A |
| Beisebol | A (camadas) | circunf. 22,9–23,5 cm (D ≈ 7,3–7,5 cm) | 142–149 g | — | COR 0,514–0,578. ⚠ Duas condições citadas: regra MLB, 58 mph (25,9 m/s) contra madeira de freixo; ASTM F1887 (laboratório da WSU), 60 mph (26,8 m/s) contra placa de aço em parede rígida | ◐ |
| Softbol | A (camadas) | ⚠ | ⚠ | — | COR 0,40–0,47 (típico 0,44) pela ASTM F1887 | ◐ |
| **Bola-pula alvo** (produto/dimensão ainda não identificados) | A (hipótese) | 30 mm é uma hipótese do projeto, não especificação confirmada | sem dado do produto-alvo | — | sem COR ou μ confirmado transferível | ⚠ pesquisar ficha/ensaio público do modelo exato; não importar dados de outras superballs |

### Valores derivados e de calibração (ponto de partida ⚙)
| Bola | R (m) | m (kg) | α | ρ_média (kg/m³) | E (casca ou maciço) | t casca | e nominal | C_d sub/super |
|---|---|---|---|---|---|---|---|---|
| Futebol | 0,110 | 0,43 | ~0,66 | 78 | laminado PU + espuma: E ≈ 25 (lento) a 34 MPa (rápido); E' em flexão 8–18 MPa; tan δ 0,10–0,18 ◐ | **5,5 mm** ◐ | ~0,85 | 0,47 / 0,2 |
| Basquete | 0,121 | 0,60 | ~0,64 | 81 | borracha/couro ⚙ | ~4 mm ⚙ | ~0,8 | 0,5 |
| Vôlei | 0,105 | 0,27 | ~0,66 | 56 | couro sintético ⚙ | ~2 mm ⚙ | ⚙ | 0,47 / 0,2 |
| Tênis | 0,0335 | 0,0577 | **~0,54** (com feltro) | 366 | borracha do núcleo: G = 2,39 MPa, E ≈ 7 MPa, ρ = 1254 kg/m³ ◐ | ~3,1 mm (derivada) | 0,75 | 0,55–0,65 |
| Pingue-pongue | 0,020 | 0,0027 | ~0,67 | 81 | ABS: E ≈ 1,1–1,9 GPa (derivado do t_c) | **0,51 mm** ABS / 0,39 mm celuloide (derivada da massa) | 0,90 | 0,36–0,45 |
| Golfe | 0,0213 | 0,0459 | ~0,4 | 1130 | **efetivo ≈ 100 MPa** (calibrado pelo t_c de Cross 1999); núcleo de polibutadieno E' 80–330 MPa (depende da frequência), ν ≈ 0,5; capa de Surlyn 2,3 mm, E 276–390 MPa, ν ≈ 0,42 ◐ | — | ~0,8 | 0,5 / 0,25 |
| Beisebol | 0,0366 | 0,145 | ~0,4 ⚙ | 706 | efetivo ⚙ | — | 0,55 | 0,4 |
| Bola-pula alvo (30 mm hipotéticos) | ⚙ | sem dado | sem dado | sem dado | material, dureza e módulo do produto-alvo não confirmados | — | sem dado | sem dado |

**Superballs publicadas — dados de amostras, não da bola-pula alvo:** Cross 1999 relata uma amostra de 37,4 g e 43,1 mm; Cross 2002, uma de 102,5 g e 60 mm. A razão massa/volume dessas amostras fica perto de 900 kg/m³, mas não prova a densidade de outro produto. Os coeficientes de restituição e atrito também são específicos às amostras e condições registradas em P16/P26/P47. Não derivar massa para 27–32 mm nem propriedades para o produto-alvo por extrapolação sem evidência de mesma composição.

## 2b. Por que as faixas oficiais pareciam contraditórias
Ver o relatório analisado em §5.
- **FIFA**: a faixa de 60–100 cm que circula em fontes secundárias é do **ensaio de gramado sintético** (bola de referência sobre o gramado, no campo), não da certificação da bola. A bola, em placa de aço, deve dar 125/135–155 cm.
- **FIBA**: não combinar faixas antigas com a edição atual. A edição de equipamento FIBA 2026 especifica 1035–1085 mm de retorno da base para a bola de tamanho 7 no procedimento indicado.
- **Leitura dos relatórios**: sempre verificar se a altura é da base ou do topo da bola e qual superfície/método foi usado; não estimar COR sem considerar trajetória e arrasto.

## 3. Materiais das superfícies da sala
As paredes são muito mais rígidas que as bolas ([03](03_contato_normal.md) §4). O que muda entre elas: um fator de restituição `f_e`, o atrito `μ` (que combina com o da bola) e o rolamento `μ_r`.

| Superfície | E | f_e ⚙ | μ (borracha) ⚙ | Uso sugerido |
|---|---|---|---|---|
| Concreto liso | ~30 GPa | 1,00 | borracha: μ_k 0,60–0,85, μ_s 0,80–1,00 ⚙ | paredes |
| Piso de madeira (quadra) | ~10 GPa (fibra) | **0,95–0,985** (EN 14904 exige ≥ 90 % da **altura** do concreto, e o fator em e é a raiz disso) ◐ | 0,5–0,7 | chão |
| Vidro | ~70 GPa | 1,00 | borracha: μ_k 0,50–0,70, μ_s 0,70–0,90 (adesão) ⚙ | uma parede "janela" para observar |
| Aço (placa de ensaio) | ~200 GPa | 1,00 | 0,3–0,6 | **modo laboratório**: reproduz os drop tests oficiais |

**Modo laboratório**: o piso vira placa de aço ou concreto rígido, e é **nessa condição** que os drop tests regulamentares são comparados ([09](09_validacao.md)).

## 4. Implementos de lançamento
Ver [11](11_lancamento.md) para massa, inércia e restituição de mão, pé, raquetes e tacos.

## 5. Material externo analisado: relatório colado pelo usuário (2026-10-12)
Relatório "Análise Metrológica e Mecânica de Esferas Esportivas e Cascas Pressurizadas". As fontes citadas (FIFA Test Manual 2024, FIBA Rules 2022/2026, Vella et al. 2012) não puderam ser abertas aqui: o PDF da FIBA tem mais de 10 MB. O que foi aproveitado e o que foi descartado:

| Afirmação | Situação |
|---|---|
| Faixas FIFA (bola em aço, frio, futsal, gramado) | **Aceita** como ◐: internamente coerente e explica a contradição anterior |
| FIBA 1035–1085 mm (antes 960–1160 mm) | **Aceita** como ◐: coerente com a faixa secundária antiga medida até o topo |
| Fórmula acústica da FIFA `H = 1,23·(T − 0,025)²·100` (cm) | **Aceita**: `g/8 = 1,226` confere; 0,025 s é a correção empírica de contato e ar ([09](09_validacao.md)) |
| Pingue-pongue: t_c = 0,66–0,87 ms em base rígida (queda de 50 cm), 1,3–1,8 ms na raquete; flambagem acima de ~5,5 m/s (40–60 N) | **Aceita** como ◐: bate com a previsão de Reissner deste projeto ([04](04_bolas_pressurizadas.md)) |
| "Bola-pula" = bola grande inflável de sentar (*hopper ball*, ~50 cm, 450 g) | **Não se aplica**: aqui o nome do projeto se refere à hipótese de bolinha maciça de borracha (superball). Ainda falta identificar produto e medidas publicados para a bola-alvo; medições pessoais não fazem parte desta base. |
| Medir t_c pela largura do som no phyphox, `k = π²m/τ_c²` | **Com ressalva**: o próprio relatório mostra que o som dura 10–20 ms após um contato de < 1 ms (vibração da casca e eco). Pelo microfone só se estimam contatos longos (bolas grandes e macias), e mesmo assim com filtragem. |
| Fórmulas de Vella: κ, Y, p_c, τ = p/p_c, F ≈ πpRw₀ em grande indentação | **Aceitas** (κ, Y, p_c e τ conferem dimensionalmente; πpRw₀ confirmado no texto do artigo) |
| Reissner "k = 4Et²/√(3(1−ν²)), independente de R" e "k₁ → 2πpR para τ ≫ 1" | **Rejeitadas**: erro dimensional (rigidez precisa de 1/R; o artigo dá `k ~ 8B/ℓ_b²` = 8√(κY)/R) e erro algébrico (8√(κY)/R·τ = 2pR, sem π). Ver [04](04_bolas_pressurizadas.md) §2.3 |

### 5.1 Pesquisa 2 do usuário (2026-10-12): regulamentos
| Item | Situação |
|---|---|
| FIFA: condições (20 ± 2 °C, 65 ± 5 % UR, 24 h de condicionamento, 0,80 bar, 2,00 m até a base, placa de aço sobre bloco ≥ 1000 kg), faixas Pro/Quality/IMS, frio a 5 °C, tolerância de 10 cm, fórmula acústica com 0,025 s | **Aceito** ◐: confirma o relatório anterior |
| FIFA: os parênteses "ou 60–65 cm" (Quality) e "ou 50–65 cm" (IMS) | **Descartados**: são números de futsal e de gramado misturados por engano. "120–165 cm = 60–82,5 %" confere e corresponde à faixa antiga ou de material |
| FIFA gramado: "60–100 cm (ou 45–70 % da altura)" | **Inconsistente**: 60–100 cm de 2 m são 30–50 %, não 45–70 %. Fica o valor em cm, que é do ensaio do gramado e não importa para a sala |
| Futsal: 62–64 cm, 400–440 g, 0,6–0,9 atm em jogo, 50–65 cm | **Aceito** ◐ |
| FIBA: 1035–1085 mm até a base, desde 01/10/2022; antes 960–1160 mm; tolerância individual de ±100 para ±25 mm; diferença no lote < 100 mm; NBA 7,5–8,5 psi | **Aceito** ◐: tudo coerente (1060 ± 25 = 1035–1085) |
| FIBA: 1200–1400 mm até o topo, do guia de instalações (DIN 18032-2) | **Explicado**: é o critério de piso e instalações, não de certificação da bola |
| ITF: tipos 1, 2, 3 e altitude, pré-carga de 15,57 N + 80,07 N, condicionamento | **Aceito** ◐ |
| ITF: deformação do tipo 1 | **Atualizado pela auditoria ITF 2026:** para a frente 0,56–0,74 cm; retorno 0,74–1,08 cm. Não inferir dureza a partir da designação de velocidade. Ver [05_auditoria_validacao.md](../02_sintese/05_auditoria_validacao.md). |
| ITTF: 24–26 cm de 30,5 cm em bloco de aço; mesa: 23 cm de 30 cm | **Aceito** ◐. A espessura de parede segue sem fonte |
| FIVB: quadra e praia; sem ensaio de quique | **Aceito** ◐ |
| USGA: "COR da bola ≤ 0,830" | **Corrigido**: 0,830 é o limite da **face do taco**. Para a bola valem velocidade inicial (250 ft/s) e distância total. O "disparo contra placa a 35–55 m/s" ficou sem fonte ⚠ |
| Beisebol: 60 mph contra aço (ASTM F1887) × 58 mph contra freixo (regra MLB) | ⚠ **Duas condições**: as duas ficam registradas. Softbol 0,40–0,47 aceito ◐ |

### 5.2 Pesquisa 3 do usuário (2026-10-12): contato, e(p), e(v), temperatura
| Item | Situação |
|---|---|
| Tempos de contato: basquete, vôlei, futebol, tênis, golfe, pingue-pongue | **Aceitos** ◐: todos batem com o modelo deste projeto (ver [04](04_bolas_pressurizadas.md)). O golfe confirma a lei de Hertz e calibra E ≈ 100 MPa |
| Flambagem do pingue-pongue (Cross 2014 AJP; Cross 2017 Phys. Educ.) | **Aceito** ◐ |
| Modelo de histerese por potências (Nathan & Cross 2000, beisebol) | **Aceito** ◐: virou opção de modelo em [03](03_contato_normal.md) §2.2b |
| Tabela de Haron & Ismail (2012) | **Aceita com correção**: ela compara aço × madeira, **não** pressão como diz o título da seção. "1,5" é altura de queda em metros (~5,4 m/s), não velocidade de 1,5 m/s. No pingue-pongue, e = 0,791 numa queda de 1,5 m inclui o arrasto do ar (ele chega a ~4,9 m/s, não 5,4) |
| e(p) do basquete (Allen & Allen) | **Aceito** ◐, com ressalva: e = 0,824 a 8 psi excede a faixa FIBA |
| Georgallas & Landry: equação final | **Rejeitada como transcrita**: impossível (lado esquerdo ≤ 1, direito ~13). Provável forma inversa. F_D varia com a altura. Hipóteses aproveitadas |
| Futebol: "e = 0,80–0,82 para 135–155 cm" | **Corrigido**: 135–155 cm de 2 m dá e = 0,82–0,88 |
| Futebol no frio: "−0,05 bar (~6 %)" | **Corrigido**: sem recalibrar, 20 → 5 °C dá −0,09 bar (~12 % da manométrica). Falta saber se a FIFA recalibra no frio |
| e versus temperatura do tênis (Allen & Allen) | **Aceito** ◐ |
| Pingue-pongue: "e = 0,80–0,89 a 3,13 m/s" | **Duvidoso**: abaixo do limiar de flambagem (5,5 m/s) e > 0,85 é o esperado. O 0,80 parece vir da tabela de Haron (outra condição e com arrasto) |

### 5.3 Pesquisa 4 do usuário (2026-10-12): materiais e cascas
| Item | Situação |
|---|---|
| Pingue-pongue: E e espessura | **Fontes/amostras distintas:** P14 reporta ABS genérico com E=1,8–2,4 GPa e parede 0,42±0,02 mm; valores antigos de 1,1–1,9 GPa e 0,51 mm eram inferidos/calculados, não medidas do mesmo modelo. |
| Tênis: núcleo (ρ, G, Ogden), feltro (kink, 50 % das perdas) | **Aceito** ◐: deu a parede (~3,1 mm) e α ≈ 0,54 |
| Futebol: laminado 5,5 mm, E 25–34 MPa, tan δ, câmaras de butil e látex | **Aceito** ◐, com ressalva: com ρ = 590 kg/m³ e 5,5 mm, a casca pesaria 0,49 kg, mais que a bola inteira (≤ 0,45 kg). A densidade "efetiva" do modelo de elementos finitos não é física |
| Golfe: capa de Surlyn e núcleo | **Aceito** ◐: os 100 MPa calibrados ficam dentro da faixa E' 80–330 MPa |
| Bola-pula: 37,4 g / 43,1 mm; 102,5 g / 60 mm; Shore A 80–90; μ; e | **Aceito** ◐: densidade ≈ 900 kg/m³. ⚠ A pesquisa diz "43,1 mm = 2 polegadas", mas 43,1 mm = 1,7 pol |
| Bola-pula: k ≈ 1,5–2·10⁴ N/m (Cross 1999) e F ∝ x^1,32 estático | **Aceito como valor de baixa velocidade** ◐: no contato de Hertz a rigidez cresce com a força |
| Vella et al.: definições de κ, ℓ_b, Y; regime de grandes indentações πpR | **Aceito** ◐ |
| Vella et al.: τ e k₁(τ) | **Resolvido em P30:** definições e ramos de `k₁(τ)` conferidos; válido para indentação quase-estática localizada, não como lei universal de impacto. Ver [P30](../../segunda-pesquisa-bolas/temas-pesquisa/P30.md). |
| Couturier et al. (2022): contato com indentador/plano | **Resolvido em P32:** Eq. (29) é `F=εYhk₁w₀` para deslocamento local e contato pequeno; não dá diretamente compressão total entre placas nem impacto dinâmico. Ver [P32](../../segunda-pesquisa-bolas/temas-pesquisa/P32.md). |
| Pogorelov: constante 1,79 | **Não confirmado para uso na síntese atual:** fonte primária/domínio e junção com Reissner continuam pendentes; F35 está marcado NÃO USAR. |
| Sun & Paulose: esfera a pressão zero = Reissner | **Aceito** ✔. As fórmulas de elipsoide e cilindro ficam para bolas ovais (rúgbi). A do cilindro tem expoente duplicado (erro de transcrição) |

### 5.4 Pesquisa 5 do usuário (2026-10-12): aerodinâmica
| Item | Situação |
|---|---|
| C_d de pingue-pongue, tênis, golfe, vôlei e basquete | **Aceito** ◐. O pingue-pongue muda de 0,5 para ~0,40, e o teste de queda de 3 m passa de 6,31 para 6,54 m/s |
| Curvas C_d(v) de quatro bolas de futebol | **Parâmetros listados** na tabela §8 de [03_tabela_bolas.md](../02_sintese/03_tabela_bolas.md), incluindo `v_min` e `v_max`; aplicar só aos modelos identificados. |
| Futebol: C_L = 1,15·S^0,83 | **Aceito** ◐. O exemplo "0,33 com S = 0,31" contradiz a fórmula (dá 0,44) ⚠ |
| Pingue-pongue: Magnus/peso ≈ 18 | **Aceito com contexto**: só a ~34 m/s; a 15 m/s é ~3,5 |
| Robinson & Robinson / saturação de `C_L` | **Corrigido em P43:** Eq. (10) é exponencial em `ω`; a fórmula racional `1/(2+1/S)` não foi localizada nos trabalhos investigados. Ver [P43](../../segunda-pesquisa-bolas/temas-pesquisa/P43.md). |
| Magnus invertido (Kim et al. 2014; Milner & Scobie 2025) | **Aceito** ◐: janela de Re e de spin documentada |
| Decaimento de spin: futebol, beisebol, pingue-pongue | **Aceito** ◐ |
| Decaimento de spin: tênis | ⚠ **Conflito interno**: τ = 10–20 s não é compatível com "1–2 % por metro a 30 m/s" (τ ≈ 2–3 s) |
| Tênis "D = 6,5 cm (r = 3,8 cm)" | **Erro de digitação**: r ≈ 3,3 cm |
| Golfe "v_c ≈ 12 m/s" | **Corrigido**: Re 4–5·10⁴ com D = 42,9 mm dá 14–18 m/s |

### 5.5 Pesquisa 6 do usuário (2026-10-12): atrito, superfícies, lançamento
| Item | Situação |
|---|---|
| Tabela de μ por bola e superfície | **Retirada como padrão:** compilação antiga sem fonte primária por par; P46/P47 fornecem somente resultados específicos. A amostra Cross de 102,5 g não representa automaticamente a bola-pula alvo. |
| `e_x` em Cross | **Amostra específica:** valores de superball/tênis dependem de geometria e regime; não são parâmetros da bola-pula alvo nem constantes por modalidade. |
| Critério de deslizamento total | **Aceito**, mas o exemplo usa α ≈ 0,55, não 2/7. Confirma o α do tênis com feltro |
| μ_r(p) com expoente 0,35–0,55 | **Hipótese de modelo ainda sem confirmação por bola:** não usar como dado empírico; P49 contém apenas resultados específicos de rolamento. |
| k_t/k_n = 2/3 (Mindlin, ν = 0,5) | **Confirmado** ✔ |
| Colisão vertical basquete + tênis | **Teoria ideal apenas:** dados numéricos de contato real não encontrados (P51); não usar como parâmetro experimental. |
| Choque oblíquo (Kajiyama) | **Resolvido em P52:** equações publicadas usam `e=1`; generalização não elástica é derivada separada. Ver [P52](../../segunda-pesquisa-bolas/temas-pesquisa/P52.md). |
| EN 14904: ≥ 90 % do quique do concreto | **Aceito** ◐. O fator em e é √0,90 a √0,97, ou seja 0,95–0,985 |
| Chute e massa efetiva | **Não há `M_ef` universal confirmado:** P55 relata velocidades do pé/bola e duração de contato em condição específica; massa de segmento não é massa efetiva de impacto. |
| Raquetes | **Aceito** ◐, com rótulos confusos: o "recoilweight" é a inércia transversal em torno do CM (0,015–0,022 kg·m² no tênis), não a polar |
| Taco: "I_knob 0,045–0,065 kg·m²" | **Rótulo corrigido**: é a inércia em torno do **CM**. Em torno do cabo seria ~0,33, e no pivô de 6 polegadas ~0,20 kg·m², o valor usual |
| BPF de tacos de alumínio (1,15–1,21) | **Aceito** ◐ |
| Golfe: smash 1,488 | **Confirmado** ✔ (mesma conta de [11](11_lancamento.md)) |
| Lançador de duas rodas e arremesso | **Cinemática ideal registrada:** P53 não confirma eficiências `η` universais; P54 não sustenta rótulos gerais de arremesso casual/forte. |

### 5.6 Planilha "Ball Physical and Aerodynamic Properties Specification Matrix" (acervo de 120 fontes)
**Aproveitamento com escopo revisto:**
- `v_min` e `v_max` das curvas de quatro modelos de futebol estão listados na tabela de consulta; não representam outras bolas.
- Os coeficientes de atrito antigos por superfície não têm rastreabilidade suficiente por célula e foram removidos como padrões. Os resultados P46–P49 que têm amostra/condição explícitas permanecem na síntese.
- Contagens e comprimentos de algumas costuras/covinhas foram identificados; relevo 3D completo ainda falta. Ver §11 da tabela de consulta e respostas P60–P63.
- Basquete tamanho 6 (0,510–0,567 kg) e tamanho 5 (0,360–0,495 kg).
- Tênis tipo 1: e = 0,735–0,775, que confere com o rebote de 138–151 cm ✔.
- Bolas de introdução ao tênis (verde 47–51,5 g, laranja 36–46,9 g, vermelha 25–49 g).
- C_d do Telstar 18, Derbystar e Merlin, nova × usada.
- **Candidatas a novos tipos de bola** na sala:

| Bola | Massa | e | C_d | Observação |
|---|---|---|---|---|
| Softbol | 0,190 kg | 0,40–0,47 | 0,38 | |
| Críquete | 0,160–0,170 kg | 0,61 em aço; 0,35 em madeira | 0,40 | |
| Squash | 0,024 kg | baixo (amassa muito) | 0,30 | bola de borracha oca: ótimo caso de casca murcha |
| Lacrosse | 0,143 kg | 0,6–0,7 | 0,35 | |
| Handebol (IHF) | 0,425–0,475 kg | rebote ≥ 60 % da altura (e ≥ 0,77) | 0,20 | |
| Sliotar (hurling) | 0,110–0,116 kg | 0,52–0,58 | — | |
| Bola oval (AFL/rúgbi) | 0,433 kg | 0,75–0,82 | — | precisa de inércia não isotrópica (futuro) |

**Erros encontrados na planilha:**
- Futsal "e = 0,25–0,325": isso é a **razão de alturas**. O e é a raiz: 0,50–0,57.
- Futebol "e experimental 0,68–1,47": e > 1 é impossível num quique. Deve ser outra grandeza, como a razão de velocidades bola/pé.
- Linhas "Professional / Club / Training Match Football" com rebote de 50–65 ou 60–65 cm a partir de 2 m: são números de **futsal** aplicados à bola de campo (fonte nº 17).
- Basquete feminino com e = 0,816–0,882: não bate com a faixa FIBA (0,758–0,776) que está na mesma linha.
- Linha "Hopper Ball / Space Hopper (Bola-Pula)" (fonte nº 16): é a bola inflável de sentar, não a nossa bola-pula.
- Vôlei com 0,210 kg de mínimo: a FIVB exige 260–280 g. 0,210 deve ser de bola juvenil ou de outra fonte.

**Fontes suspeitas no acervo**: as de **número 16 e 17** concentram os erros (bola de sentar, rebotes de futsal no futebol de campo, Shore das capas). A nº 16 parece ser o relatório "Análise Metrológica…" gerado por IA. Recomendado retirá-las.

## 6. Formato sugerido no código
Cada bola vira um arquivo de dados legível (RON ou TOML), editável sem recompilar:
```
nome: "Futebol nº 5"
construcao: CascaPressurizada
raio: 0.110
casca: { densidade: ?, espessura: 0.003, E: ?, nu: 0.45, eta: ? }
pressao_nominal: 80_000        # Pa manométrica
aero: { cd_tabela: [(1e4,0.47),(2e5,0.47),(3e5,0.2),(1e6,0.25)], cl_modelo: Saturante, c_tau: ? }
atrito: { mu: 0.6, e_x: 0.05, mu_r: 0.005 }
visual: Futebol32Gomos { cor_a: branco, cor_b: preto }
```
Os "?" são preenchidos pela calibração de [09](09_validacao.md): a ferramenta ajusta os parâmetros até o drop test sair dentro da faixa.
