# TASK-RF-043 — Normalizar malha e materiais das placas laterais de acrilico da catraca, acrilico_denso na cadeira e colisor real do pino_trava

## Plano de Engenharia (Portao 1 + Replanejamento aprovados)

### Causas raiz identificadas
1. **Riscos diagonais e fatias radiais em `placa-lateral`:**
   - A heuristica `min(arestas) < 0.009` pintava 83% dos triangulos planos como `bordas_do_acrilico`.
   - Mesmo apos corrigir a classificacao de borda, `recalc_face_normals` (afetado pelas 12 arestas nao-manifold originais) deixou **36 triangulos das faces planas YZ com normal invertida** (ex.: 15 em `x = +0.0404` apontando `-X` em vez de `+X`), produzindo fatias claras/escuras sob `AlphaMode::Blend`.
2. **Cadeira central quase invisivel:**
   - `cadeira` usava `acrilico_calha` (`Alpha 0.30`), sumindo diante do fundo claro/ciano.
3. **Bola parando no ar antes do pino-trava:**
   - O pino visual real no GLB (`pino-trava-bola-caixa-coletara-principal`) mede **Ø 4,34 mm × altura 17,24 mm** (topo em `y = 0,7238 m`, `z = 0,3364 m`), enquanto o colisor em `src/physics/globe.rs` e `assets/sorteio/globo_stresa.json` era um paredao de **36 mm × 58 mm** (topo em `y = 0,762 m` e `rounding = 0,003`).

### Escopo e arquivos alterados
- `ferramentas/blender/preparar_globo_th.py` e `assets/sorteio/globo_stresa_th.glb`:
  - Normalizacao `bmesh` em `placa-lateral`, `cadeira` e `caixa-coletara-principal` (`remove_doubles(1e-5)`, `dissolve_degenerate(1e-5)`, remocao de faces `< 1e-8`, `dissolve_limit(1°)`, classificacao real de chapa vs borda, `split_edges(> 30°)`, `triangulate(BEAUTY)`).
  - Orientacao explicita para fora + `smooth = False` em 100% dos triangulos planos YZ de `placa-lateral` (36 normais corrigidas) e `cadeira` (3 normais corrigidas).
  - Criacao do material dedicado `acrilico_denso` (`Base Color (0.72, 0.83, 0.94)`, `Alpha 0.62`, `Roughness 0.22`, `Coat 0.55`, `IOR 1.49`) aplicado na `cadeira`, e ajuste fino de `acrilico_calha` (`Alpha 0.34`) e `bordas_do_acrilico` (`Alpha 0.74`).
- `assets/sorteio/globo_stresa.json` e `src/physics/globe.rs`:
  - `y_pino_topo_m: 0.7238`, `curso_pino_m: 0.020`, `pino_r = 0.00217`, `pino_meia_h = 0.00645`, `half_extents: (0.0, 0.00645, 0.0)` — fronteira analitica cilindrica 1:1 com o pino visual (`DIR-ADR-006-01`).

## Desfecho e Validacao Real

- **Blender:** `[TASK-RF-043] placa-lateral: 889 tris limpos, 288 regioes de borda, 36 normais planas corrigidas, 0 degeneradas` | `cadeira: 386 tris limpos, 6 regioes de borda, 3 normais planas corrigidas, 0 degeneradas` | `caixa-coletara-principal: 468 tris limpos, 0 degeneradas`.
- **Fisica (`src/physics/globe.rs` + `src/sorteio/`):** `cargo test globe` (`24 passed; 0 failed`) e `cargo test sorteio` (`39 passed; 0 failed`) confirmam que o pino cilindrico real de Ø `4,34 mm × 17,24 mm` detem todas as bolas sorteadas e recolhe perfeitamente para o zig-zag.
- **Visual (`--release`):** `rf043-placa-lateral-macro.png`, `rf043-catraca-frontal.png` e `rf043-pino-colisor.png` confirmam `placa-lateral` 100% lisa sem fatias radiais, `cadeira` claramente legivel em `acrilico_denso` e colisor F8 do pino perfeitamente alinhado 1:1 ao pino metalico.

### Achados fora do escopo (lista fechada)
- Nenhum achado de seguranca, dado pessoal, requisito contradito ou gate vazio.

```json mentor:memoria
{
  "resultado": "Concluido: 36 normais planas invertidas corrigidas em placa-lateral (zerando fatias radiais), material acrilico_denso (Alpha 0.62) aplicado a cadeira central para leitura clara do formato 3D, e colisor de pino_trava alinhado 1:1 ao pino real (Ø 4.34 mm x 17.24 mm) com 24/24 testes de globe e 39/39 de sorteio aprovados.",
  "aprendizados": [
    "Em malhas com arestas nao-manifold, `bmesh.ops.recalc_face_normals` pode deixar subconjuntos de triangulos planos invertidos; em chapas alinhadas a um eixo (como placa-lateral em YZ), forcar o sinal explicito da normal por plano X apos a triangulacao garante 100% de uniformidade sob AlphaMode::Blend.",
    "Usar `acrilico_denso` (Alpha 0.62, Roughness 0.22) em pecas volumetricas centrais (`cadeira`) separa visualmente a geometria interna das chapas externas (`acrilico_calha`, Alpha 0.34).",
    "Um cilindro analitico fino (`Ø 4.34 mm x 17.24 mm`, topo 15 mm acima da base da bola de 50 mm) e suficiente para parar a bola na calha em V sem gerar batente invisivel."
  ],
  "armadilhas": [
    "Nunca classificar faces de borda cortada por `min(arestas)` em malhas trianguladas curvas; usar orientacao + largura efetiva apos `dissolve_limit`."
  ],
  "limites_conhecidos": [
    "O colisor do pino agora reflete o tamanho real (17.24 mm); caso a inclinacao da calha ou a velocidade de chegada seja aumentada no futuro, revalidar que bolas quicando nao passem por cima do topo em y = 0.7238 m."
  ]
}
```
