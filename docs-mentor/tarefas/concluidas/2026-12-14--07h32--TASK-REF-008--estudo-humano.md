# TASK-REF-008 · Globo enxuto: tirar do gerador (ferramentas/blender/preparar_globo_th.py) os parafusos e porcas que vieram do addon (cerca de 60% dos 228 mil triângulos do globo), manter um .blend só como fonte, regerar o globo_stresa_th.glb, medir triângulos e FPS antes e depois e aposentar os .glb e scripts antigos do globo com confirmação

## Plano do Portão 1 (14/12/2026)

### O que a descoberta mostrou

- **O gerador reproduz o `.glb`.** `preparar_globo_th.py` com
  `globo3-catraca-completo-editato-th-2.8.1-atual.blend` gera o mesmo `.glb` do repositório: JSON idêntico,
  228.166 triângulos; o binário só difere por arredondamento (câmera da mesa, rodízios, motor).
- **Parafusos e porcas do addon: 131.216 triângulos (57,5%).**
  - `Bolt_juncao_acrilico_globo`: 12 parafusos de cabeça abaulada (12 mm, haste M6 com rosca modelada) na
    emenda das duas metades, a cada 30°, raio 0,363 m; cerca de 4.300 triângulos cada.
  - `nut_juncao_crilico_globo`: as 12 porcas sextavadas deles, do lado de trás.
  - `Bolt.001` a `Bolt.005`: 10 parafusos de 6 a 12 mm no pé do globo, onde ele se prende ao
    `suporte_principal_globo` e à `placa_reforco_suporte_principal`; cerca de 5.500 triângulos cada.
- **Nenhum é peça de encaixe.** Nenhum teste nem código Rust cita `Bolt`/`nut`; os colisores vêm de
  `assets/sorteio/globo_stresa.json`. O `pino_trava` fica como está.
- **Tirar não abre furo** (render com e sem). Os pinos `parafuso_flange_*` (28 triângulos cada) continuam na
  emenda, num anel mais para dentro.
- **Laterais cinzas do tubo:** dois postes de 8 × 24 × 391 mm nas pontas do `reservatorio`, 24 triângulos no
  material `estrutura`; o resto do tubo já era acrílico.
- **Achado de passagem:** `ENTRADA_PADRAO` apontava para `assets/sorteio/…2.8.1-atual.blend`, que não existe.

### Decisões do Portão 1

1. **Parafusos:** o mantenedor pediu cabeças de parafuso no lugar, "faz parte da aparência", com o mesmo
   material. Em vez de tirar, cada peça vira uma versão simples (alternativa b do plano).
2. **Tubo:** as 24 faces vão para `acrilico_das_pecas` (recomendação a; sem resposta contrária).
3. **Aposentar `.glb` e scripts antigos no git:** confirmado pelo mantenedor ("Sim, aposente"), depois da
   primeira entrega.
4. **`.blend` antigos fora do git:** sem confirmação; nada foi mexido.

### O que muda, arquivo por arquivo

- `[MODIFY] ferramentas/blender/preparar_globo_th.py`
  - `PARAFUSOS_DO_ADDON` e `simplificar_parafusos_do_addon()`, logo depois de remover os auxiliares: para
    cada parte solta de cada objeto, `_peca_de_revolucao()` acha o eixo por componentes principais (o
    autovalor que destoa dos outros dois), corta a malha em fatias de 0,25 mm ao longo do eixo (vértices da
    fatia e cruzamento das arestas com o meio dela), mede o raio máximo e se a seção é sextavada (raio no meio
    das faces a 0,87 do canto e contorno que se repete a cada 60°, em pelo menos 3 fatias seguidas),
    simplifica o perfil por Douglas-Peucker (0,3 mm) e monta anéis de 12 vértices (sextavado exato: cantos
    nos pares, meio das faces nos ímpares), com tampa nas pontas. O objeto, o nome, o material e a coleção
    ficam; só a malha muda.
  - `reservatorio_todo_em_acrilico()`, depois de `corrigir_materiais()`: faces de `estrutura` passam a
    `acrilico_das_pecas` e o slot vazio sai.
  - `auditar_geometria()`: teto de 120 mil triângulos no globo (`LIMITE_TRIANGULOS_GLOBO`), de 8 mil nos
    parafusos do addon (`LIMITE_TRIANGULOS_PARAFUSOS`) e nenhum `estrutura` no `reservatorio`.
  - `--entrada` obrigatório (`NOME_BLEND_FONTE` no lugar de `ENTRADA_PADRAO`), com mensagem que aponta o README.
- `[MODIFY] assets/sorteio/globo_stresa_th.glb`: regerado pelo gerador, nunca à mão.
- `[DELETE] assets/sorteio/globo_stresa.glb`, `globo_stresa_backup.glb`, `catraca_globo.glb`,
  `globo_stresa_catraca.glb`, `ferramentas/blender/globo_stresa.py`, `globo_stresa_catraca.py`: nenhum é
  carregado pelo app nem pelas engines; só os scripts antigos citavam os `.glb` antigos. O histórico do git
  os guarda.
- `[MODIFY] assets/sorteio/globo_stresa.json` (só `descricao`) e `docs-mentor/padroes-de-stack/blender.md`:
  deixam de apontar para o `globo_stresa.py`; o padrão passa a listar os nós animados de hoje (`roda_de_pas`,
  `agitador`, `travas`, `catraca_rotativa`, `pino_trava`) e o teto de triângulos.
- `[MODIFY] README.md`, seção "Modelo 3D do globo": `.blend` 2.8.1 como fonte única, `--entrada` obrigatório,
  parafusos simplificados no gerador, teto da auditoria.

### Alternativas consideradas

| Prática | Pegaria o caso? | Custo |
|---|---|---|
| Decimate do Blender | em parte: a rosca vira ruído e a cabeça perde a forma | baixo, resultado pior |
| **Proxy do perfil de revolução** (escolhida) | sim: as peças são de revolução | ~150 linhas no gerador |
| Instanciamento na GPU (`EXT_mesh_gpu_instancing`) | não: não reduz triângulos desenhados | extensão que nem toda engine lê |
| Normal map | não: o globo não usa textura e as cabeças têm relevo | bake e UV novos |

### Proporcionalidade, riscos, decisões e avaliação

- **Proporcionalidade:** pediram tirar os parafusos e pôr cabeças simples; a função lê o perfil de cada peça
  em vez de digitar medidas de 3 tipos de cabeça e de porca, o que teria o mesmo tamanho e seria menos fiel.
  O teto de triângulos (~15 linhas) existe para o ganho não voltar sem ninguém ver.
- **Riscos:** peça do addon que não fosse de revolução sairia deformada (conferido por render das 34 peças);
  o `.blend` fonte fica fora do git (o gerador exige `--entrada`).
- **Dependências novas:** nenhuma (o `numpy` vem com o Blender).
- **Decisões aplicáveis:** gerador único, nunca editar o `.glb` à mão (CLAUDE.md e README); ADR-009 para onde
  mora cada documento.
- **Reuso:** o pipeline do gerador, o corte automático do anel de LED (`abrir_folgas_neon`), o padrão de
  orçamento de triângulos da auditoria (`LIMITE_TRIANGULOS_DETALHE_MOTOR`).
- **Avaliação:** planejamento P/M, execução P/M; complexidade baixa, dimensão dominante a validação (visual).

## Decisoes tomadas

- **Perfil por seção da malha, não só por vértices.** Na primeira versão, só com vértices, a porca saiu com
  380 triângulos: a parede lisa do sextavado não tem vértice no meio, e a fatia caía para o raio do furo,
  alternando entre 5,3 e 2,3 mm. Cruzar as arestas com o meio de cada fatia dá a seção verdadeira.
- **A rosca não é sextavado.** A hélice deixa a seção irregular (raio mínimo a 0,8 do máximo), e o primeiro
  critério a marcava como sextavada. O teste de período de 60° e a sequência mínima de 3 fatias separam os dois.
- **12 lados em toda peça,** para poder ligar anel redondo e anel sextavado na mesma peça (cabeça sextavada
  com arruela redonda) sem costura.

## O que nao foi feito, e por que

- **A fenda Phillips** das cabeças abauladas (1 a 2 mm) não foi reproduzida: só aparece em zoom extremo.
- **Arrumar os `.blend` antigos** em `Documentos-ubuntu/` (cerca de 40 versões fora do git): ato destrutivo
  sem confirmação; o README registra o 2.8.1 como fonte única.

## Testes de descoberta

- O teto da auditoria pegou a primeira versão (8.216 triângulos nos parafusos, limite 8.000) e mostrou o erro
  da rosca marcada como sextavada. Nenhum teste Rust novo: os que leem o `.glb` (pino, pistão, câmera da mesa)
  já cobrem os nós que o app usa.

## Aprendizados

- Peças de addon de parafusos (rosca modelada) custam milhares de triângulos por parafuso de 6 mm; num asset
  que se repete na cena, vale trocar por perfil de revolução já na importação.
- O `.glb` regerado tem o mesmo JSON a cada rodada; o binário varia só por arredondamento, então comparar
  pelo JSON é o jeito de ver se a geração é reproduzível.

## Roteiro Sugerido de Validacao Manual (Usuario)

1. **Antes**, na main (globo antigo):

   ```bash
   cargo run --release -- --sorteio
   ```

2. **Depois**, neste worktree (globo novo):

   ```bash
   cargo run --release --manifest-path /run/media/thiagorod/HD-Ubuntu/repo-meus-ubuntu/motor_fisica_bolas/.claude/worktrees/infallible-tu-7165e5/Cargo.toml -- --sorteio
   ```

3. Nos dois: E até 6 globos, F1, preset Alta no painel G, F9 para o desempenho; anotar o FPS médio depois
   de uns 10 s parado na mesma câmera.
4. No depois, de perto (câmera livre): a emenda das duas metades (12 parafusos de cabeça abaulada na frente e
   porcas sextavadas atrás), o pé do globo no suporte (parafusos sextavados e abaulados) e o tubo das bolas
   sorteadas, agora sem as laterais cinzas.

## Desfecho e Validacao Real

- **Triângulos do globo:** 228.166 → 102.022 (−55,3%). Parafusos e porcas do addon: 131.216 → 5.072
  (34 peças: emenda 1.968 + porcas 1.680; pé 280 + 280 + 280 + 256 + 328). Primitivas 131 → 130 (sai o
  `estrutura` do `reservatorio`). Arquivo: 10,6 MB → 3,7 MB.
- **Auditoria do gerador:** verde, com o anel de LED da emenda cortado nas mesmas 112 faces de antes (em volta
  do `Bolt.004`).
- **Render antes/depois** (workbench, importando os dois `.glb`): cabeças e porcas no mesmo lugar, tamanho e
  cor; tubo todo em acrílico.
- **Gates** (`node mentor.mjs task gates TASK-REF-008`): tipos, lint, testes (283 passaram, entre eles os
  que leem o `.glb`: `pino_desenhado_coincide_com_o_colisor`, `pistao_acompanha_o_pino_da_catraca`,
  `pivo_da_camera_coincide_com_o_no_do_glb`, `cabeca_da_camera_aponta_para_a_catraca`), build e determinismo
  aprovados. Armadilha: a primeira rodada estourou os 300 s do gate de testes só compilando o worktree a frio;
  depois de um `cargo test --no-run`, os testes rodaram em 56 s.
- **FPS:** não medido no fechamento. O mantenedor autorizou fechar e commitar antes da medida (14/12/2026); o roteiro acima fica para medir antes e depois no app.

## Revisão leve (feita logo depois do fechamento)

O `task finalizar` avisou que faltava a revisão leve, e o `task revisar --registrar` só aceita tarefa aberta;
ela ficou registrada aqui. Escopo: o diff do gerador, o `.glb` regerado, a remoção dos `.glb` e scripts antigos
e os três documentos ajustados.

- **Observação · `_eixo_de_revolucao`:** uma parte solta com menos de 3 pontos não colineares daria eixo NaN.
  Descartado: as peças do addon são sólidos de milhares de vértices, e a auditoria falha alto se a malha sair
  errada.
- **Observação · `simplificar_parafusos_do_addon`:** a malha original de cada parafuso fica órfã na cena em
  memória. Descartado: o exportador só leva malhas ligadas a objetos e o `.blend` fonte não é salvo.
- **Não conferido:** aparência no app e FPS (roteiro acima, com o mantenedor); o clippy não confere Python.
