# TASK-BG-001 · Câmera lenta e atalhos de símbolo não respondem no teclado ABNT2 e no numérico

<!-- mentor:plano:inicio -->
## Plano aprovado (Portão 1 · 25/10/2026)

**Pedido original:** “então implemente logo a camera lenta e corrija tudo isso que falta de teclas numa tarefa”; durante o planejamento: “a letra C não ativa/desativa camera lenta”; aprovação: “ok tarefa autorizada”. A aprovação foi lida como o plano descrito, com o `C` alternando 1x e ¼; reversível se o mantenedor preferir.

**Problema:** o mantenedor não consegue usar a câmera lenta no protótipo, por três motivos: (1) no protótipo, `C` liga a câmera que segue a bola, enquanto nos spikes `C` alterna 1x e ¼; (2) as teclas são lidas pela posição física do teclado americano — no ABNT2, `[` e `]` (pressão) caem nas teclas `´` e `[`, e o `-` e o `+` do teclado numérico não fazem nada; (3) o HUD mostra a velocidade no meio de uma linha longa. As duas execuções do mantenedor em 25/10 ficaram o tempo todo em escala 1x.

**O que muda:**
1. `src/main.rs`: sistema novo de atalhos por caractere (`ButtonInput<Key>`, que respeita o layout ativo): `-` reduz e `+`/`=` aumenta a velocidade (fileira principal e teclado numérico); `[`/`]` ajustam a pressão. A lógica fica numa função pura testável; os quatro ramos antigos por posição física saem da função de entrada. `C` passa a alternar 1x e ¼, igual aos spikes; a câmera que segue a bola passa para a tecla `8`, a única tecla de número livre. O HUD mostra a velocidade no topo.
2. Testes unitários: `-` divide a escala até 1/16; `+` e `=` dobram até 2x; `C` alterna 1x e ¼; `[` e `]` mudam a pressão dentro dos limites.
3. `README.md`: mapa de teclas atualizado (`C`, `-`/`+` com teclado numérico, `8`).

**Critérios de aceite:** gates do produto passam; os testes acima passam; validação manual no ABNT2: `C`, `-` e `+` (fileira e numérico) mudam a velocidade no HUD, e `[`/`]` mudam a pressão; o JSONL de telemetria registra escala diferente de 1x, o que também cobre a amostra dispensada na TASK-CHORE-004.

**Riscos:** quem usava `C` para a câmera seguir a bola precisa aprender o `8`; teclas mortas do ABNT2 (`´`, `~`) não geram caractere, mas nenhum atalho novo depende delas.

**Alternativas:** só acrescentar `NumpadSubtract`/`NumpadAdd` (não resolve `[`/`]` no ABNT2); mapa de teclas configurável (grande demais para o pedido).

**Proporcionalidade:** pediram câmera lenta funcionando e as teclas que faltam; proponho um sistema pequeno com uma função testada, a troca do `C`, uma linha no HUD e o README. Nada de mecânica nova nem controles de tornozelo.

**Decisões aplicáveis:** `bevy.md` (física no `FixedUpdate`; a escala só muda o `dt`, como hoje) e `rust.md`.

**Habilidades:** `ui-design` (atalhos e HUD) e `test-design`.

**Avaliação:** tamanho P, complexidade baixa; perfil geral, esforço médio. Exige validação manual porque mexe na interface.

**Varredura obrigatória:** nada novo.
<!-- mentor:plano:fim -->

## Decisoes tomadas
- Atalhos de símbolo (`-`, `+`, `=`, `[`, `]`) lidos por `ButtonInput<Key>` (caractere do layout ativo) num sistema próprio, `handle_character_shortcuts`, com a regra numa função pura (`apply_character_shortcuts`); letras, números e teclas de função seguem por `KeyCode` (posição física).
- `C` alterna 1x e 0,25x (`toggle_slow_motion`); qualquer escala diferente de 1x volta para 1x. A câmera que segue a bola foi para `8`.
- HUD em ASCII, como o restante do texto: “Velocidade [C: 1x/0.25x | - / +]: 0.25x  << CAMERA LENTA >>” na segunda linha.

## O que nao foi feito, e por que
Nenhum mapa de teclas configurável e nenhum controle novo de mecânica; os spikes não mudaram (`C` já alternava a velocidade lá).

## Testes de descoberta
Seis testes unitários novos em `src/main.rs` (`tests::*`): `-` até 1/16, `+`/`=` até 2x, colchetes dentro de 0,20–1,50 bar, `C` entre 1x e ¼, caractere sem atalho não muda nada e a escala responde mesmo sem bola. Suíte: 26 testes. Abertura curta da janela sem erro.

## Aprendizados
- Bevy expõe duas leituras de teclado: `ButtonInput<KeyCode>` (posição física, nomes do layout americano) e `ButtonInput<Key>` (caractere do layout ativo). Atalhos de símbolo devem usar o caractere; teclas posicionais (letras de movimento) podem seguir a posição.
- Atalho que existe mas não aparece no lugar certo do HUD é, na prática, inexistente para quem usa: o mantenedor não sabia da câmera lenta do protótipo.

## Roteiro Sugerido de Validacao Manual (Usuario)
1. Na raiz, `cargo run`. Confira a segunda linha do HUD: “Velocidade [...]: 1.00x”.
2. Espaço para lançar. `C` muda para 0.25x com “<< CAMERA LENTA >>”; `C` de novo volta para 1.00x.
3. `-` ao lado do `0` e `-` do teclado numérico reduzem (0.50x, 0.25x...); `+`/`=` e `+` do numérico aumentam até 2.00x.
4. `[` e `]` do seu teclado mudam a “Pressao Interna” no HUD.
5. `8` liga e desliga “Camera Seguir Bola”.
6. Antes de fechar, `P` para pausar (evita o autosave em `telemetry/`). O JSONL impresso no terminal deve registrar `time_scale` diferente de 1.

## Desfecho e Validacao Real
A câmera lenta do protótipo passou a ser alcançável no teclado ABNT2 do mantenedor: `C` alterna 1x e 0,25x, como nos spikes; `-` e `+`/`=` (fileira principal e teclado numérico) mudam a velocidade em passos de 1/16 a 2x; `[` e `]` mudam a pressão; `8` liga a câmera que segue a bola. A velocidade aparece na segunda linha do HUD, com aviso de câmera lenta. O mantenedor validou todos os atalhos, e o JSONL da sessão registrou escalas de 0,0625 a 1, o que também cobre a amostra de câmera lenta dispensada na TASK-CHORE-004.

Armadilha: na sessão de validação a bola parou e o autosave sobrescreveu `telemetry/latest_run.json`, `session_history.jsonl` e `impacts_latest.csv`, que são versionados; ficaram fora do commit até decisão do mantenedor.

Gates: tipos, lint, testes (26, com 6 novos) e build aprovados por `node mentor.mjs task gates TASK-BG-001`. Critérios 0–3 evidenciados; validação manual aprovada.

Varredura obrigatória: segurança, nada novo (`RUSTSEC-2026-0344` segue sem decisão); dados pessoais, nada; performance, um sistema leve a mais por quadro; requisitos, nada contradito; gates, executaram de fato.

```json mentor:memoria
{
  "resultado": "Câmera lenta e atalhos de símbolo funcionando no teclado ABNT2 e no numérico: C alterna 1x e 0,25x, -/+ em passos, [/] na pressão, 8 para a câmera que segue a bola; velocidade em destaque no HUD.",
  "aprendizados": [
    "Atalhos de símbolo em Bevy devem usar ButtonInput<Key> (caractere do layout), não KeyCode (posição física americana).",
    "Validar no teclado real do mantenedor: o layout ABNT2 desloca colchetes e o numérico não gera KeyCode::Minus.",
    "Sessões de validação do protótipo disparam o autosave em telemetry/; pausar antes de a bola parar."
  ],
  "limites_conhecidos": [
    "Teclas mortas do ABNT2 não geram caractere; nenhum atalho depende delas.",
    "Letras, números e teclas de função seguem a posição física."
  ]
}
```
