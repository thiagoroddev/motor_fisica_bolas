# TASK-RF-058 · Tampo da mesa do globo em cinza quase preto, para a calha de acrílico aparecer nas câmeras ampla e frontal

## Decisoes tomadas
- **Na fonte, em tarefa própria** (mantenedor, 13/12/2026): o tampo muda no gerador único
  (`ferramentas/blender/preparar_globo_th.py`) e o `.glb` é regerado, para o app, o Babylon e as engines
  do E11 receberem o mesmo tampo.
- **Material `tampo_mesa` reaproveitado:** o script já tinha esse material escuro, criado para contraste
  com os acrílicos e trocado pelo `plastico_perolado` na TASK-RF-056. Agora ele é cinza quase preto
  (0,012/0,013/0,015 linear), não metálico, rugosidade 0,32, verniz 0,60 com rugosidade 0,08. O
  `plastico_perolado` saiu do script.
- **Origem da malha documentada** (pedido do mantenedor): seção "Modelo 3D do globo" no `README.md`,
  bloco curto no `AGENTS.md` (sempre carregado) e o caminho do `.blend` na ficha do globo.

## O que nao foi feito, e por que
- **A Godot ainda clareia o tampo:** as luzes de área dela (AreaLight3D) iluminam demais. É calibração
  da F2a, não do material, e ficou como achado na TASK-SPIKE-012.

## Testes de descoberta
Nenhuma borda virou teste. A comparação do `.glb` novo com o anterior mostrou que só o material 16 mudou
(nome e números do tampo); no binário, só a triangulação de três quadriláteros do garfo da mini câmera
(`cam_mesa_garfo`) trocou de diagonal, com os mesmos vértices e o mesmo número de triângulos, e outras três
malhas só reordenaram índices.

## Aprendizados
- O `.blend` de entrada fica fora do git, em `HD-Ubuntu/Documentos-ubuntu/`; só foi achado pelo histórico
  das conversas. Agora está no `README.md` e no `AGENTS.md`.
- Superfície escura e brilhante em câmera rasante reflete o estúdio: o que decide se ela fica escura é a
  calibração das luzes de cada engine, não só a cor base.

## Roteiro Sugerido de Validacao Manual (Usuario)
1. Rodar o app pela pasta da tarefa (o build reaproveita o `target/` da raiz):
   `CARGO_TARGET_DIR=<raiz>/target cargo run --release -- --sorteio` em `../motor_fisica_bolas-wt/tampo`.
2. Conferir o tampo em F1 (três quartos) e F3 (frontal): cinza quase preto, a calha de acrílico visível por
   cima dele e o tampo distinto do suporte cinza.
3. Conferir a folha de comparação (app, Babylon e Godot) entregue no chat.

## Desfecho e Validacao Real
- **Validação manual (mantenedor, 13/12/2026):** aprovou o tampo escuro como padrão para todas as engines
  ("Escuro para todas"), depois de ver o app Bevy e o Babylon nas câmeras ampla e frontal (calha de acrílico
  visível) e de testar a Godot do E11 por conta própria: com o tampo novo, luzes de área desligadas, sombras e
  sombras de contato ligadas e bloom desligado, "está bom assim".
- **Comportamento observado:** no app, o tampo reflete o ciano dos LEDs e se separa do suporte cinza; no
  Babylon fica escuro com reflexo avermelhado do estúdio. Na Godot, com as luzes de área ligadas, o tampo
  continua claro (brilho 223 contra 124 sem elas, na câmera frontal do preset Média).
- **Armadilha:** a cor base escura não basta numa engine cujas luzes de área exageram; o ajuste da Godot
  (luzes de área e bloom nos presets) ficou como achado da TASK-SPIKE-012, que é onde mora o código dela.
- **Gates:** tipos, lint, testes, build e determinismo aprovados por `mentor task gates TASK-RF-058`.
