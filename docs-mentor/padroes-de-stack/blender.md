# Blender

Papel no projeto: geração paramétrica do GLB do sorteio · versão instalada: 5.2.

## Decidido

- O fluxo existente usa `ferramentas/blender/globo_stresa.py` com `assets/sorteio/globo_stresa.json`; a física lê o mesmo JSON.
- Dimensões estimadas por fotos devem ser identificadas como estimativas. A imagem CAD gerada por IA não é fonte dimensional.
- A conversão do referencial do produto para o Blender é `(x, y, z) → (x, -z, y)`; o exportador converte de volta para glTF com Y para cima.
- Alteração de peça em contato com bola exige a mesma posição/orientação no gerador e nos contatos de `crates/nucleo_bolas/src/globe.rs`.
- Preservar os nomes e origens dos nós animados: `roda_de_pas`, `agitador`, `gaveta`, `travas`, `comporta`.
- Conferir render e captura no Bevy: o render do Blender não comprova os materiais nem a animação no aplicativo.

## Por quê

A malha visual não é o colisor; transformar só um dos dois produz contato em posição invisível. Rodar testes numéricos também não comprova semelhança com uma foto.

## Não usamos

Não introduzir outro CAD apenas para substituir a geração paramétrica já integrada. SolidCraft e OpenCADStudio locais foram consultados nesta passagem; não foram instalados nem integrados ao produto.

## Exemplo curto

```text
blender --background --factory-startup --python ferramentas/blender/globo_stresa.py -- --render caminho.png
```

## Revisar quando

Houver CAD dimensional do fabricante, alteração do exportador ou necessidade de superfícies que o gerador atual não consiga representar.
