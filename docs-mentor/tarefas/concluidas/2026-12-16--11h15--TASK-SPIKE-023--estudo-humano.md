# TASK-SPIKE-023 · E11 calibração por imagem: a mesma câmera, o mesmo instante do sorteio e o mesmo preset capturados no Bevy e na engine; script em benchmark/calibracao/ que compara o brilho por região e sugere o valor; um valor só quando a aparência fica igual, ajuste fino por engine só onde diverge

## A resposta
É possível comparar capturas PNG entre o Bevy (referência) e qualquer engine do E11 sem dependências externas, usando Node.js puro (`zlib`) com conversão sRGB → linear (BT.709) e estatísticas por grade de regiões (média, contraste e `p99`), sugerindo o multiplicador de calibração só onde diverge além da tolerância (`±5%`).

## O que foi descartado
Ferramentas externas de diff pixel a pixel (`pixelmatch`, `odiff`, ImageMagick) foram descartadas para evitar dependências extras e porque não sugerem fatores multiplicativos por região para o contrato `painel.json`. Sobrevive a ferramenta em `benchmark/calibracao/` (`comparar.mjs`, `comparar.test.mjs`, `README.md`).

## A tarefa que isto destrava
TASK-SPIKE-017

## Desfecho e Validacao Real
Implementados `benchmark/calibracao/comparar.mjs`, `comparar.test.mjs` e `README.md`. Os 3 testes unitários (`node --test benchmark/calibracao/comparar.test.mjs`) e os 5 gates (`tipos`, `lint`, `testes`, `build`, `determinismo`) passaram integralmente.
