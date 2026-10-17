# 02 — Aerodinâmica

> **Estado atualizado:** a lista de modelos de Magnus abaixo incorpora P43. Robinson & Robinson Eq. (10) é uma curva empírica em `ω`; a fórmula racional `1/(2+1/S)` permanece sem origem primária localizada e não deve ser usada. A tabela de consulta principal é [03_tabela_bolas.md](../02_sintese/03_tabela_bolas.md); respostas completas em [P43](../../segunda-pesquisa-bolas/temas-pesquisa/P43.md).

Numa sala de 3 m o ar parece irrelevante, mas **não é**. Uma bola de pingue-pongue solta do teto chega ao chão com 18 % menos velocidade do que chegaria no vácuo. As forças entram em [01](01_dinamica_corpo_rigido.md) como `F_arrasto + F_Magnus + F_empuxo`.

Notação: `v` é a velocidade da bola **relativa ao ar** (o ar da sala é parado, então é a própria v), e `A = πR²` é a área frontal.

## 1. Número de Reynolds: decide o regime
```
Re = ρ_ar · |v| · D / μ_ar
```
| Bola | D | Re a 5 m/s | Re a 20 m/s |
|---|---|---|---|
| pingue-pongue | 40 mm | 1,3·10⁴ | 5,3·10⁴ |
| golfe | 42,7 mm | 1,4·10⁴ | 5,7·10⁴ |
| tênis | 67 mm | 2,2·10⁴ | 8,9·10⁴ |
| futebol | 220 mm | 7,3·10⁴ | 2,9·10⁵ |
| basquete | 242 mm | 8,0·10⁴ | 3,2·10⁵ |

## 2. Arrasto (drag)
```
F_d = −½ · ρ_ar · C_d(Re) · A · |v| · v
```
- Opõe-se ao movimento e cresce com v², tornando-se dominante em bolas leves e grandes.
- **Crise do arrasto**: acima de um Re crítico, a camada-limite fica turbulenta, descola mais atrás e C_d cai bruscamente, de cerca de 0,45–0,5 para 0,1–0,25.
  - Bolas lisas: Re_crit ≈ 3·10⁵.
  - Rugosidade e costuras **antecipam** a crise. As covinhas do golfe a trazem para ~5·10⁴, por isso a bola de golfe voa longe. Os gomos do futebol a deixam perto de 2–3·10⁵.
- Implementação: `C_d(Re)` como tabela interpolada por bola, com valores típicos (⚠ calibrar):

| Bola | C_d subcrítico | C_d supercrítico | Re_crit aprox. | Fonte |
|---|---|---|---|---|
| pingue-pongue | 0,40–0,50 | — (não atinge na sala) | — | Mehta 1985 |
| tênis (felpa) | 0,55–0,60 | quase constante | — | Mehta 1985; Brody et al. |
| golfe | 0,45–0,50 | 0,22–0,27 | ~5·10⁴ | Mehta 1985 |
| futebol | 0,45–0,50 | 0,15–0,25 | 2–3·10⁵ | Asai 2007; Goff & Carré 2009 |
| basquete | ~0,50–0,55 | — | — | ⚠ confirmar |
| vôlei | ~0,45–0,50 | ~0,2 (saque "flutuante" perto da crise) | ~2,5·10⁵ | ⚠ confirmar |
| beisebol | 0,35–0,50 | — | — | Nathan 2008; Adair |

### Valores medidos (◐ pesquisa 5): substituem a tabela acima onde houver conflito
| Bola | C_d na faixa da sala | Crise do arrasto | Fonte |
|---|---|---|---|
| pingue-pongue | **0,36–0,45** (subcrítico; nunca chega à crise) | — | Clanet 2015; Bush 2013 |
| tênis | **0,55–0,65** em qualquer velocidade (a felpa mantém a camada-limite turbulenta); felpa gasta e longa, +10 % | não há | Mehta, Alam & Subic 2008 |
| golfe | 0,51 sem covinhas × **0,25 com covinhas** a 61 m/s | ~4–5·10⁴ (14–18 m/s) com covinhas; 3,5–4·10⁵ lisa | Stern Lab; Bush; Clanet |
| futebol | 0,47–0,55 abaixo de ~13 m/s → mínimo de 0,13–0,17 → sobe a ~0,2 a 27 m/s | 12,6–12,9 m/s (Tango, Teamgeist, Brazuca); **18,7 m/s** (Jabulani) | Kiratidis & Leinweber 2018; Goff, Hong & Asai 2018 |
| vôlei | ~0,5 subcrítico; ~0,25 acima da crise | Re ≈ 2,1·10⁵ (15–20 m/s): é aí que o saque "flutuante" dança | Clanet; Bush |
| basquete | 0,24–0,50 (subcrítico numa sala) | — | Clanet |

**Ajuste contínuo do futebol** (Kiratidis & Leinweber 2018): C_d(v) é uma curva em degrau suave (logística) que cai do valor subcrítico `a` para `b_min` em torno de `v_c`, com largura `v_s`, mais uma cauda que sobe linearmente até `b_max`. Parâmetros por bola:

| Bola | a | v_c (m/s) | v_s | b_min | b_max | v_min | v_max |
|---|---|---|---|---|---|---|---|
| Tango 12 (32 gomos) | 0,5452 | 12,86 | 1,304 | 0,1657 | 0,1953 | 16,22 | 35,00 |
| Teamgeist (14 painéis) | 0,4927 | 12,58 | 1,071 | 0,1440 | 0,1540 | 23,17 | 35,00 |
| Jabulani (8 painéis) | 0,4839 | 18,69 | 1,377 | 0,1413 | 0,1780 | 23,29 | 35,00 |
| Brazuca (6 painéis) | 0,4740 | 12,92 | 1,000 | 0,1657 | 0,2112 | 14,61 | 35,00 |

v_min e v_max vieram da planilha do acervo (◐ Kiratidis & Leinweber 2018). Curva resultante, calculada aqui:

| Bola | 5 m/s | 10 | 13 | 15 | 20 | 25 | 30 |
|---|---|---|---|---|---|---|---|
| Tango 12 | 0,544 | 0,507 | 0,345 | 0,227 | 0,173 | 0,180 | 0,187 |
| Teamgeist | 0,492 | 0,464 | 0,285 | 0,177 | 0,144 | 0,145 | 0,150 |
| Jabulani | 0,484 | 0,483 | 0,478 | 0,462 | 0,236 | 0,149 | 0,162 |
| Brazuca | 0,474 | 0,458 | 0,313 | 0,200 | 0,178 | 0,189 | 0,200 |

Outras bolas (◐ túnel de vento, nova × usada com 1000 chutes):
- **Telstar 18**: C_d 0,15 em Re = 2,5·10⁵, 0,20 em 3,5·10⁵, 0,18 em 5·10⁵. Usada: 0,14, 0,22 e 0,21.
- **Derbystar** (32 gomos costurados à mão): 0,14 em Re_crit = 2,1·10⁵, 0,15 e 0,16.
- **Merlin** (4 painéis): 0,13 em Re_crit = 2,8·10⁵, 0,14 e 0,15.
- Fevernova e Roteiro: Re_crit ≈ 2,2·10⁵. **Decisão**: o catálogo pode ter **várias bolas de futebol históricas**, cada uma com sua curva. É um experimento ótimo: chutar a Jabulani e a Brazuca à mesma velocidade.

### Velocidade terminal (conta de sanidade)
Quando o arrasto iguala o peso:
```
v_t = √( 2·m·g / (ρ_ar · C_d · A) )
```
| Bola | m | C_d | v_t |
|---|---|---|---|
| pingue-pongue | 2,7 g | 0,40 | **9,4 m/s** (medido: ~10 m/s com C_d = 0,36) |
| vôlei | 270 g | 0,5 | 15,9 m/s |
| basquete | 600 g | 0,5 | 20,6 m/s |
| tênis | 57,7 g | 0,55 | 22,0 m/s |
| futebol | 430 g | 0,47 / 0,25 | 19,8 / 27,2 m/s |
| beisebol | 145 g | 0,35 | 40 m/s |

### Queda com arrasto quadrático (solução exata, para testes)
Com `C_d` constante e queda vertical a partir do repouso:
```
v(t) = v_t · tanh(g·t / v_t)
v(h) = v_t · √(1 − exp(−2·g·h / v_t²))
```
- Pingue-pongue solta de 3 m, com C_d = 0,40 (valor medido, ◐ pesquisa 5): v_t = 9,35 m/s e **v = 6,54 m/s**, contra 7,67 m/s no vácuo (**−15 %**). Com C_d de 0,36 a 0,45 o resultado vai de 6,64 a 6,42 m/s.
- Esse é um teste automatizado ideal ([09](09_validacao.md)).

## 3. Efeito Magnus (a bola "faz curva")
Uma bola girando desvia o ar e sofre uma força perpendicular à velocidade:
```
F_M = ½ · ρ_ar · A · C_L(S) · |v|² · (ω̂ × v̂)
S   = R·|ω| / |v|            (parâmetro de spin)
```
- Direção `ω × v`: com backspin a bola sobe (flutua); com topspin, desce mais rápido; com spin lateral, faz a curva da "folha seca".
- Ajustes empíricos de `C_L(S)` a comparar:

| Modelo | Relação para o coeficiente de sustentação | Origem e uso |
|---|---|---|
| Sawicki–Hubbard–Stronge | `1,5·S` se S ≤ 0,1; `0,09 + 0,6·S` se S > 0,1 | ajuste bilinear para beisebol; ver Eq. (29) e limites em [P43](../../segunda-pesquisa-bolas/temas-pesquisa/P43.md) |
| Robinson & Robinson (2013), Eq. (10) | `C_L(ω)=0,319·[1−exp(−2,48·10⁻³·ω)]`, `ω` em rad/s | ajuste empírico baseado em dados de golfe e beisebol; não é lei universal e não foi formulado como `C_L(S)` |
| Fórmula racional investigada | `1/(2+1/S)=S/(1+2S)` | não localizada nos trabalhos de Robinson & Robinson, Watts–Ferrer ou Sawicki; não usar nem atribuir a esses autores |
| Linear medido | `C_L ≈ k·S`, com k por bola | Nathan et al. 2008 (beisebol); Goff & Carré 2009 (futebol); tênis em Brody et al. |

- **Valores medidos** (◐ pesquisa 5):
  - Futebol, regime turbulento: `C_L = 1,15·S^0,83` (Kiratidis & Leinweber). Dá 0,29 com S = 0,19 e **0,44** com S = 0,31. A pesquisa disse 0,33 para S = 0,31, o que não confere com a própria fórmula ⚠.
  - Tênis: C_L ≈ 0,20–0,35 com S = 0,19–0,30.
  - Pingue-pongue: S = 0,36–1,33, C_L ≈ 0,50–0,60 (saturado). Com C_L = 0,55, a força de Magnus vale 3,5× o peso a 15 m/s e chega a 18× a ~34 m/s (o "18" citado vale para a velocidade máxima).
  - Golfe: S ≈ 0,09, C_L ≈ 0,15–0,25, Magnus ≈ 1,4× o peso a 60 m/s.
  - Basquete: S ≈ 0,07, C_L ≈ 0,05–0,10, desprezível.
  - **Robinson & Robinson**: a Eq. (10) é uma curva empírica em `ω`, com assíntota 0,319 para esse ajuste. Não inferir independência universal de `V`, Reynolds ou superfície. A síntese da fonte e a comparação separada estão em [P43](../../segunda-pesquisa-bolas/temas-pesquisa/P43.md).
- **Magnus invertido** (◐ Kim, Choi, Park & Yoo 2014, *JFM* 754 R2; Milner & Scobie 2025, *JFM* 1019 A48): C_L < 0, a bola desvia **ao contrário**.
  - Ocorre **só** na janela da crise do arrasto, em Re ≈ 1,3–2,6·10⁵ (lisas) ou ≈ 0,5–1,0·10⁵ (rugosas), e com **pouco spin**.
  - Mecanismo: o lado da bola que gira contra o vento fica turbulento primeiro e descola mais tarde.
  - Na sala, pode aparecer em bola de futebol ou de vôlei com pouco spin perto de 13–20 m/s. **Decisão**: implementável depois, como C_L(S, Re) negativo nessa janela.
- Exemplo meramente algébrico: `1/(2+1/S)` não pode ser usado para calcular lift enquanto sua origem e domínio não forem localizados. Para Robinson, usar somente a curva em `ω` e as condições da publicação; não transferir automaticamente o ajuste para tênis.

## 4. Decaimento do spin no ar
**Dados medidos** (◐ pesquisa 5), em forma de decaimento exponencial com tempo característico τ_spin (o spin cai para 37 % em τ_spin):

| Bola | τ_spin | Observação |
|---|---|---|
| futebol | 4–6 s | o spin quase não cai durante um chute; a curva fecha no fim porque a velocidade cai (a "espiral" de Roberto Carlos) |
| beisebol | > 9–15 s | perde < 3–5 % até a base |
| tênis | ⚠ conflito: "τ = 10–20 s" × "perde 1–2 % por metro a 30 m/s" (que equivale a τ ≈ 2–3 s) | conferir |
| pingue-pongue | 2–3 s | retém > 85 % do spin até a mesa (o "10–15 % por segundo" citado não confere com τ = 2–3 s, que dá ~26–39 %) |

Numa sala de 3 m o voo dura menos de 1 s, então o efeito só é visível no pingue-pongue. **Decisão**: usar o decaimento exponencial com τ_spin por bola, que é calibrado direto pelos dados. A forma quadrática abaixo fica como alternativa física.

O atrito viscoso na superfície freia a rotação:
```
τ_ar = −C_τ · ρ_ar · R⁵ · |ω| · ω              (forma quadrática, empírica)
```
- `C_τ` depende da rugosidade (a felpa do tênis freia mais). **⚠ calibrar** com dados de decaimento de spin (Nathan; Brody et al.).
- O tempo característico costuma ser de segundos a dezenas de segundos, maior que a duração de um lance na sala. Por isso é um efeito de segunda ordem, mas visível em bolas leves com muito spin (pingue-pongue).

## 5. Empuxo (Arquimedes)
```
F_b = +ρ_ar · V · g · ŷ                    (V = volume externo da bola)
```
A razão empuxo/peso é simplesmente `ρ_ar / ρ_média_da_bola`, com `ρ_média = m/V`:

| Bola | ρ_média (kg/m³) | Empuxo / peso |
|---|---|---|
| vôlei | 56 | **2,2 %** |
| pingue-pongue | 81 | 1,5 % (3,96·10⁻⁴ N contra 2,65·10⁻² N) |
| basquete | 81 | 1,5 % |
| futebol | 78 | 1,6 % |
| tênis | 366 | 0,33 % |
| golfe | 1130 | 0,11 % |

As bolas de ar grandes são tão afetadas quanto a de pingue-pongue. Custa uma linha de código, então entra sempre.

## 6. Massa adicionada
Ao acelerar, a bola arrasta consigo meio volume de ar: `m_ad = ½·ρ_ar·V`. A razão `m_ad/m = ½·ρ_ar/ρ_média` dá 1,1 % no vôlei, ~0,75 % no pingue-pongue, no futebol e no basquete, e menos de 0,2 % nas demais. Ela só age em mudanças de velocidade (é uma inércia extra), e seu efeito numa trajetória de 3 m fica abaixo da incerteza de C_d. **Decisão**: documentada; opcional na 1ª versão, como `m_efetiva = m + m_ad` só na equação de translação em voo.

## 7. Resumo do que entra no código
```
F_aero = −½ρC_d(Re)A|v|v + ½ρAC_L(S)|v|²(ω̂×v̂) + ρVg·ŷ
τ_aero = −C_τ ρ R⁵ |ω| ω
```
Parâmetros por bola: C_d(Re) tabelado, modelo de C_L(S) e C_τ. Ar: ρ e μ (opcionalmente função de T e p).

## Limites
- Esteira turbulenta e forças laterais aleatórias (a bola "dança" no saque flutuante do vôlei, no futebol sem spin) são fenômenos estocásticos. Podem ser simulados depois como ruído com espectro calibrado. Fora da 1ª versão.
- A interação aerodinâmica entre bolas próximas ou com a parede (efeito solo) fica desprezada.
