# Blender

Papel no projeto: geração do GLB do globo do sorteio · versão instalada: 5.3.

## Decidido

- O globo sai de `ferramentas/blender/preparar_globo_th.py`, o gerador único, a partir do `.blend` do mantenedor (fora do git; caminho no `README.md`, "Modelo 3D do globo"). Mudança visual se faz no gerador e se regera o `.glb`, nunca à mão. A física lê `assets/sorteio/globo_stresa.json`.
- Peça pronta de addon (parafusos com rosca modelada) entra simplificada pelo gerador; a auditoria limita o globo a 120 mil triângulos, porque ele se repete na cena.
- Dimensões estimadas por fotos devem ser identificadas como estimativas. A imagem CAD gerada por IA não é fonte dimensional.
- A conversão do referencial do produto para o Blender é `(x, y, z) → (x, -z, y)`; o exportador converte de volta para glTF com Y para cima.
- Alteração de peça em contato com bola exige a mesma posição/orientação no gerador e nos contatos de `crates/nucleo_bolas/src/globe.rs`.
- Preservar os nomes e origens dos nós animados: `roda_de_pas`, `agitador`, `travas`, `catraca_rotativa`, `pino_trava`.
- Conferir render e captura no Bevy: o render do Blender não comprova os materiais nem a animação no aplicativo.

## Por quê

A malha visual não é o colisor; transformar só um dos dois produz contato em posição invisível. Rodar testes numéricos também não comprova semelhança com uma foto.

## Não usamos

Não introduzir outro CAD apenas para substituir a geração paramétrica já integrada. SolidCraft e OpenCADStudio locais foram consultados nesta passagem; não foram instalados nem integrados ao produto.

## Exemplo curto

```text
blender --background --factory-startup --python-exit-code 1 --python ferramentas/blender/preparar_globo_th.py -- --entrada <.blend fonte> --render pasta_renders
```

## Revisar quando

Houver CAD dimensional do fabricante, alteração do exportador ou necessidade de superfícies que o gerador atual não consiga representar.
