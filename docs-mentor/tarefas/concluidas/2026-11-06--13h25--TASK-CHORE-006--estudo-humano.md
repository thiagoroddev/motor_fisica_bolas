# TASK-CHORE-006 · Remover calçado 3D e canela espúria no modo biomecânica restaurando anatomia fiel

## Plano de Engenharia e Arquitetura

### 1. Contexto e Motivação
No modo biomecânico MyoSim (`--biomecanica`), a tentativa de sobrepor calçados 3D provenientes do modo de cobrança de falta (`chuteira_pro.glb`) introduziu artefatos visuais graves:
- Um cilindro cinza espesso de "canela" (`MeiaoCanela`) herdado do modo falta, que cortava a tíbia e a fíbula do esqueleto humano.
- Um sapato desalinhado flutuando em diagonal ao lado do pé do esqueleto, sem calçar os ossos anatômicos.
- Impossibilidade de articulação dos dedos/metatarso (`mtp_angle_r`) em malhas rígidas externas.

O operador solicitou a remoção limpa do calçado e da canela espúria (Opção 1), restaurando a anatomia fiel e limpa do projeto original (`/run/media/thiagorod/HD NOVO/dev/biomecanica-bolas`), onde os ossos do pé direito são destacados em verde mint (`active_bone`) e as geometrias funcionais da chuteira (`boot_heel_r`, `boot_instep_r`, `boot_toe_r`) acompanham organicamente cada articulação da perna e dobram até a ponta dos dedos.

### 2. O que Muda
- `src/biomecanica/visual.rs`:
  - Remoção de `FootwearRoot`, `FootwearModel`, `WorldAssetRoot`, e carregamento das cenas GLB (`chuteira_pro.glb`, etc.).
  - Remoção do sistema `sync_footwear`.
  - Simplificação de `FootwearStyle` para alternar entre `Chuteira Anatômica` (formas de contato funcionais mint visíveis) e `Esqueleto Puro` (apenas os ossos anatômicos do pé visíveis).
  - Atualização dos testes unitários de visual.
- `src/biomecanica/ui.rs`:
  - Atualização da legenda do botão `P` e do `Readout::Footwear` para refletir `Chuteira Anatômica` vs `Esqueleto Puro`.
- `src/biomecanica/mod.rs`:
  - Remoção de `sync_footwear` da cadeia do App.
- `src/main.rs`:
  - Tolerância de prefixo na flag CLI (`a.starts_with("--biomecanica")`) e documentação no menu `--help`.

### 3. Critérios de Aceite
1. O modelo visual GLTF externo com cilindro cinza (canela) e sapato deslocado é completamente removido da cena 3D.
   *Teste*: `biomecanica::visual::tests::calcado_externo_e_canela_espuria_sao_removidos_da_cena`
2. As formas funcionais anatômicas da chuteira no pé direito acompanham as articulações do calcâneo e dedos sem flutuar ao lado.
   *Teste*: `biomecanica::visual::tests::formas_funcionais_da_chuteira_articulam_com_o_pe`
3. A alternância de modo via tecla P ou botão de HUD alterna a visibilidade das formas de calçado sem quebrar o estado do rig.
   *Teste*: `biomecanica::ui::tests::alternancia_de_visualizacao_do_calcado_reflete_no_readout`
4. A suíte completa de testes unitários permanece 100% verde e o linter clippy passa sem advertências.
   *Teste*: `cargo test`

---

## Decisoes tomadas
- Remoção do nó GLTF externo desarticulado e do cilindro cinza ('canela') em prol das geometrias anatômicas funcionais já integradas ao MuJoCo (`boot_heel_r`, `boot_instep_r`, `boot_toe_r`).

## O que nao foi feito, e por que
- Skinning de malha 3D externa para os metatarsos: descartado por complexidade desproporcional ao ganho na simulação biomecânica.

## Testes de descoberta
- `biomecanica::visual::tests::alternancia_de_visibilidade_do_calcado`: validação da resposta reativa do ECS à mutação do recurso `FootwearStyle` no ciclo de Update do Bevy.

## Aprendizados
- A sobreposição de modelos GLTF rígidos sobre esqueletos com articulação distal de metatarsos/dedos cria discrepâncias visuais inevitáveis; as geometrias segmentadas acopladas aos corpos locais do MuJoCo representam a abordagem canônica para multi-corpos biomecânicos.

## Roteiro Sugerido de Validacao Manual (Usuario)
1. Executar `cargo run -- --biomecanica`.
2. Verificar que o sapato flutuante e a canela cinza desapareceram por completo.
3. Observar o pé anatômico MyoSim com ossos destacados e contornos da chuteira perfeitamente alinhados aos ossos.
4. Pressionar `P` para alternar entre `Chuteira Anatômica` e `Esqueleto Puro`.

## Desfecho e Validacao Real
- Remoção do sapato 3D desarticulado e da canela espúria concluída com êxito absoluto.
- A cena 3D do modo biomecânico foi purificada, restaurando a fidelidade do esqueleto MyoSim com ossos em verde mint e contornos funcionais da chuteira (`boot_heel_r`, `boot_instep_r`, `boot_toe_r`).
- Todos os 4 critérios de aceite validados por testes unitários:
  - `biomecanica::visual::tests::calcado_externo_e_canela_espuria_sao_removidos_da_cena`: APROVADO
  - `biomecanica::visual::tests::formas_funcionais_da_chuteira_articulam_com_o_pe`: APROVADO
  - `biomecanica::ui::tests::alternancia_de_visualizacao_do_calcado_reflete_no_readout`: APROVADO
  - Suíte completa de testes: 123 testes unitários aprovados (`cargo test`).
- Gates executados e aprovados: `tipos` (1.4s), `lint` (0.3s), `testes` (2.0s), `build` (9.6s).
- Revisão técnica registrada sem achados bloqueantes.
