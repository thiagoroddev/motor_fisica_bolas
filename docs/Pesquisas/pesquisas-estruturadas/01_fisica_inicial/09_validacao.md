# 09 — Validação: o que a simulação tem de reproduzir

> A validação física deve comparar o solver com regulamentos, dados experimentais publicados, artigos e vídeos públicos com método rastreável. Não se pressupõe coleta de dados pelo usuário. A tabela de [consulta rápida](../02_sintese/03_tabela_bolas.md) e a [auditoria](../02_sintese/05_auditoria_validacao.md) indicam quais resultados podem servir de referência e quais continuam como hipóteses.

Cada item aqui vira um **teste automatizado** na Etapa 3, rodando o solver sem janela ([07](07_integracao_numerica.md) §7). Um degrau do projeto só avança quando os testes dele passam.

## Degrau 1 — Integrador (sem ar, sem atrito)
| Teste | Esperado | Tolerância |
|---|---|---|
| Queda livre de 3 m | v = 7,670 m/s; t = 0,782 s | 0,1 % |
| Quique com e = 1 por 60 s | E_tot constante | ±0,1 % |
| Quique com e = 1, Euler **explícito** | energia cresce | o teste deve **falhar**: prova que detecta o erro |
| Quiques com e = 0,8 | `h_{n+1}/h_n = 0,64`; `Δt_{n+1}/Δt_n = 0,8` | 0,5 % |
| Modelo complacente × impulsivo | mesmo e (mola linear e Hunt–Crossley/Flores) | 1 % |
| Tunelamento | pingue-pongue a 50 m/s contra a parede **nunca** atravessa | 0 falhas em 10⁴ lances aleatórios |

## Degrau 2 — Aerodinâmica
| Teste | Esperado (fórmula de [02](02_aerodinamica.md)) |
|---|---|
| Queda longa (C_d constante) | `v(t) = v_t·tanh(g·t/v_t)`; erro < 0,5 % |
| Pingue-pongue solta de 3 m | chega a 6,54 m/s com C_d = 0,40 (faixa 6,42–6,64; contra 7,67 no vácuo) |
| Empuxo | aceleração inicial de queda do pingue-pongue = g·(1 − 0,015) |
| Magnus | bola lançada horizontalmente com backspin cai **menos** que sem spin; com topspin, mais. Sinal e ordem de grandeza conferem com o exemplo do tênis (~30 % do peso). |

| Jabulani × Brazuca | chutadas a 15 m/s: a Brazuca já passou da crise (C_d ≈ 0,2) e a Jabulani não (C_d ≈ 0,46), então a Jabulani desacelera muito mais | Kiratidis & Leinweber ◐ |

## Degrau 3 — Drop tests oficiais (modo laboratório, piso de aço ou concreto)
Os drop tests reais **incluem** o arrasto do ar na descida e na subida. A simulação faz exatamente o mesmo teste, com ar, e compara a **altura de rebote**. Assim o e "aparente" já sai corrigido.

| Bola | Ensaio | Rebote esperado | Fonte |
|---|---|---|---|
| Tênis tipo 2 (padrão) | queda de 254 cm (base) | 135–147 cm | ITF ◐ |
| Tênis tipo 1 / altitude | idem | 138–151 cm / 122–135 cm | ITF ◐ |
| Pingue-pongue | 30,5 cm em bloco de aço | 24–26 cm | ITTF ✔ (secundária) |
| Basquete FIBA tamanho 7 | queda ≈1,80 m; base | 1035–1085 mm até a base | FIBA Equipment 2026 ✔; não converter em COR universal |
| Futebol (0,8 bar, 20 °C) | FIFA manual antigo citado em pesquisa, bola em placa de aço | valores anteriormente listados: 135–155 cm (Pro) / 125–155 cm (Quality) | manual de homologação 2026 ainda precisa conferência direta; valores ficam históricos até então |
| Futebol a 5 °C | protocolo FIFA anterior | faixas antigas 125–155 cm (Pro) / 110–160 cm (Quality) | não usar para validar até esclarecer edição, pressão a frio e manual vigente |
| Futsal (0,6 bar) | 2,00 m em placa de aço | 50–65 cm | FIFA ◐ |
| Beisebol | 58 mph contra freixo (MLB) ou 60 mph contra aço (ASTM F1887) | COR 0,514–0,578 | ◐ ⚠ condição a fixar |
| Softbol | 60 mph contra aço (ASTM F1887) | COR 0,40–0,47 | ◐ |
| Bola-pula alvo do projeto | — | sem resultado transferível confirmado | superball de outra dimensão/marca não é amostra equivalente |

Nota: no pingue-pongue, o arrasto na queda de 30,5 cm já reduz a velocidade de impacto em alguns %. É exatamente o tipo de detalhe que o e regulamentar embute.

## Degrau 4 — Tempo de contato e deformação
| Bola | t_c esperado | Origem |
|---|---|---|
| Futebol 0,8 bar | ~8–10 ms | Cross; D. Russell |
| Tênis | ~4–5 ms | Cross; Brody et al. |
| Basquete | 10,0–13,5 ms (0,55 bar); ~15 ms vazia | ◐ Allen & Allen |
| Vôlei | 8,5–14,0 ms (20–60 kPa) | ◐ Georgallas & Landry |
| Pingue-pongue | 0,66–0,87 ms (base rígida, 3,13 m/s); 1,3–1,8 ms na raquete | medições piezoelétricas citadas no relatório ([08](08_catalogo_bolas.md) §5) ◐ |
| Pingue-pongue: flambagem | começa perto de 5,5 m/s (40–60 N) | idem ◐ |
| Golfe | 0,94 ms a 1,47 m/s (bloco rígido); 0,40–0,50 ms a 40–50 m/s (taco) | ◐ Cross 1999 |
| Hertz: t_c × v | `t_c ∝ v^(−1/5)` (golfe, bola-pula) | Johnson |

**Conferência cruzada do tênis** ([04](04_bolas_pressurizadas.md) §3): a deformação ITF sob 80 N (0,56–0,74 cm) e o t_c de 4–5 ms precisam ser **simultaneamente** satisfeitos pelo mesmo conjunto de parâmetros.

### e em função da velocidade (curvas-alvo, ◐ pesquisa 3)
| Bola | Lento | Médio | Rápido |
|---|---|---|---|
| Pingue-pongue | 0,93 a 0,73 m/s (série antiga, altura derivada) | 0,88 a 2,48 m/s (série antiga) | P23: DHS e Nittaku diferem; e decresce nos pontos medidos até 21–24 m/s. Manter modelos/séries separados. |
| Golfe | P24: 0,897 a 5,05 m/s em aço | outra série 0,85–0,88 a 10–15 m/s | outra série 0,65–0,70 a 45–50 m/s; conflitante com 0,78–0,80 antigo, sem padrão universal |
| Futebol | ~0,85 a 2 m/s | 0,82–0,88 a 6,26 m/s (faixa FIFA) | 0,55–0,65 a 25–30 m/s |
| Tênis | — | 0,73–0,76 a 7 m/s (ITF) | 0,55–0,60 a ~30 m/s |
| Beisebol | P25: 0,640±0,010 a 1 m/s contra madeira | 0,525–0,550 a 26,8 m/s contra madeira | ASTM contra aço: 0,514–0,578 a 26,8 m/s; não misturar alvos |

Um modelo de contato bem calibrado precisa reproduzir **as três colunas** com os mesmos parâmetros. Esse é o teste mais exigente para a escolha entre Hunt–Crossley, Flores e leis de potência ([03](03_contato_normal.md)).

## Degrau 5 — Atrito e spin
| Teste | Esperado |
|---|---|
| Bola lançada deslizando no chão (sem spin) | passa a rolar depois de `t = |u₀|·α/(μg(1+α))`, com `v_f = v₀/(1+α)`: 5/7 de v₀ (maciça) ou 3/5 (casca) |
| Quique oblíquo com e_x = 0 | sai rolando: `v⁺ = (5/7)v⁻ + (2/7)Rω⁻` (maciça) |
| Bola-pula ideal (e = 1, e_x = 1) | energia tangencial conservada |
| Modelo ideal de Garwin | resultado teórico publicado para colisões sequenciais de superball ideal; não transfere parâmetros ao produto-alvo |
| Spin perto da incidência normal | inclinação de ω depois / ω antes contra v_x/(Rω) ≈ 0,583 em superfície rígida (Cross 2005 ◐) |
| Tênis a 16° do chão, sem spin, e = 0,75 | escorrega o impacto todo se μ < 0,71 (com α ≈ 0,55) |

## Degrau 6 — Bola contra bola
| Teste | Esperado |
|---|---|
| Choque frontal de bolas iguais, e = 1 | troca total de velocidades |
| Choque oblíquo de massas iguais, e = 1, μ = 0 | saídas a 90° |
| Basquete + tênis empilhadas | P51: cinemática ideal discutida, mas parâmetros numéricos de deformação/força de colisão real não localizados. Comparar somente com a teoria ideal de Kajiyama (e=1) e não apresentar 2,65/2,29 como dados medidos. |
| Conservação do momento linear | Σ m·v antes = depois (sem paredes), exato |

## Degrau 7 — Pressão variável
| Teste | Esperado |
|---|---|
| e(p) | decresce monotonicamente com p |
| t_c(p) | ≈ `∝ 1/√p` enquanto a pressão domina; satura quando a casca domina |
| δ_max(p) | cresce com p menor |
| p = nominal | reproduz o drop test do Degrau 3 |
| Temperatura (opcional) | futebol a 0 °C: p_man cai de 0,80 para ~0,68 bar e quica menos |

## Validação apenas com dados externos publicados
Os parâmetros e critérios de validação devem vir de regulamentos, artigos, relatórios técnicos ou vídeos públicos de ensaios. Não se pressupõe que o usuário faça medições próprias. Para cada resultado externo, registrar a bola/amostra, alvo, método, velocidade ou altura, pressão, temperatura, unidade e incerteza. Vídeos podem fornecer estimativas cinemáticas quando escala e frequência de quadros são conhecidas; não substituem dados de força, pressão interna ou propriedades do material que não estejam visíveis.

Quando não houver medição externa comparável, marcar a grandeza como **sem dado publicado localizado** ou como hipótese de modelo; não preencher a lacuna com um experimento do usuário.

## Tabela final "calculado × publicado"
Será preenchida na Etapa 3, quando o solver rodar. Critério: divergência acima de ~15 % em qualquer linha é investigada antes de avançar de degrau.

| Bola | Grandeza | Publicado | Calculado (fórmula) | Simulado | Δ |
|---|---|---|---|---|---|
| Futebol | t_c | 8–10 ms | 8,8 ms | — | — |
| Tênis | t_c | 4–5 ms | 4,8 ms | — | — |
| Tênis | rebote de 254 cm | 135–147 cm | — | — | — |
| Pingue-pongue | v após 3 m de queda | — | 6,54 m/s (C_d = 0,40) | — | — |
| Pingue-pongue | t_c em base rígida | 0,66–0,87 ms | 0,78 ms (Reissner) | — | — |
| Pingue-pongue | força no início da flambagem | 40–60 N a 5,5 m/s | 60 N | — | — |
| Futebol 0,8 bar | rebote de 2 m | 135–155 cm | — | — | — |
| Basquete | rebote de 1,80 m | 1035–1085 mm | — | — | — |
| … | … | … | … | … | … |
