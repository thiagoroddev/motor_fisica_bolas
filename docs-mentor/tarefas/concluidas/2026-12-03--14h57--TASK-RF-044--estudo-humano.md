# TASK-RF-044 — Botao clicavel na barra superior com atalho [M] para ativar/desativar somente a musica

## Plano de Engenharia (Portao 1 aprovado)

### Escopo e arquivos alterados
- `src/sorteio/audio_sorteio.rs`
  - Adiciona `musica_ativa: bool`, `alternar_musica()` e `musica_tocando()` em `ControladorAudio`, controlando exclusivamente a trilha de fundo (`trilha_sorteio.ogg`) sem silenciar os efeitos sonoros do sorteio (`sfx_inicio`, `sfx_captura`, `sfx_conclusao`).
  - Pausa o `AudioSink` da trilha em `atualizar_audio_sorteio` sempre que `!audio.ctrl.musica_tocando()` (ou `estado.pausado`), retomando ao religar.
  - Preserva o comportamento de `mudo` (`--sem-audio`) e adiciona teste unitario `controlador_audio_alterna_musica_sem_afetar_efeitos`.
- `src/sorteio/mod.rs`
  - Adiciona botao clicavel **`Música [M]: ON / OFF`** diretamente na barra superior publica (`BarraSuperiorPublica`), sempre acessivel mesmo com `[G]` fechado.
  - Conecta a tecla `[M]` e o clique no botao a `audio.ctrl.alternar_musica()`, com sistema dedicado `interagir_botao_musica_topo` usando guards de `Changed` em `BackgroundColor` e `Text`.

## Desfecho e Validacao Real

- **Testes unitarios (`audio_sorteio`):** `4 passed; 0 failed`, validando que `alternar_musica()` zera a trilha (`0.0`) e mantem `volume_sfx() > 0.0`, alem de preservar `mudo` global.
- **Inspecao visual em `--release`:** `rf044-musica-on.png` e `rf044-musica-off.png` confirmam a barra superior limpa, centralizada e sem sobreposicao com `[G]` ou `[F]`, exibindo **`Música [M]: ON`** (laranja ativo) e **`Música [M]: OFF`** (cinza escuro).

### Achados fora do escopo (lista fechada)
- Nenhum achado de seguranca, dado pessoal, requisito contradito ou gate vazio.

```json mentor:memoria
{
  "resultado": "Concluido: botao clicavel Musica [M]: ON/OFF integrado a barra superior publica e sincronizado com a tecla [M], pausando/retomando exclusivamente a trilha musical de fundo sem afetar os efeitos sonoros do sorteio.",
  "aprendizados": [
    "Separar `musica_ativa` de `mudo` global em `ControladorAudio` permite desligar a trilha em loop mantendo os efeitos sonoros de sorteio e preservando o contrato de `--sem-audio`."
  ],
  "armadilhas": [
    "Garantir guards de `Changed` (`bg.0 != cor` e `txt.as_str() != rotulo`) no sistema do botao evita relayout Taffy e re-extracao de UI a cada frame."
  ],
  "limites_conhecidos": [
    "Nao ha botao separado de mudo para efeitos sonoros na barra superior; o controle geral de volume continua por `[-]`/`[+]` e `--sem-audio`."
  ]
}
```
