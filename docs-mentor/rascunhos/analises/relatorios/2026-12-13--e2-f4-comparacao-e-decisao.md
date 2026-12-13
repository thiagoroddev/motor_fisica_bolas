# E2 · F4 · Comparação dos três candidatos e decisão da plataforma web

TASK-SPIKE-009 · 13/12/2026 · fatia 6/6 do épico TASK-SPIKE-003.

## Pergunta

Qual plataforma desenha o produto web (E6) e o estúdio (E7): Bevy web, Babylon.js ou Three.js?

Os três foram medidos com:
- a mesma cena (F2);
- a mesma física no Worker (F1, digest `34fd7be2d5a90bd0` em todas as medidas);
- o mesmo roteiro de 70 s;
- os mesmos perfis.

Os relatórios de cada candidato:
- `2026-12-12--e2-f3a-bevy-web.md`
- `2026-12-13--e2-f3b-babylon-web.md`
- `2026-12-13--e2-f3c-threejs-web.md`

## Resposta (antes do veredito de beleza)

**O Bevy web está fora:** ele não passa no celular nem no perfil mínimo, nem pelo WebGPU.

**Entre o Babylon e o Three, os dois passam no celular no mínimo, que é o critério decisivo da
Revisão 3.**
- **No celular, o Three é melhor:**
  - mínimo sem estúdio: 59–60 contra 54–58 FPS;
  - mínimo com a cena inteira: 54–60 contra 42–48.
- **No desktop, o Babylon é melhor:** fica no teto de 120 Hz, enquanto o Three faz de 70 a 116 FPS e cai a
  cada rodada.
- - **Recomendação antes do veredito:** Three.js.
- **Decisão (veredito de 13/12/2026): Babylon.js.** Os dois passam no celular, e a beleza desempatou:
  a imagem mais limpa, o desktop estável no teto e o Babylon Native.

## Tabela única

### M35 (Chrome, WebGL2, HTTP na rede local; média no plano aberto)

| Perfil | Bevy 0.20 | Babylon.js 9.39 | Three.js r187 |
|---|---|---|---|
| Mínimo sem estúdio (padrão do celular) | **8,6–8,7 FPS** (1% low 5–6), primeiro quadro 3,3–11 s | **54–58 FPS** (1% low 24–29), 1,2–5,9 s | **59,3–59,8 FPS** (1% low 25–39), 1,1–1,7 s |
| Mínimo sem estúdio pelo WebGPU (só o Bevy, decisão do Portão 1) | **5,9–6,1 FPS** (1% low 0,7), 2,7–4,4 s | não medido | não medido |
| Mínimo com a cena inteira | não medido | 42–48 FPS | 54,4–59,7 FPS |
| Cena do contrato | 0,4–0,9 FPS, 10–19 s | ~9 FPS | 1,4 FPS (uma rodada) |
| Critério (30 FPS, primeiro quadro ≤ 10 s) | **não passa** | passa no mínimo | passa no mínimo |

**Física no M35:** r de 0,67 a 0,83 em todos, sem espera, com o aparelho frio. Com o aparelho quente, depois
de ~30 min de medidas, o Three chegou a r ≈ 1,0 e a 181 esperas, mesmo com o desenho a 60 FPS.

### Desktop (monitor de 120 Hz; média no plano aberto, 3 rodadas)

| | Bevy 0.20 | Babylon.js 9.39 | Three.js r187 |
|---|---|---|---|
| Chrome WebGPU | 82–86 FPS | 116,6–119,8 (teto) | 116 → 94 → 76 |
| Chrome WebGL2 | 103 | 116,6–119,8 (teto) | 88 → 70 → 70 |
| Firefox (WebGL2) | 89–134 | 84–96 | 51–61 |
| Primeiro quadro no Chrome | 3,0–3,2 s a frio; 1,0–1,8 s depois | 1,1–2,4 s | 1,3–3,1 s |
| Primeiro quadro no Firefox | 1,7 s | 5,0–5,8 s | **5,9–10,7 s** |
| Download (brotli) | 6,0 MB (WebGPU) / 6,5 MB (WebGL2); com o mínimo, 6,1 / 6,7 MB | ~1,6 MB | ~1,4 MB |
| Sem CDN | sim | sim | sim |
| Recuo WebGL2 | sim; sem a luz ambiente do `.hdr` | sim, completo | sim, completo |

**Física no desktop:** no Babylon, r fica em 0,41–0,45. No Three, sobe a cada rodada (0,47 → 0,79). É
indício de que a página do Three ocupa mais o processador e esquenta o notebook. A queda de FPS do Three
entre as rodadas vai junto. A causa não foi isolada.

## Por que o Bevy perde no celular

- **Não é a cena:** com o mínimo, a cena dele é a mesma do Babylon e do Three. Os materiais e as luzes
  foram conferidos lado a lado no desktop.
- **É a engine:** cerca de 23–25 MB de wasm depois do `wasm-opt`, uma thread só no navegador, e o custo
  fixo do renderizador dele por quadro.
- **O WebGPU não salva:** no M35 ele deixou o Bevy ainda mais lento (6 contra 8,7 FPS), com travadas de
  2 s.
- **O Bevy web não serve para o celular.** Isso não diz nada sobre o Bevy nativo no Android, que nunca foi
  medido.

## Ergonomia

| | Bevy web | Babylon.js | Three.js |
|---|---|---|---|
| Linguagem | Rust, a mesma do núcleo | JS/TS | JS/TS |
| Ciclo de iteração | minutos por compilação (release: ~4 min por caminho, mais o `wasm-opt`) | segundos (esbuild) | segundos (esbuild) |
| O que vem pronto | ECS, cena, entrada; mas o renderizador web é o gargalo | engine completa: GUI, inspetor, física opcional, Babylon Native | renderizador; a cena, a entrada e a interface ficam com o projeto; React Three Fiber para o E6 |
| Armadilhas que custaram tempo | o recuo WebGL2 perde a luz ambiente do `.hdr`; a compilação demora | 4 luzes por material por padrão (no WebGPU, no máximo 8); limite de bytes do pré-passe com SSAO, SSR e TAA juntos; o SSR supõe imagem em gama e sem borrão pela rugosidade (metal espelhado); o WGSL do SSR quebra com `attenuateBackfaceReflection`; o esbuild tira módulos que só se registram ao ser importados; SSAO em 8 bits; o tema aplicado de novo a cada malha | o alvo intermediário do `WebGPURenderer` (~36 → 60 FPS no M35); o ACES ×1/0,6; a ambiente sobre π; o `glslFn` sem textura; a aberração cromática com o centro nulo; a normal crua no SSR |
| Ecossistema | pequeno na web | grande, da Microsoft | o maior da web 3D (MIT) |
| Licença | MIT/Apache-2.0 | Apache-2.0 | MIT |

## Nativo e celular como app

- **Empacotar a página num app** (WebView do Android, Capacitor) serve ao Babylon e ao Three. O app usa o
  motor do Chrome e dá o FPS medido no navegador: no mínimo, isso já é 54–60 FPS no M35.
- **Babylon Native:**
  - **o que é:** roda o código Babylon.js num app nativo, sem navegador (bgfx: Vulkan ou OpenGL ES);
  - **quando pesa:** só se o app do celular reaproveitar o código web;
  - **ressalva:** o estado atual dele precisa ser conferido antes de contar com ele.
- **Three.js:** não tem caminho nativo oficial.
- **Teste nativo:** o de Godot, Unity e Unreal no desktop e no Android é outro épico, combinado em
  13/12/2026. A ADR-010 decide só a web.

## Diferenças visuais conhecidas

**Colunas de LED com cor diferente no mínimo:** `coluna_led_0`, `_1`, `_6` e `_7` saem laranja no Babylon
e no Three e azuis no Bevy.
- **A causa está no contrato:** as colunas usam o material `led_quente_tv` do glb, o mesmo dos arcos
  laranja, mas o tema do `cena.json` as pinta de azul (`coluna_led_` → `led_primario`).
- **Como cada engine resolve:** pela ordem em que carrega as peças.
- **Correção:** é do contrato, com uma exceção no tema ou um material por papel no glb.

Os demais limites de cada candidato estão nos relatórios das F3.

## Limites das medidas

- **Um único aparelho de cada lado:** o M35 e o desktop do mantenedor. Não houve um notebook
  intermediário (Revisão 1).
- **Sem WebGPU no celular para o Babylon e o Three:** o M35 por HTTP na rede local só expõe o WebGPU com
  a opção do Chrome que trata a origem como segura. Só o Bevy foi medido assim, por decisão do Portão 1.
- **Calor:** as baterias seguidas no celular tiram de 3 a 4 FPS e, no Three, levaram a física ao limite.
- **Download do Bevy:** ele baixa os glb sem compressão (versão universal). Os outros baixam a versão web
  compacta.
- **Primeiro quadro no Firefox:** a causa não foi isolada em nenhum candidato.

## Capturas para o veredito de beleza

Servidor do laboratório na porta 8092. Use a mesma janela e a mesma câmera, com o painel escondido pela
tecla H; o rótulo da engine fica visível.

- **Beleza máxima (desktop, Chrome):**
  - `http://localhost:8092/babylon/index.html?completo`
  - `http://localhost:8092/three/index.html?completo`
  - `http://localhost:8092/bevy/index.html?show`
- **Padrão do celular (M35):**
  - `http://192.168.1.101:8092/babylon/index.html?minimo&sem_estudio`
  - `http://192.168.1.101:8092/three/index.html?minimo&sem_estudio`

## Painel de efeitos (`?painel`)

**Por que entrou:**
- O primeiro veredito escolheu o Babylon pela beleza, porque ele não tem a neblina que embaça, mas o
  achou mais serrilhado.
- O `?completo` dele não era o máximo: faltavam o TAA, o FXAA e o SSR, e a nitidez realçava o serrilhado.
- O do Three tinha a neblina e o bloom, que o mantenedor não gosta.

**Como funciona:**
- O painel liga e desliga cada efeito, com o FPS ao vivo.
- O estado fica no endereço, depois de `#efeitos=`.
- Detalhes e armadilhas na narrativa da TASK-SPIKE-009.

**Links:**
- `http://localhost:8092/babylon/index.html?painel&completo`
- `http://localhost:8092/three/index.html?painel&completo`

| | Babylon.js | Three.js |
|---|---|---|
| Antisserrilhado | MSAA, MSAA + FXAA, TAA | MSAA, MSAA + FXAA, SMAA, TAA |
| Não tem pronto | sombras de contato, neblina volumétrica, SMAA | sombras de contato |
| Luzes de show no WebGPU | só os 2 spots: o limite de 8 luzes por material corta os banhos e o neon | todas |
| Esforço do painel | ~200 linhas | ~220 linhas |

## Veredito do mantenedor (13/12/2026)

**Babylon.js.**
- **Primeiro olhar:** o mantenedor preferiu a limpeza da imagem do Babylon, sem a neblina que ofusca e
  embaça.
- **Com o painel:** o serrilhado foi resolvido pelo TAA, e o metal espelhado demais era a configuração
  do SSR, corrigida.
- **Escolha:** com isso, o Babylon ficou como o mais bonito.

**O que se troca:**
- **Celular:** o Three era um pouco melhor (59–60 contra 54–58 FPS no mínimo sem estúdio; 54–60 contra
  42–48 com a cena inteira). Os dois passam no critério de 30 FPS.
- **Desktop e Firefox:** o Babylon fica no teto de 120 Hz e estável entre as rodadas, e o primeiro
  quadro dele no Firefox é mais curto.
- **Nativo:** ele tem o caminho do Babylon Native.

## Recomendação (antes do veredito, mantida como registro)

**Three.js**, se a beleza não pesar contra ele. A beleza pesou: a decisão foi o Babylon (veredito acima e
ADR-010). Pelos critérios do épico:
1. **O celular decide (Revisão 3):** os dois passam no mínimo, e o Three passa com folga, chegando ao teto
   de 60 Hz mesmo com a cena inteira.
2. **Download menor** (1,4 contra 1,6 MB) e o maior ecossistema, com o React Three Fiber para a interface
   do E6.
3. **O que pesa contra o Three:**
   - o desktop, abaixo do Babylon e caindo a cada rodada;
   - o primeiro quadro no Firefox.
   
   Os dois ficam acima dos 60 FPS de critério, mas pedem atenção no E6: medir a carga de CPU da página e o
   carregamento no Firefox.
4. **O Babylon Native** só muda a conta se o app do celular for reaproveitar o código web. Como o nativo
   vai ser testado com outras engines, ele não desempata.
