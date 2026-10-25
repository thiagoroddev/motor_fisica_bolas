# Casos de validação · TASK-SPIKE-001

A comparação visual foi executada pelo mantenedor em 22/10/2026. A tabela registra o que foi observado; casos não mostrados nas capturas nem relatados continuam pendentes.

| ID | Caso visual/interativo | O que observar | Avian | Rapier |
|---|---|---|---|---|
| V0 | Abre a janela e mostra o rig, piso, bola e HUD | A cena está enquadrada, legível e sem erro visível? | Parcial: janela abriu; a avaliação geral reprovou a legibilidade do movimento | Parcial: janela abriu; a avaliação geral reprovou a legibilidade do movimento |
| V1 | Nenhuma entrada | A perna de chute fica sem levantar/preparar? O tronco e a perna de apoio reagem? | Não isolado: o relato da versão v1 aponta queda, sem confirmar cenário sem entrada | Não isolado: as capturas mostram queda; não confirmam cenário sem entrada |
| V2 | `Q` e `W` separadamente | Coxa recua e joelho flexiona de modo claramente independente? | Não isolado: a versão v2 foi considerada confusa, sem confirmar teste separado de `Q` e `W` | Não isolado: a versão v2 foi considerada confusa, sem confirmar teste separado de `Q` e `W` |
| V3 | `E` e `S` | O movimento para frente/estender é legível e depende do tempo de pressão? | Pendente | Pendente |
| V4 | `A`/`D` e setas | Abertura lateral e inclinação do tronco são visíveis e controláveis? | Pendente | Pendente |
| V5 | Contato na execução `contact` | O pé acerta a bola, a trajetória responde à direção do contato e o corpo recebe reação? | Reprovado: contador de contatos válidos permaneceu em zero | Reprovado: contador de contatos válidos permaneceu em zero |
| V6 | Câmera lenta e reinício | A câmera lenta permite ler o movimento e `R` reinicia sem travar? | Pendente | Pendente |

## Observações do mantenedor · 22/10/2026

- O mantenedor confirmou que as duas janelas abriram (“v0 - sim”), mas considerou o experimento inadequado para avaliar a mecânica pretendida.
- Em ambos, o corpo cai e a perna recua; o intervalo de cinco segundos foi curto demais para distinguir qual articulação/“músculo” se movia.
- Os controles foram considerados confusos. No Rapier, o tronco aparentou flutuar em relação ao restante do rig.
- Nos dois screenshots do modo iniciado com `contact`/`--contact`, não houve contato visível; as capturas mostram `contatos válidos: 0`.
- O experimento considerado útil pelo mantenedor deve mostrar o corpo em pé executando o chute, com apenas a perna direita controlável.
- Preferência para continuar: pendente.
- Problemas de execução/ambiente: as janelas abriram; o problema observado é do desenho e do resultado do experimento, não da inicialização.

A validação numérica de compatibilidade e compilação não aprova os casos visuais acima. Os critérios de apoio/legibilidade e contato foram reprovados nos dois candidatos.

## Nova rodada · perna direita isolada · 22/10/2026

A tabela anterior preserva a reprovação do corpo livre. A rodada abaixo avalia a revisão solicitada pelo mantenedor, com referência fixa e somente a perna direita dinâmica. Os resultados visuais aguardam nova execução humana.

| ID | Caso | Avian | Rapier |
|---|---|---|---|
| N0 | Referência em pé; perna direita identificável por cores; somente ela é controlável | Pendente | Pendente |
| N1 | `Q/E` movem coxa laranja e `W/S` dobram/estendem canela azul de forma legível | Pendente | Pendente |
| N2 | `A/D` abrem/retornam a perna lateralmente | Pendente | Pendente |
| N3 | Sem temporizador: observar por mais de cinco segundos e continuar controlando | Pendente | Pendente |
| N4 | `C` alterna normal/lenta para perna e bola; `P` pausa; `R` restaura sem perder a velocidade escolhida | Pendente | Pendente |
| N5 | Pé alcança a bola e provoca trajetória visível; contador aumenta somente após impacto | Relatado pelo mantenedor: foi possível chutar; sem diferença perceptível entre candidatos | Relatado pelo mantenedor: foi possível chutar; sem diferença perceptível entre candidatos |

A cadeia tem limites articulares e tornozelo passivo; não modela músculos completos. O diagnóstico automatizado da nova montagem verifica física e controles, sem declarar a naturalidade ou a legibilidade aprovadas.


### Evidência auxiliar da nova montagem

O diagnóstico do mesmo rig passou em Avian e Rapier: base fixa, ausência de preparação sem entrada, `Q`/`W`, `A`/`D`, contato com a bola, continuidade além de cinco segundos, `C`/`P`/`R`. Check, clippy com `-D warnings` e build também passaram. N0–N4 ainda aguardam avaliação detalhada; N5 foi parcialmente confirmado pelo mantenedor, que relatou conseguir chutar a bola sem distinguir diferença entre candidatos. As referências integrais estão em `relatorio.md`.

## Observações do mantenedor · rodada com telemetria solicitada · 22/10/2026

- O mantenedor informou que os dois candidatos parecem iguais visualmente e que ambos chegaram a cerca de 15 FPS no máximo.
- Foi possível chutar a bola. A malha visível é a esfera branca simples do graybox, diferente das bolas visuais já existentes no protótipo; o código ainda usa o perfil `CANONICAL_FOOTBALL` do solver próprio para sua física. Isso não seleciona uma representação visual final.
- Não há controle para orientar o tornozelo/pé em rotação horizontal (trivela/chapado) ou vertical (peito/cavadinha). A junta atual é passiva. O mantenedor pediu que não sejam acrescentados outros movimentos nesta rodada; essa observação fica registrada sem virar implementação.
- N6 foi coletado nas duas janelas, em 1x e sem pausa: Avian 75,1 s/71 amostras; Rapier 39,9 s/37 amostras. Após os cinco segundos iniciais, o FPS mediano foi 9,51 no Avian e 13,66 no Rapier, com grandes oscilações no Rapier. Em ambos, o bloco medido de atuadores+física+contato ocupou cerca de 73–75% do tempo real. Builds debug; logs: `saida/telemetria-performance/avian-1792709705786-473952.jsonl` e `saida/telemetria-performance/rapier-1792709793013-490103.jsonl`. Não há timestamps de GPU; o restante do quadro não identifica renderer, driver ou espera FIFO.

| ID | Caso | Avian | Rapier |
|---|---|---|---|
| N6 | Comparar FPS/tempo de quadro, passos e duração de física/contato, perfil de build, resolução e adaptador gráfico | Coletado: 75,1 s; 71 amostras; FPS mediano 9,51; bloco medido 74,74% do tempo real | Coletado: 39,9 s; 37 amostras; FPS mediano 13,66; bloco medido 72,90% do tempo real |

A maior parcela identificada é o bloco medido de atuadores, física e contato. A análise completa e as faixas de FPS estão em `relatorio.md`. Como ambas as sessões eram build debug, sequenciais e sem log de teclas, e não há timestamp interno de GPU, a coleta não fecha comparação de desempenho em release nem identifica a origem específica do tempo restante.

## Rodada reconstruída · debug × release · 25/10/2026

O módulo comum foi reconstruído (ver `relatorio.md`). As verificações abaixo valem para o código novo; as observações de 22/10 se referem ao código perdido e ficam como histórico. O diagnóstico sem janela passou nas duas engines, em debug e release, e janelas curtas sem teclas abriram e gravaram telemetria. Nada disso aprova a avaliação visual.

| ID | Caso | Avian | Rapier |
|---|---|---|---|
| R0 | Janela 1480×920 mostra referência em pé, perna direita colorida, bola e HUD legível | Aprovado pelo mantenedor | Aprovado pelo mantenedor |
| R1 | `Q/E` movem a coxa e `W/S` dobram/estendem a canela de forma legível | Aprovado pelo mantenedor | Aprovado pelo mantenedor |
| R2 | `A/D` abrem e devolvem a perna | Reprovado na primeira rodada (“apenas alguns graus”); corrigido (sinal da torção e alvo 0,60 rad) e aprovado no reteste: “a perna abre para o lado e volta” | Reprovado na primeira rodada; aprovado no reteste (mesmo relato) |
| R3 | `C` alterna 1x/¼ para perna e bola; `P` pausa; `R` restaura mantendo a velocidade | Aprovado pelo mantenedor | Aprovado pelo mantenedor |
| R4 | Pé alcança a bola, trajetória visível, contador sobe só após o impacto | Aprovado pelo mantenedor | Aprovado pelo mantenedor |
| R5 | FPS em debug e em release com os comandos do roteiro, rodando 1x por pelo menos 10 s | Aprovado: release sem lag (119,8 FPS); debug sem otimização com lag (43,7 FPS); depois da TASK-CHORE-005, debug otimizado sem lag (119,8 FPS), confirmado pelo mantenedor | Aprovado: release sem lag (119,8 FPS); debug sem otimização com lag (27,5 FPS, mínimo 3,7); debug otimizado sem lag (119,7 FPS), confirmado pelo mantenedor |
