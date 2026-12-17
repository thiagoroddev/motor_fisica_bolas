# TASK-SPIKE-016 · E11 F2b · Godot 4.8 na web: exportação Compatibility com a GDExtension em wasm32-unknown-emscripten, painel e medida

## A resposta
Sim: a Godot 4.8 exporta e executa no navegador em `gl_compatibility` (WebGL2) com a GDExtension `fisica_godot` em `wasm32-unknown-emscripten` (`-pthread` + `-sSIDE_MODULE=2` via `nightly` + `-Zbuild-std`), mantendo `SharedArrayBuffer` (COOP/COEP do `servir.mjs`), determinismo bit a bit (`digest_ok = true`), 1..7 globos, CAM 2/TVs, placar animado, áudio desbloqueado após gesto e gravação via `POST /medida`.

## O que foi descartado
Foi descartado o fallback single-thread (`web_dlink_nothreads_release` / `experimental-wasm-nothreads`), pois o caminho multi-thread com pthreads compilou e validou no Chrome sem esperas de física (`esperas = 0`, `r ≈ 0.43`). Sobrevivem no repositório os ajustes em `Cargo.toml`, `preparar.mjs --web`, `fisica.gdextension`, `project.godot`, `export_presets.cfg` e scripts GDScript (`efeitos.gd`, `principal.gd`, `painel.gd`, `medida.gd`), além das rodadas validadas em `benchmark/resultados/godot/web/`.

## A tarefa que isto destrava
TASK-SPIKE-018 (E11 F3a · Babylon.js com Worker) e as rodadas comparativas Web do E11.

## Desfecho e Validacao Real
- Armadilhas resolvidas: (1) `godot-core 0.5.6` falha no assert estático de alinhamento de `RustVariant` (8) vs `OpaqueVariant` (4) em alvos de 32 bits — resolvido habilitando `__variant-ffi-marshal` no alvo `wasm` e aplicando patch local de guarda em `target/lab-nativo/patch-godot-core` com `-Z lockfile-path` para preservar `Cargo.lock`; (2) criação de `FogVolume`/`FogMaterial` em `gl_compatibility` gerava erro de shader OpenGL — restrito a `forward_plus`; (3) `gl_compatibility` não aplica `CameraAttributesPractical` sobre `emission_intensity`, saturando LEDs/telão para branco — calibrado ganho emissivo padrão de `0.0002` nesse renderizador.
- Validação real do mantenedor no Chrome (`158.0.0.0`) via `http://127.0.0.1:8093/godot/index.html?preset=alta`: gravadas rodadas `1 globo` (`119.6 FPS`, travado em 120 Hz, `digest_ok: true`) e `7 globos` (`78.2 FPS`, com variação por câmera de `53.7 FPS` em `geral_frente` a `101.1 FPS` em `globo1_catraca`, `digest_ok: true`). Gates (`tipos`, `lint`, `testes`, `build`, `determinismo`) e `registro.test.mjs` (`9/9`) aprovados.
