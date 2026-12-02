# TASK-RF-034 · Acabamento 3 · Placar de TV (barra inferior fixa) e `CAM 2` close-up na catraca/calha (`--sorteio`)

## Plano Técnico Preservado (Portão 1)

1. **Placar televisivo autoral com dimensões estritamente fixas (`src/sorteio/placar_tv.rs`):**
   - **Barra inferior centralizada (*lower-third*, `702×87 px` fixos):** bloco esquerdo travado em `198×46 px` com ponto luminoso de estado e rótulos curtos previsíveis (`rotulo_fase_tv`) para **nunca alterar largura nem piscar** nas transições de fase; 6 slots fixos (`434×64 px`) com esferas 2D HD (`160×160`) nas cores oficiais e numeração SDF sublinhada em cache por número; faixa de ordem crescente exibida automaticamente ao completar 6/6.
   - **Monitor `CAM 2 · CLOSE-UP` (`320×278 px` fixos, no mesmo lugar do card direito):** renderiza ao vivo uma `Camera3d` secundária (`RenderTarget::Image` `480×300`, `Msaa::Off`, `AcesFitted`, IBL de estúdio) posicionada em `(0,168, 0,766, 0,308)` (1,5 cm à frente da lente da mini câmera 3D na mesa), acompanhando suavemente a bolinha desde a queda na catraca (`Lugar::Captura`) até o repouso de 3,0 s no pino-trava da calha (`Lugar::Suporte`) e a descida para a bandeja.
   - **Ativação sob demanda:** `cam.is_active = false` sempre que não há bolinha na catraca/calha (após cauda de `0,65 s` + fade de `0,30 s`), garantindo **0 ms de custo em GPU** fora da captura.
   - **Rodapé de confirmação no monitor:** exibe o mini ícone da esfera oficial + `BOLA XX` + `N de 6`, garantindo leitura imediata mesmo se a bolinha física parar com a face inclinada.
2. **Mini câmera broadcast 3D PTZ articulada na mesa (`ferramentas/blender/gerar_estudio_tv.py` → `assets/sorteio/estudio_tv.glb`):**
   - Base metálica circular rente ao tampo (`Y_mesa = 0,6930 m`, `X = 0,235`, `Z = 0,300`), haste, junta esférica champanhe e nó articulado `cam_mesa_cabeca` (corpo grafite, objetiva com anel champanhe, lente e LED vermelho *ON AIR*) marcado em `marcar_cabeca_camera_mesa` para girar fisicamente (`pan/tilt`) em sincronia exata com o alvo rastreado pela `CAM 2`.
3. **Integração em `src/sorteio/mod.rs`:**
   - `IsDefaultUiCamera` explícito na câmera principal para que a UI nunca renderize no alvo offscreen da `CAM 2`.
   - Atalhos **`[B]`** (placar de TV), **`[V]`** (preview manual da `CAM 2`), **`[X]`/`[F10]`** (HUD técnica independente) e flag CLI **`--sem-hud`**.
   - **Zero alterações em `src/physics/`** (aproveita a retenção exata de `3,0 s` já existente em `tempo_de_exibicao_s: 3`) e **zero dependências novas**.

## Decisoes tomadas

- **Correção imediata do salto de layout na barra inferior:** a v1 usava `min_width: 188 px` sem `width` fixo na barra; textos breves mais longos (ex.: *"Esperando o alinhamento da haste"*) expandiam o container por décimos de segundo. Travar `width: 702 px`, `height: 87 px` na barra, `198×46 px` no bloco de status e adotar rótulos curtos (`Alinhando haste`, `Preparando captura`) eliminou qualquer oscilação.
- **Detecção física direta sem alterar `src/physics/`:** `detectar_bola_na_cadeira` consulta `globo.config.lugar(b.kin.pos)` (`Lugar::Captura | Lugar::Suporte`), abrindo a `CAM 2` exatamente durante a passagem pela catraca e os `3,0 s` de retenção no pino-trava da calha, com rastreio PTZ suave (`lerp`) acompanhando a bolinha.
- **Dois sistemas ECS separados (`atualizar_barra_placar_tv` e `atualizar_monitor_pip_tv`):** respeita o limite de 16 parâmetros do Bevy ECS e separa a atualização orientada a eventos da barra da atualização contínua do rastreio/animação da `CAM 2`.

## O que nao foi feito, e por que

- **Música de fundo e efeitos sonoros:** permanecem isolados na Etapa 4 conforme o plano em fatias.
- **Alterações em `src/physics/`:** preservada 100% intocada (o tempo de 3 s de exposição na calha já existe nativamente em `tempo_de_exibicao_s: 3`).

## Testes de descoberta

- `src/sorteio/placar_tv.rs > monitor_pip_abre_so_com_bola_na_cadeira_e_fecha_apos_saida`: valida abertura ao entrar bola na cadeira/calha, permanência durante os 3 segundos, cauda breve + fechamento automático após a queda e reset em `[R]`.
- `src/sorteio/placar_tv.rs > formatar_ordem_crescente_ordena_com_dois_digitos`: valida ordenação crescente e formatação com dois dígitos.
- `src/sorteio/placar_tv.rs > textura_esfera_placar_gera_circulo_nitido_com_fundo_transparente`: valida dimensões `160×160`, transparência nos cantos e cor dominante da bola.

## Aprendizados

- Em Bevy 0.20, `RenderTarget` é componente separado (`RenderTarget::Image(handle.into())`) e colocar `IsDefaultUiCamera` na câmera principal garante isolamento limpo da UI no render secundário.
- Renderizar a `CAM 2` em `480×300` com `Msaa::Off` e `is_active` condicional mantém **120 FPS** mesmo com as duas câmeras 3D renderizando simultaneamente na RX 6600.

## Roteiro Sugerido de Validacao Manual (Usuario)

1. Rodar `cargo run --release -- --sorteio` (ou com `--sem-hud` para abrir direto no modo TV limpo).
2. Pressionar **`[Espaço]`** e verificar que a barra inferior mantém **tamanho 100% fixo** em todas as fases.
3. Observar a mini câmera 3D sobre o tampo da mesa e o quadro **`CAM 2 · CLOSE-UP`** abrindo automaticamente à direita quando a bolinha cai na catraca/calha, exibindo-a em close-up durante os 3 s de retenção e fechando sozinho após ela cair para a bandeja.
4. Testar **`[X]`** (modo TV limpo), **`[B]`** (placar TV), **`[V]`** (preview manual da `CAM 2`) e **`[R]`** (reinício).

## Desfecho e Validacao Real

- **Capturas reais em `--release` (semente `2026`, 1480×920, MSAA 4× na principal + `CAM 2` 480×300 `Msaa::Off`):**
  - `11,8 s` (`[F4]` + `[F9]`): `BOLA 49` rolando na calha em close-up nítido na `CAM 2`, mini câmera 3D visível na mesa, barra inferior travada em `702×87 px`, **`120 FPS` (`mín 5s: 118`, `8,3 ms/frame`)**.
  - `16,0 s` (`[F1]` + `[F9]`): `BOLA 49` parada no pino-trava ao fim dos 3 s em close-up centralizado na `CAM 2`, **`120 FPS` (`1% low: 99`, `mín 5s: 116`, `8,4 ms/frame`)**.
  - `18,0 s` (`[F1]`): após a queda na bandeja, `CAM 2` fecha automaticamente e desativa o render secundário.
  - `20,8 s` (`[F3]` + `--sem-hud`): modo transmissão limpo com `BOLA 44` em close-up nítido na `CAM 2` (número `44` perfeitamente legível na bolinha 3D real!), mini câmera com LED vermelho na mesa e `[49, 44]` na barra inferior fixa.
- **Gates executados:** bateria formal `node mentor.mjs task gates TASK-RF-034` (`tipos`, `lint`, `testes`, `build`) + `node mentor.mjs verificar`; `src/physics/` sem modificações.
- **Validação humana:** aguardando inspeção final do mantenedor no Portão 2.

```json mentor:memoria
{
  "resultado": "Placar de TV de dimensões estritamente fixas (barra inferior 702x87 px + 6 esferas 2D HD em cache + faixa de ordem crescente) e câmera close-up ao vivo CAM 2 PiP (RenderTarget::Image 480x300 + mini câmera 3D na mesa em estudio_tv.glb) abrindo somente com bolinha na catraca/calha (3 s no pino-trava) e fechando automaticamente após a queda, mantendo 120 FPS em --release e src/physics/ intocado.",
  "aprendizados": [
    "Containers de HUD que exibem texto dinâmico de fase devem ter width/height estritamente fixos e rótulos curtos previsíveis para nunca sofrer reflow/piscadas de largura.",
    "Em Bevy 0.20, RenderTarget::Image é componente independente em Camera3d e IsDefaultUiCamera na câmera principal impede a UI de renderizar na câmera secundária PiP.",
    "Ativar a Camera3d secundária sob demanda (is_active condicional) com 480x300 e Msaa::Off mantém 120 FPS durante a captura e 0 ms de custo fora dela."
  ],
  "limites_conhecidos": [
    "Música de fundo e efeitos sonoros ficam para a Etapa 4 do planejamento prévio."
  ]
}
```
