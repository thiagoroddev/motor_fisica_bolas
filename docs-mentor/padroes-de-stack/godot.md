# godot

Papel no projeto: engine do benchmark do E11 (`benchmark/engines/godot/`), candidata a referência das
engines nativas pela seção 14 do planejamento · Versão: Godot 4.8 stable, GDScript, física pela
GDExtension `fisica_godot` (gdext 0.5.6, `api-4-7`). Escrito na TASK-SPIKE-020 a partir do código da
012 e da 019; aguarda aprovação do mantenedor.

## Decidido

- Renderizador por plataforma: Forward+ no desktop, Mobile no Android, Compatibility na web (016).
- O que um renderizador não tem vai para `Efeitos.indisponiveis()` e para o registro da rodada; não
  aparece no painel.
- Assets, bibliotecas e exportações não são versionados: `node benchmark/engines/godot/preparar.mjs`
  os refaz (`--android`, `--exportar`).
- `projeto/painel.json` é cópia do `benchmark/contrato/painel.json`: muda-se o contrato e roda-se o
  `preparar.mjs`, nunca a cópia.
- O painel mostra a configuração só se `tem.godot` é `true`, se ela está em `Efeitos.IMPLEMENTADAS` e
  se o renderizador a tem.
- Ações do contrato só quando estão em `ACOES_IMPLEMENTADAS` (`painel.gd`). As teclas vêm do contrato,
  por `physical_keycode`; ação com várias teclas vira uma ação por tecla (`camera_1` a `camera_4`).
- Preset fixa todas as configurações visíveis: `"padrao"` deixa o valor da cena, `"melhor"` resolve
  por `aa_melhor.godot[renderizador]`.
- Toda rodada grava `configuracao.versao_contrato`.
- A física é chamada pela GDExtension, nunca reescrita em GDScript (ADR-008).

## Por quê

- **Cópia do contrato:** o `res://` só lê dentro do projeto. Editar a cópia faz a Godot divergir das
  outras engines sem aviso.
- **Uma ação por tecla:** o `InputMap` da Godot liga a ação a eventos, sem índice. F1 a F4 precisam
  saber qual câmera escolher.

## Não usamos

- TAA fora do Forward+: o Mobile cai para MSAA.
- Ajustes da Godot que não estão no contrato, fora do grupo "Só nesta engine".

## Revisar quando

- A TASK-SPIKE-017 calibrar os valores e implementar tema, forças e a câmera Palco.
- A TASK-SPIKE-016 levar a Godot para a web.
