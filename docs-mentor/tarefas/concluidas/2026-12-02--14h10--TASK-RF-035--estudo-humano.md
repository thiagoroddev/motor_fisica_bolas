# TASK-RF-035 · Acabamento 4 · Música de fundo em loop e efeitos sonoros do sorteio (`--sorteio`)

## Plano Técnico Preservado (Portão 1)

1. **Síntese determinística e assets portáteis em Ogg Vorbis (`ferramentas/audio/gerar_audio_sorteio.py` → `assets/sorteio/audio/*.ogg`):**
   - `trilha_sorteio.ogg` (`17,14 s`, `280,3 KB`, 8 compassos a `112 BPM`, `Cmaj9 → Am9 → Fmaj9 → G6/9`): pad analógico suave de estúdio com respiração no pulso, baixo leve em colcheias, arpejo cristalino estéreo e percussão discreta, com wrap circular (`idx % n`) nas notas e no eco estéreo para loop 100% contínuo sem cliques.
   - `sfx_inicio.ogg` (`1,15 s`, `18,5 KB`): vinheta ascendente limpa ao iniciar o sorteio (`[Espaço]`).
   - `sfx_captura.ogg` (`1,30 s`, `18,4 KB`): toque harmônico cristalino de TV (`G5 → C6`) na captura de cada bola.
   - `sfx_conclusao.ogg` (`2,35 s`, `31,2 KB`): acorde festivo arpejado ao encerrar as 6 dezenas.
   - 100% livres de direitos autorais, substituíveis por qualquer `.ogg` externo e portáteis entre Bevy, Godot, Unreal, Unity e WebGPU.
2. **Controlador e integração Bevy Audio (`src/sorteio/audio_sorteio.rs` e `src/sorteio/mod.rs`):**
   - Usa o `bevy_audio` + decodificador `vorbis` nativos do `bevy 0.20` (**zero alterações no `Cargo.toml`**).
   - Volume da trilha adaptado por fase (espera `26%`, mistura/captura `46%`, encerramento `24%`) com *ducking* suave (`45%`) durante o toque de captura/conclusão e pausa sincronizada com `[P]`.
   - Atalhos **`[M]`** (mudo instantâneo), **`[-]` / `[+]`** (`=` / numpad, passos de 10%), flag CLI **`--sem-audio`** e leitura de volume/mudo na HUD técnica.
   - **Zero alterações em `src/physics/`.**

## Decisoes tomadas

- **Codificação Ogg Vorbis via GStreamer (`gst-launch-1.0`):** manteve `Cargo.toml` 100% intocado (sem precisar adicionar feature `wav` nem novas crates) e reduziu o conjunto completo de 4 faixas estéreo 44,1 kHz para apenas `356 KB`.
- **Máquina de estado pura (`ControladorAudio`) separada do `AudioSink`:** permite testar transições de início/captura/conclusão, *ducking*, mudo, clamp de volume e reinício `[R]` em testes unitários rápidos mesmo em ambientes CI headless sem placa de som.

## O que nao foi feito, e por que

- **Efeitos sonoros de colisão individual entre 60 bolas:** fora do escopo desta fatia para não poluir a mixagem nem acoplar eventos de áudio no laço de 240 Hz da física (`src/physics/` permanece intocado).
- **Etapa 5 (ponte FFI/trajetória multi-engine):** permanece como etapa opcional futura no plano prévio.

## Testes de descoberta

- `src/sorteio/audio_sorteio.rs > arquivos_ogg_do_sorteio_existem_e_tem_cabecalho_valido`: verifica existência, porte e assinatura `OggS` nos 4 arquivos `.ogg`.
- `src/sorteio/audio_sorteio.rs > controlador_audio_dispara_eventos_corretos_e_ducking`: cobre disparo exato de início, captura com *ducking*, conclusão e silêncio no reinício `[R]`.
- `src/sorteio/audio_sorteio.rs > controlador_audio_respeita_mudo_e_limites_de_volume`: garante mudo imediato (`0.0`), desmudo ao aumentar volume e saturação `[0.0, 1.0]`.

## Aprendizados

- No Bevy 0.20, `AudioPlayer::new`, `PlaybackSettings::LOOP`/`DESPAWN`, `Volume::Linear` e `AudioSink` (via trait `AudioSinkPlayback`) já incluem suporte completo a `.ogg` em `DefaultPlugins`.
- Envolver notas e atrasos de eco com módulo circular (`idx % n`) no gerador em Python elimina totalmente cliques na emenda de loops musicais longos.

## Roteiro Sugerido de Validacao Manual (Usuario)

1. Rodar `cargo run --release -- --sorteio` com áudio ligado e conferir a trilha suave de estúdio em loop.
2. Pressionar **`[Espaço]`** e ouvir a vinheta de abertura, a trilha acompanhando a mistura, o toque cristalino com *ducking* em cada captura sincronizado com a `CAM 2` e o acorde de encerramento na 6ª bola.
3. Testar **`[M]`** (mudo instantâneo), **`[-]` / `[+]`** (volume), **`[P]`** (pausa da trilha) e **`--sem-audio`**.

## Desfecho e Validacao Real

- **Assets gerados:** `assets/sorteio/audio/` com 4 arquivos `.ogg` estéreo 44,1 kHz (`356 KB` totais, `OggS` validado).
- **Execução real em `--release` (`11,8 s` com áudio ativo + `CAM 2` + palco):** decodificação e reprodução Ogg Vorbis sem nenhum erro ou aviso no log do Bevy, indicador `áudio: 75%` na HUD técnica e manutenção de desempenho fluido.
- **Gates executados:** `node mentor.mjs task gates TASK-RF-035` (`tipos`, `lint`, `testes`, `build`) + `node mentor.mjs verificar`; `Cargo.toml` e `src/physics/` permaneceram sem nenhuma modificação.
- **Validação humana:** aguardando audição e aprovação do mantenedor no Portão 2.

```json mentor:memoria
{
  "resultado": "Trilha instrumental de estúdio de TV em loop contínuo (trilha_sorteio.ogg) e 3 efeitos sonoros (início, captura e conclusão) sintetizados em Ogg Vorbis portátil (356 KB totais) e integrados via bevy_audio nativo em src/sorteio/audio_sorteio.rs com ducking suave na captura, pausa sincronizada, atalhos [M]/[-]/[+] e --sem-audio, mantendo Cargo.toml e src/physics/ intocados.",
  "aprendizados": [
    "DefaultPlugins do Bevy 0.20 já inclui bevy_audio + vorbis (.ogg), dispensando novas crates ou alterações no Cargo.toml.",
    "Wrap circular (idx % n) no sintetizador de notas e eco estéreo garante loops de música 100% livres de cliques na emenda."
  ],
  "limites_conhecidos": [
    "Se o mantenedor desejar substituir a trilha sintetizada por uma música própria, basta trocar assets/sorteio/audio/trilha_sorteio.ogg mantendo o mesmo nome."
  ]
}
```
