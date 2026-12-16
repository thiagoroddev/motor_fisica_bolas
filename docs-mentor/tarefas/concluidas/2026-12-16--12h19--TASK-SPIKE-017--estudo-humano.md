# TASK-SPIKE-017 · E11 F2c parte A · Godot igual ao app Bevy no visual e nos controles: painel completo com os nomes do Bevy e ajustes de valor, cenário, tema claro e escuro, câmeras F1 a F4 e livre, barra e painéis animados, painel de Desempenho e calibração dos valores padrão

## A resposta
A Godot 4.8 (Forward+ no desktop e canvas_items para UI responsiva) alcança paridade visual e de controles com o app Bevy no contrato v4: mesmos presets (`minima`, `media`, `alta`), ajustes de valor (`−`/`+`), temas escuro/claro completos, modo `Só Chão`, painel de Desempenho `[F]`, câmeras `F1`/`0`/`X`/`Shift+X` + órbita livre e calibração fotométrica via `comparar.mjs` (`-0.28%` no escuro e `-5.52%` no claro).

## O que foi descartado
Foi descartado o uso dos `.glb` antigos do laboratório E2 e o contrato v2/v3 na Godot; sobrevive o projeto da Godot atualizado em `benchmark/engines/godot/` com `preparar.mjs` copiando `globo_stresa_th.glb`, `estudio_tv.glb` e `painel.json` v4, mais `calibracao.godot` em `benchmark/contrato/painel.json`.

## A tarefa que isto destrava
TASK-SPIKE-021

## Desfecho e Validacao Real
Exportação Linux (`e11-godot.x86_64`) limpa sem erros de GDScript, comparação fotométrica contra o Bevy validada com `comparar.mjs`, `node --test benchmark/registro.test.mjs` (`9/9`) e os 5 gates do mentor aprovados (`tipos`, `lint`, `testes`, `build`, `determinismo`). Aprovado pelo mantenedor para seguir para a `TASK-SPIKE-021`.
