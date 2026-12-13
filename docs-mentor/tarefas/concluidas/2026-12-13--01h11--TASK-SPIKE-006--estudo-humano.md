# TASK-SPIKE-006 · F3a do E2: candidato Bevy web desenhando a cena de referência com a física do Worker, com as medidas do contrato

<!-- mentor:plano:inicio -->

## Plano da F3a (apresentado no Portão 1, 12/12/2026)

**Pergunta:** o Bevy 0.20 no navegador desenha a cena de referência da F2 com a física da F1, dentro dos critérios eliminatórios do E2? Os critérios são: download até 15 MB em brotli, primeiro quadro em até 5 s, 60 FPS no desktop e funcionar no recuo para WebGL2.

**Peças, em `.mentor-saidas/spikes/e2-plataforma-web/codigo/`:**
1. **`web/comum/reprodutor.js`:** recebe os blocos do Worker da F1 e entrega o quadro do instante atual, em tempo real com 2 s de folga (a estratégia da F1). É comum aos três candidatos.
2. **`web/comum/medidas.js`:** mede o primeiro quadro, o FPS médio, o 1% low e o pior quadro em cada câmera, a memória e qual caminho foi usado (WebGPU ou WebGL2). Grava o JSON pelo `servir.mjs`. Também é comum aos três.
3. **`bevy/`:** crate à parte, com Bevy 0.20.0 só com as features necessárias. Ele:
   - lê o `cena.json` e carrega os `.glb` universais;
   - aplica o tema escuro pelo nome do nó, as luzes, as 3 câmeras, a exposição, o ACES e o bloom;
   - gera a luz ambiente do `.hdr` (só no WebGPU);
   - desenha as 60 bolas com um material próprio, portado do `bola.wgsl`;
   - anima as peças pelo mapa de animação e recebe cada quadro por `receber_quadro(&[f64])`.
4. **`bevy/construir.mjs`:** compila **dois `.wasm`**, um para WebGPU e um para WebGL2, porque no Bevy o backend se escolhe na compilação. Depois roda `wasm-bindgen` e `wasm-opt` e mede o tamanho bruto, em gzip e em brotli.
5. **`bevy/index.html` e `principal.js`:** a página escolhe o `.wasm` pelo `navigator.gpu`; o parâmetro `?webgl2` força o recuo. Ela liga o Worker, o reprodutor, as medidas e a troca de câmeras. Tem um modo oráculo, com as 101 bolas de frente, para comparar com a folha da F2.

**Justiça entre os candidatos:** a neblina volumetrica e as luzes de show, que só existem no Bevy, ficam desligadas na medida. Ficam ligadas só numa captura extra para o veredito de beleza.

**Achados do planejamento:**
- o `wasm-bindgen-cli` instalado é 0.2.100, e o lock do Bevy 0.20 pede 0.2.129. O 0.2.129 entra em `target/lab-e2`, sem trocar o global;
- no Bevy 0.20, o `GeneratedEnvironmentMapLight` se desliga sem compute shader. No WebGL2, o recuo fica com luz ambiente constante;
- o app lê o `.hdr` com `std::fs`, que não existe no navegador. O candidato carrega o arquivo pelo servidor de assets e reaproveita a projeção em cubemap do app.

**Limite de tempo (épico):** 1 sessão para a cena e as câmeras e meia sessão para as medidas. O que não ficar pronto entra como "não alcançado".

**Medidas:** 3 rodadas do roteiro de 70 s no desktop, no Chrome e no Firefox, pelos dois caminhos, mais 1 rodada informativa no M35.

**Ramo:** `task/TASK-SPIKE-006`, a partir da `main`.

<!-- mentor:plano:fim -->

## Execução até a validação (12/12/2026)

- O candidato está em `codigo/bevy/` e as peças comuns em `codigo/web/comum/`. O relatório é `docs-mentor/rascunhos/analises/relatorios/2026-12-12--e2-f3a-bevy-web.md`.
- O crate passou na checagem de tipos de primeira. Os shaders do Bevy 0.20 são WESL (`import`, `@if`, `constants::MATERIAL_BIND_GROUP`): a sintaxe foi lida no código-fonte do `bevy_pbr` e no exemplo `extended_material.wesl` da v0.20.0.
- No release, o download em brotli ficou em 6,0 MB no WebGPU e 6,5 MB no WebGL2. O roteiro no WebGL2 (navegador embutido) deu 60 FPS nas 3 câmeras, r = 0,44 e o digest da F1. O primeiro quadro levou 14,6 s; a linha do tempo está no relatório.
- As bolas conferem com a folha do oráculo.
- Os gates (tipos, lint, testes, build e determinismo) passaram, e o código do produto não mudou.
- Ainda falta: o WebGPU, o Firefox, as 3 rodadas e o M35, todos com o mantenedor. O navegador embutido não tem WebGPU, e o Claude in Chrome estava desconectado.

## Medidas do mantenedor e diagnóstico do M35 (13/12/2026)

- **Desktop:** os quatro critérios eliminatórios passam no Chrome (WebGPU e WebGL2) e no Firefox (WebGL2; não há WebGPU no Firefox do Linux).
  - Primeiro quadro: 3,0 e 3,2 s a frio.
  - FPS médio: 82 a 86 no WebGPU e 103 no WebGL2, com 1% low entre 31 e 54.
  - Os números estão no relatório.
- **Aparência:** o mantenedor achou os caminhos praticamente iguais. O `?show` derruba o FPS.
- **M35:** a cena roda a 0,5 FPS.
  - **Diagnóstico:** a página ganhou `?sem_estudio` e `?escala=0.5`, que deram 0,6 e 1,3 FPS.
  - **Detalhe técnico:** a escala é feita pela página, porque o `scale_factor_override` do Bevy não reduz o canvas na web.
  - **Veredito do mantenedor:** "sem condições de rodar no navegador do celular".
- **Decisão do mantenedor:** o celular passa a contar na comparação das engines. Está registrada como Revisão 3 no plano do E2.

## A resposta
**No desktop, o Bevy 0.20 web passa nos quatro critérios eliminatórios. No navegador do Galaxy M35, não tem condições de rodar.**

- **Download:** 6,0 MB em brotli no WebGPU e 6,5 MB no WebGL2, dos quais 4,2 a 4,7 MB são o `.wasm`. São dois `.wasm`, porque o backend web do Bevy se escolhe na compilação.
- **Primeiro quadro:** 3,0 s (WebGPU) e 3,2 s (WebGL2) no Chrome a frio; 1,0 a 1,8 s nas rodadas seguintes; 1,7 s no Firefox.
- **FPS no desktop**, monitor de 120 Hz:
  - Chrome WebGPU: 82 a 86 de média;
  - Chrome WebGL2: 103;
  - Firefox WebGL2: 89 a 134 (o Firefox do Linux não tem WebGPU).
  
  O 1% low fica entre 31 e 54. O WebGPU do Chrome rende menos que o WebGL2, provavelmente pelos efeitos que só ele liga.
- **Recuo WebGL2:** funciona com a cena inteira. Perde a luz ambiente gerada do `.hdr`, o SSAO e o clustering na GPU.
- **Bolas:** o `bola.wgsl` da F2 entrou sem mudar uma linha, dentro de um fragment WESL. O resultado confere com a folha do oráculo.
- **Física:** o mesmo digest `34fd7be2d5a90bd0` e os mesmos números em todas as rodadas, nos três navegadores e no celular.
- **M35:**
  - cena inteira: 0,5 FPS;
  - sem o estúdio: 0,6 FPS;
  - sem o estúdio e com um quarto dos pixels: 1,3 FPS.
  
  O estúdio quase não pesa, e a resolução não explica tudo. O mantenedor julgou o resultado sem condições de rodar no celular e decidiu que o celular volta a contar na comparação das engines (Revisão 3 do plano do E2).
- **Beleza:** o mantenedor achou os dois caminhos praticamente iguais. O `?show` (luzes de show e neblina) derruba o FPS.

Relatório: `docs-mentor/rascunhos/analises/relatorios/2026-12-12--e2-f3a-bevy-web.md`.

## O que foi descartado
O spike é descartável: o crate `codigo/bevy/` e a página `web/bevy/` não entram no produto. As fontes ficam versionadas com `git add -f`, como na F1 e na F2. Os pacotes gerados (`pkg-*`, `bola.wesl`, `tamanhos-*.json`) e as medidas em `saida/` ficam fora do git.

**Sobrevivem:**
- `web/comum/reprodutor.js` e `web/comum/medidas.js`, que a F3b e a F3c reusam;
- os modos `?sem_estudio` e `?escala`, que a Revisão 3 exige de toda página de candidato;
- o rótulo `variante` nas medidas;
- a leitura do `.hdr` sem `std::fs` (`hdr.rs`) e o porte do `bola.wgsl` para o material estendido do Bevy, úteis se a F4 escolher o Bevy.

**Desvios do plano:**
- **Escala por CSS:** a escala de resolução é feita pela página, porque o `scale_factor_override` do Bevy não reduz o canvas na web.
- **Diagnóstico e Revisão 3:** o M35 rodou 3 rodadas e 2 de diagnóstico, no lugar da 1 informativa, por pedido do mantenedor.

## A tarefa que isto destrava
`TASK-SPIKE-007` (F3b, Babylon.js) e `TASK-SPIKE-008` (F3c, Three.js), que reusam o reprodutor, as medidas e o roteiro. Pela Revisão 3, elas medem 3 rodadas no M35 contra 30 FPS e 10 s, com `?sem_estudio` e `?escala`. Depois vem a `TASK-SPIKE-009` (F4), que compara os três candidatos.

## Desfecho e Validacao Real
**Validação manual:** o mantenedor rodou o roteiro de 70 s 16 vezes:
- 3 no Chrome WebGPU;
- 4 no Chrome WebGL2;
- 4 no Firefox (WebGL2);
- 3 no Galaxy M35, mais 2 de diagnóstico.

**O que ele julgou:**
- **Aparência:** praticamente a mesma nos dois caminhos.
- **`?show`:** com FPS ruim.
- **Celular:** *"muito ruim, sem condições de rodar no navegador do celular"*. Com isso, decidiu que o celular volta a contar na comparação das engines (Revisão 3 do plano do E2).

**Critérios de aceite:**
1. A cena de referência roda no Chrome pelo WebGPU, com o sorteio da semente 1 tocando em tempo real a partir do Worker da F1. No Firefox do Linux, que não tem WebGPU, a página cai sozinha no WebGL2.
2. O WebGL2 forçado funciona. O que cai está no relatório: a luz ambiente gerada, o SSAO, o OIT, a profundidade de campo e o clustering na GPU.
3. O porte do `bola.wgsl` confere com a `oraculo_folha.png` no modo `?oraculo`.
4. As medidas do contrato estão em `saida/medidas/`. O M35 teve 3 rodadas e 2 de diagnóstico, no lugar de 1 informativa.
5. `git diff --stat main -- crates/ src/ assets/ Cargo.toml Cargo.lock` vazio.

**Gates:** tipos, lint, testes, build e determinismo passaram em 12/12 por `task gates`. Depois disso, só o laboratório mudou.

**Revisão de task:** 3 achados.
- O rótulo da tarefa fixo no `medidas.js`: corrigido.
- O rótulo de escala não aplicada: corrigido.
- O `requestAdapter()` sem limite de tempo: dívida, aplicada na F3b e na F3c.

**Armadilhas:**
- **Navegador embutido do Claude:** não tem adaptador WebGPU nesta máquina, e o `requestAdapter()` dele demora 3 s para dizer isso. O primeiro quadro de 14,6 s medido lá era do ambiente.
- **Painel oculto:** com o painel do navegador escondido, o rAF desacelera e as medidas saem erradas.
- **Escala de resolução:** na web, o `scale_factor_override` do Bevy não reduz o canvas, porque o winit dimensiona o canvas pelo elemento pai. A escala de resolução tem de ser feita pela página.
- **Recompilar no lugar:** recompilar um pacote enquanto o celular o carrega troca o `.wasm` no meio do download. Recompile só depois das rodadas.
- **`pgrep -f` em laço de espera:** acha o próprio comando e nunca sai.

```json mentor:memoria
{
  "resultado": "Bevy 0.20 web passa nos quatro eliminatorios do desktop (6,0/6,5 MB brotli; primeiro quadro 3,0/3,2 s a frio; 82-86 FPS WebGPU e 103 WebGL2 no Chrome, 89-134 no Firefox WebGL2; recuo WebGL2 funcionando) com o bola.wgsl da F2 sem mudanca e o digest da F1 em todas as rodadas, mas desenha a 0,5 FPS no Galaxy M35 (0,6 sem estudio, 1,3 com um quarto dos pixels). O mantenedor tornou o celular criterio de comparacao (Revisao 3 do E2).",
  "aprendizados": [
    "No Bevy 0.20 o backend web e escolhido na compilacao: dois .wasm e a pagina escolhe por navigator.gpu; o requestAdapter precisa de limite de tempo (5,7 a 13,9 s no M35).",
    "Shaders de material do Bevy 0.20 sao WESL (import, @if, constants::MATERIAL_BIND_GROUP); um WGSL de referencia entra sem mudanca colado a um fragment WESL.",
    "No Chrome do desktop o caminho WebGPU do Bevy rendeu menos que o WebGL2 (83 x 103 FPS), provavelmente pelos efeitos que so ele liga (env map gerado, clustering na GPU).",
    "scale_factor_override do Bevy nao reduz o canvas na web; escala de resolucao se faz pela pagina (pai menor e canvas ampliado por CSS).",
    "No M35 o estudio quase nao pesa e um quarto dos pixels so dobra o FPS: sobra um custo fixo de centenas de ms por quadro no Bevy WebGL2 movel."
  ],
  "limites_conhecidos": [
    "A causa do custo fixo no M35 nao foi isolada (clustering na CPU, luzes de area LTC ou driver Mali via ANGLE).",
    "Firefox no Linux sem WebGPU: o caminho WebGPU so foi medido no Chrome.",
    "O 1% low ficou entre 31 e 54 no desktop; o criterio do E2 e so a media.",
    "As medidas foram feitas sem limite de tempo no requestAdapter."
  ]
}
```
