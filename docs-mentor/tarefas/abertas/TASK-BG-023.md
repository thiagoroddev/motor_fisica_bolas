# TASK-BG-023 · Comandos das engines do benchmark: README e ficha conferidos com o código, e o atalhos.mjs aceita engine sem desktop

## Plano

Origem: revisão de documentação pedida pelo mantenedor ("faça uma revisão de documentação, principalmente
relacionando os comandos atualizados pra rodar cada engine"), feita na main `16991b7` com a skill
`revisao-de-documentacao`, e o pedido seguinte: "ok faça as correções."

Achados da revisão e o que esta tarefa faz com cada um:

| # | Nível | Achado | Correção |
|---|---|---|---|
| 1 | Bloqueante | README manda `godot/preparar.mjs --android` e `--web`; no código a exportação só roda em `if (exportar)`, então só essas flags compilam a extensão e não regeram o APK nem a página | `--exportar --android` e `--exportar --web` na tabela e no passo do Android |
| 2 | Bloqueante (código) | `node benchmark/atalhos/atalhos.mjs` quebra com `ERR_INVALID_ARG_TYPE`: o Babylon tem `desktop: null` no `engines.json` | o laço pula a engine sem executável de desktop e avisa |
| 3 | Recomendação | tabela do README diz que a Godot exporta para `target/lab-nativo/` | saídas reais: `engines/godot/exportado/linux/` e `servidor/web/apk/e11-godot.apk`; `target/lab-nativo/` só para a extensão |
| 4 | Recomendação | o roteiro mede a Godot pelo editor (`godot --path …`) e deixa o exportado como alternativa; Unity e Unreal medem o executável final | executável exportado como comando do passo; o `godot --path` fica como depuração |
| 5 | Recomendação | a ficha do Benchmark de engines não cita `--tema claro` (BG-020) | linha no Como rodar e parágrafo do que o tema faz |
| 6 | Recomendação | a linha do `--benchmark-engines` no README não tem `--sem-vsync` | `--sem-vsync` e `[--tema claro]` na linha |
| 7 | Observação | servidor descrito servindo só `/godot/`, `/babylon/` e `/nativo.html` | `/unity/` e `/apk/` também |
| 8 | Observação | roteiro com "Passo 3b" e subitens "3a…3e" dentro do Passo 4 | renumerado de 0 a 7 (Unreal = 4, Chrome = 5 com 5a…5e, Android = 6, resultados = 7) |
| 9 | Observação | Godot e Babylon não leem tema da linha de comando/URL; Bevy, Unity e Unreal leem | **fora**: é paridade de código, não documentação |

Arquivos:
- `benchmark/atalhos/atalhos.mjs`: guarda de `desktop` nulo.
- `README.md`: achados 1, 3, 4, 6, 7 e 8.
- `docs/DOC IMPLEMENTADO - SINTEZE/2 — Sinteze Detalhada por Modalidade/10 - Bola de Sorteio/Modos/Benchmark de engines.md`: achado 5.

Proporcionalidade: pediram corrigir os achados; a tarefa corrige só eles, sem artefato novo. O código
das engines e o núcleo não mudam.

Validação: o `atalhos.mjs` corrigido rodado contra os exportados reais da pasta principal; cada comando
conferido no código (`preparar.mjs`, `principal.gd`, `PrincipalSorteio.cs`, `E11Principal.cpp`,
`principal.js`, template `E11Web`, `src/ajuda.rs`, `servir.mjs`). Os gates cargo não exercitam nada
disso: `NÃO EXECUTADO` com motivo.

## Decisoes tomadas
- O comando de medida da Godot desktop passa a ser o executável exportado, como Unity e Unreal. O
  `godot --path` continua no README, marcado como depuração.
- O `atalhos.mjs` não cria atalho para engine só web; avisa no terminal, como já fazia para a engine
  ainda não exportada.

## O que nao foi feito, e por que
- Achado 9 (tema pela linha de comando em Godot e Babylon): é código das engines, não documento.
- O registro (`identificacao`) da Godot desktop não diz se a rodada veio do editor ou do exportado; as
  rodadas antigas não têm como ser separadas. Fica como observação.
- O `atalhos.mjs` passa `--preset=<id>` também ao Unreal, que se documenta com um traço
  (`-preset=`). O `FParse::Value` acha `preset=` no meio do argumento, então deve valer; não abri o
  Unreal pelo atalho para confirmar.

## Testes de descoberta
Nenhuma: o script não tem suíte, e a conferência foi pela execução real.

## Aprendizados
- Em `godot/preparar.mjs`, `--android` e `--web` sem `--exportar` só compilam a extensão. O link web
  continua abrindo a exportação anterior, o que esconde o engano: a página parece atualizada sem ser.

## Roteiro Sugerido de Validacao Manual (Usuario)
1. Na pasta principal: `node benchmark/atalhos/atalhos.mjs` → termina sem erro, com "babylon: sem
   executável de desktop" e 9 atalhos (Godot, Unity e Unreal × 3 presets).
2. Abrir `benchmark/atalhos/e11-unreal-alta.desktop` → o Unreal abre na Alta.
3. Ler o roteiro do README (passos 0 a 7) e rodar o passo 2 da Godot pelo exportado.

## Desfecho e Validacao Real
- `atalhos.mjs` corrigido, rodado numa cópia de rascunho com `engines/` apontando para
  `benchmark/engines` da pasta principal (exportados reais) e os mesmos `engines.json` e `painel.json`
  da main: exit 0, "babylon: sem executável de desktop" e 9 atalhos criados (godot, unity e unreal ×
  mínima, média e alta). Antes da correção, o mesmo comando quebrava com `ERR_INVALID_ARG_TYPE`.
- No worktree da tarefa (sem exportados), exit 0 com "ainda não exportado" nas três e o aviso do
  Babylon.
- A exportação web da Godot que o mantenedor abre (`index.pck` de 20/12 11:15) é posterior à última
  mudança no projeto Godot (20/12 08:00): o link funciona e está atualizado; o problema era só o
  comando documentado para regerar.
- Gates `tipos`, `lint`, `testes`, `build` e `determinismo`: `NÃO EXECUTADO`, sem código Rust tocado.
