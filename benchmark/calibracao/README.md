# Calibração por imagem (`TASK-SPIKE-023`)

Compara uma captura PNG da engine candidata contra a captura de referência do **Bevy**, usando exatamente a mesma câmera, o mesmo instante do sorteio e o mesmo preset do contrato (`benchmark/contrato/painel.json`).

## Regra do contrato

- **Um valor só** quando a diferença de luminância estiver dentro da tolerância (padrão `±5%`) e sem estouro de altas luzes (`p99`).
- **Ajuste fino por engine** (`calibracao.<engine>.<tema>` em `painel.json`) apenas onde a aparência divergir.

## Como usar

1. Capture a tela do Bevy no modo `--benchmark-engines` (por exemplo, `media`, câmera `geral_3_4`, instante inicial/fixo).
2. Capture a mesma câmera, instante e preset na engine alvo (Godot, Unity, Unreal ou Babylon).
3. Rode o comparador:

```bash
node benchmark/calibracao/comparar.mjs captura-bevy.png captura-engine.png
```

Opções:
- `--grade 3x3` — divide a imagem em grade (padrão `3x3`, tolera pequenas diferenças de anti-aliasing/FOV entre engines).
- `--tolerancia 5` — tolerância em `%` para considerar o brilho igual ao Bevy (padrão `5`).
- `--json` — saída estruturada em JSON.

## Testes

```bash
node --test benchmark/calibracao/comparar.test.mjs
```
