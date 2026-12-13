# babylonjs

Papel no projeto: engine 3D do produto web (E6) e do estúdio (E7), pela ADR-010 · Versão: 9.39.0
(`@babylonjs/core` e `@babylonjs/loaders`), medida no E2. Aprovado pelo mantenedor em 13/12/2026.

## Decidido

**Pacote e carga:**
- `@babylonjs/core` e `@babylonjs/loaders` na mesma versão exata, com o lock versionado.
- Importar por arquivo (`@babylonjs/core/<caminho>.js`) e empacotar com esbuild (`splitting`). Os efeitos
  só do modo completo vão por `import()` dinâmico.
- Módulo que se registra ao ser importado (extensões da engine, componentes de cena) é importado pelo
  arquivo sem `.pure`.
- Sem CDN: `Tools.CDNBaseUrl` aponta para a pasta do próprio site, com o decodificador do meshopt e a
  tabela das luzes de área.

**Engine e cena:**
- `WebGPUEngine` quando o navegador tiver, com recuo para `Engine` (WebGL2) (`comum/caminho.js` do E2).
- `cena.useRightHandedSystem = true`: é o eixo do glTF e do `cena.json`.
- Spot e ponto em `INTENSITYMODE_LUMINOUSINTENSITY` (candela). A exposição do contrato entra nas
  intensidades das luzes e do IBL, e a da imagem fica em 1.
- `maxSimultaneousLights` explícito em todo material. No WebGPU, até o limite do aparelho menos 4.
- O tema roda uma vez por material, e não uma vez por malha.

**Perfis (DIR-ADR-010-02):**
- **Mínimo:** sem pós em textura; o ACES fica no `imageProcessingConfiguration` e o antisserrilhado é o
  MSAA do canvas.
- **Normal e completo:** `DefaultRenderingPipeline` com MSAA 4×. O SSAO2 é criado antes dele, com
  `textureSamples` igual ao MSAA.
- **SSR:** entrada e saída lineares (`inputTextureColorIsInGammaSpace` e `generateOutputInGammaSpace`
  em `false`), com `blurDispersionStrength` acima de 0 e `useFresnel`.

## Por quê

- **Registro por efeito colateral:** o esbuild remove os módulos que só se registram ao ser importados.
  Sem eles, a extensão falta e o erro só aparece ao rodar.
- **Quatro luzes por material:** é o padrão, e com ele as luzes do contrato não chegam a todas as peças.
- **SSAO2 sem `textureSamples`:** o MSAA do pós deixa de valer e a imagem serrilha.
- **SSR com os padrões:** ele supõe a imagem em gama e sem borrão, e o metal vira espelho.

## Não usamos

- **Three.js e Bevy web:** perderam no E2 (ADR-010).
- **CDN do Babylon:** o site serve tudo sozinho.
- **`StandardMaterial`:** a cena é toda PBR.
- **SSAO em 8 bits:** em meia precisão ele não corta o brilho HDR.
- **`attenuateBackfaceReflection` no SSR pelo WebGPU:** o WGSL do 9.39 não compila com ele.

## Exemplo curto

```js
import { WebGPUEngine } from '@babylonjs/core/Engines/webgpuEngine.js';
const engine = new WebGPUEngine(canvas, { antialias: true, adaptToDeviceRatio: true });
await engine.initAsync();
Tools.CDNBaseUrl = new URL('vendor', location.href).href;
```

## Revisar quando

- Uma versão nova do Babylon mudar o limite de luzes do WebGPU ou o SSR.
- O E6 medir em outro celular.
- O E6 escolher o empacotador do produto: o esbuild do E2, ou o Vite, se ele quiser servidor com
  recarga.
- O Babylon Native entrar no épico nativo.
