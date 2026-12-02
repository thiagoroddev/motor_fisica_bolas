# TASK-RF-032 · Acabamento 1 · Materiais PBR realistas e iluminação de estúdio claro no modo --sorteio

## Decisoes tomadas

- **Portabilidade multi-engine (*Asset-First*):** todos os materiais do globo foram calibrados como glTF 2.0 PBR padrão (`KHR_materials_clearcoat`, `metallic`, `roughness`, `IOR = 1,49`) diretamente no pipeline `ferramentas/blender/preparar_globo_th.py` (sem modificar o `.blend` fonte) e o mapa de ambiente foi gerado em formato aberto Radiance RGBE (`assets/sorteio/estudio_tv_ibl.hdr`), reutilizável em Bevy, Blender, Godot 4, Unreal 5, Unity e Three.js.
- **IBL nativo sem dependências externas:** implementado leitor enxuto de `.hdr` equiretangular → cubemap `Rgba16Float` (sempre filtrável em GPU) conectado ao `GeneratedEnvironmentMapLight` nativo do Bevy 0.20, mais `Hdr`, `Tonemapping::AcesFitted`, `Bloom` suave (somente highlights especulares) e `Msaa::Sample4`.
- **Calibração por fotos reais da Stresa/Caixa e direção de estúdio claro:** ajustado o contraste arquitetural no mapa HDRI (faixas claras/escuras no horizonte + softboxes nítidos) e a exposição das 3 luzes direcionais (`Key 5200 / Fill 1500 / Rim 2600` + `IBL 420`) após a primeira rodada de capturas mostrar superexposição nos metais e no piso.
- **Bolas em borracha natural maciça fosca-aveludada e 6 faces de dado:** após conferência do mantenedor com fotos macro reais, removido o `clearcoat` das 60 bolas (`perceptual_roughness: 0,74`, `reflectance: 0,22`) e reescrita `textura_bola` em projeção esférica 3D nas 6 direções de dado (`±X, ±Y, ±Z`), eliminando distorção polar e aplicando disco escuro/dígito creme nas bolas de final `0`.
- **Visualizador ao vivo de colisores (`[F8]` / `--colisores`):** adicionado overlay wireframe 3D em `Gizmos` de todas as formas reais dos rotores, eliminando qualquer colisor "invisível".
- **Pás abertas do lado do buraco (`-Z`), atrito realista e `rpm_lento` +50%:** removida a aba dobrada do lado do buraco (`z < 86 mm`) tanto na malha 3D (`preparar_globo_th.py` → `globo_stresa_th.glb`, preservando os `.blend` do mantenedor) quanto no colisor (`aba_lado_buraco: false` em `globe.rs` / `globo_stresa.json`), mantendo apenas a aba do lado da boca (`+Z`); calibrado atrito (`bola–bola 0,65/0,55`, `acrílico 0,72/0,62`, `cor_retention 0,95`, massa oficial `66 g` preservada) e elevada `rpm_lento` em +50% (`6,75 → 10,125 rpm`) para capturas mais ágeis.
- **Contraste da HUD:** adicionada placa translúcida escura sob `HudSorteio` (mesmo padrão do painel `[F9]`) para manter 100% de legibilidade sobre o estúdio claro.

## O que nao foi feito, e por que

- Sala de estúdio 3D completa (piso curvo, pedestal cilíndrico, teto/luzes), placar de TV em destaque e música de fundo ficam para as Etapas 2, 3 e 4 ("uma coisa de cada vez").
- `specular_transmission` em toda a casca foi evitado nesta etapa para não degradar o empilhamento de múltiplas camadas transparentes (casca + pás + tubos + vitrine) nem reduzir FPS.

## Testes de descoberta

- `estudio_ibl_hdr_carrega_cubemap_valido` (`src/sorteio/mod.rs`): valida a conversão `f32 → f16`, a decodificação Radiance `.hdr` de `assets/sorteio/estudio_tv_ibl.hdr`, a presença de faixa dinâmica real de softboxes (`pico > 5.0`) e o formato `Rgba16Float` / `TextureViewDimension::Cube` (128×128×6).

## Aprendizados

- Em PBR, metais (`aco` `metallic=0.98`, `aluminio` `0.90`) e acrílico com `clearcoat` exigem contraste real no mapa HDRI (vãos escuros entre painéis luminosos + softboxes compactos de alta radiância); um HDRI claro uniforme demais lava os metais em cinza/branco fosco.
- No Bevy 0.20 com exposição padrão, `GeneratedEnvironmentMapLight.intensity` em torno de `400–500` combinado com `Key ~5200 lux` preserva sombras limpas e cores vivas nas bolas sem estourar o branco no `AcesFitted`.
- `Hdr + AcesFitted + Bloom + Msaa::Sample4 + GeneratedEnvironmentMapLight` teve impacto mínimo de GPU na RX 6600 (mantendo `~119 FPS` na mistura rápida e `~60+ FPS` na fase lenta).

## Roteiro Sugerido de Validacao Manual (Usuario)

1. Rode `cargo run --release -- --sorteio` e observe o globo em `[F1]` (três-quartos), `[F3]` (frontal) e `[F2]` (close na catraca e bolas).
2. Inicie o sorteio (`[Espaço]`) e confira em câmera lenta (`[C]`):
   - reflexos especulares no acrílico sem embaçar as 60 bolas internas;
   - aparência metálica das hastes, aro, parafusos (`aco`) e suportes (`aluminio`/`estrutura`);
   - acabamento azul-marinho laqueado do pedestal e brilho acetinado das bolas numeradas;
   - FPS e tempo de frame no painel `[F9]`.

## Desfecho e Validacao Real

Implementados e validados pelo mantenedor no modo `--sorteio` em `--release`:
- **Assets 100% portáteis multi-engine:** `assets/sorteio/estudio_tv_ibl.hdr` (Radiance RGBE `512×256` gerado por `ferramentas/blender/gerar_estudio_ibl.py`) e `assets/sorteio/globo_stresa_th.glb` (glTF 2.0 + `KHR_materials_clearcoat`, 9 perfis PBR calibrados pelas fotos reais da Stresa/Caixa e aba do lado do buraco `-Z` removida por corte limpo em `z = 86 mm` via `ferramentas/blender/preparar_globo_th.py`, sem alterar os `.blend` do mantenedor).
- **Renderização de estúdio claro, bolas 6-faces e `[F8]` (`src/sorteio/mod.rs`):** `GeneratedEnvironmentMapLight` (cubemap `Rgba16Float`), `Hdr`, `Tonemapping::AcesFitted`, `Bloom` sutil, `Msaa::Sample4`, rig de 3 pontos calibrado (`Key 5200 / Fill 1500 / Rim 2600` + `IBL 420`), bolas em borracha natural maciça fosca-aveludada (`roughness 0,74`, `reflectance 0,22`, sem `clearcoat`) com 6 círculos perfeitos de dado em projeção esférica 3D (`±X, ±Y, ±Z`, disco escuro/dígito creme no final `0`) e visualizador ao vivo dos colisores (`[F8]` / `--colisores`).
- **Física e captura refinadas (`src/physics/globe.rs`, `src/physics/profile.rs`, `assets/sorteio/globo_stresa.json`):** `aba_lado_buraco: false`, pedestal fino (`r = 6 mm`), atrito calibrado (`bola–bola 0,65/0,55`, `acrílico 0,72/0,62`, `cor_retention 0,95`, massa oficial `66 g` preservada) e `rpm_lento` elevado +50% (`6,75 → 10,125 rpm`).
- **Desempenho e gates:** benchmark em `--release` atingiu **razão `0,333`** (`61,7 s` simulados em `20,55 s`, intervalo médio entre capturas `8,56 s`, 6 na bandeja, 54 na câmara, 0 fora, 0 vazias); captura a `10,1 rpm` em **`120 FPS`** (`1% low: 106`, `mín 5s: 115`, física `1,65 ms/passo`). Gates formais (`tipos`, `lint`, `testes` 194/194, `build`, `validacao_manual`) e `node mentor.mjs verificar` aprovados. Fechamento e push autorizados pelo mantenedor no Portão 2/3.

```json mentor:memoria
{
  "resultado": "Materiais PBR portáteis (glTF 2.0 + KHR_materials_clearcoat), HDRI de estúdio claro (.hdr + GeneratedEnvironmentMapLight + ACES/Bloom/MSAA 4x), bolas em borracha natural maciça fosca com 6 faces de dado sem distorção polar, visualizador de colisores [F8], remoção da aba do lado do buraco (-Z) na malha e no colisor, atrito calibrado e rpm_lento em 10,125 rpm (+50%), atingindo benchmark 0,333 e 120 FPS em --release.",
  "aprendizados": [
    "Em PBR com Bevy 0.20, metais e acrílico exigem contraste real entre faixas escuras e softboxes compactos no HDRI; exposição balanceada (IBL ~420 + Key ~5200) evita superexposição no ACES.",
    "Bolas de sorteio reais de borracha natural maciça são foscas-aveludadas (roughness ~0,74, reflectance ~0,22, sem clearcoat); projeção esférica 3D com a convenção exata de polos ±Z do Sphere::uv elimina totalmente a distorção polar e gera 6 círculos perfeitos de dado.",
    "Um toggle [F8] de Gizmos dos colisores reais no próprio app elimina qualquer 'colisor invisível' e permite validar visualmente mudanças geométricas em segundos.",
    "Remover a aba dobrada do lado do buraco (-Z) das 3 pás elimina o bolsão em U onde bolas ficavam retidas, e elevar rpm_lento para 10,125 rpm leva o intervalo entre capturas para 8,56 s (ritmo real da Caixa) com razão de benchmark 0,333."
  ],
  "limites_conhecidos": [
    "O piso e o fundo atual são provisórios até a Etapa 2 (cenário completo de sala de estúdio claro de TV em .glb)."
  ]
}
```
