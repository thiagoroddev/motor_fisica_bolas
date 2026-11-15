# TASK-RF-026 · Inventário e pesquisa de contato entre bolas e do globo de sorteio

F3 do épico `TASK-RF-023` (simulador de sorteio de alta fidelidade). Plano do épico: `docs-mentor/rascunhos/planejamentos/2026-11-15--simulador-de-sorteio-de-alta-fidelidade.md`.

## Plano aprovado no Portão 1 (15/11/2026)

O plano integral está em `plano` no `TASK-RF-026.json`. Resumo do que foi aprovado:

- **Pedido:** pesquisar antes do código, e só o que o projeto ainda não tem, o contato entre bolas e o globo de sorteio. Pela resposta do mantenedor à pergunta P3 do épico, o globo de referência é a Stresa da Ryo-Catteau (esfera de 700 mm, rotação reversa dupla, até 100 bolas).
- **Entrega, sem código:**
  - **Pesquisa 12, física geral:** em `pesquisa-fisica-geral/Pesquisa 12. Contato entre bolas/`, com pergunta e resposta. Inventário do que já existe e as perguntas G1 a G7. A saída é a lei de contato recomendada para a F4, com casos de validação.
  - **Modo Sorteio:** em `pesquisa-modos/Sorteio/`, com o roteiro (perguntas S1 a S7) e o arquivo do globo Stresa no modelo de pesquisa por modo (seções 1 a 7), terminando na matriz de suficiência para a F4 e a F6.
  - **Índices e épico:** registrar a Pesquisa 12 e o modo Sorteio nos índices, e ajustar o contrato do globo no épico.
- **Critérios de aceite:**
  1. G1 a G7 na pergunta e na resposta (comando automático);
  2. S1 a S7 no roteiro e seções 1 a 7 no arquivo do globo (comando automático);
  3. nenhum nome de arquivo com dois-pontos (comando automático);
  4. nenhum arquivo de código ou de build muda;
  5. o `verificar` aprova;
  6. revisão manual da lei recomendada, dos casos de validação, do mecanismo da Stresa e das matrizes de suficiência.
- **Mudança de contrato aprovada:** o globo deixa de ser uma esfera girando num eixo horizontal e passa a ser a Stresa, com as 60 bolas de 66 g e 50 mm da Caixa.
- **Riscos declarados:**
  - pouca informação pública da Stresa;
  - a F6 pode crescer;
  - compatibilidade da Stresa com bolas de 50 mm;
  - relatório de IA não conta como fonte;
  - a pesquisa pode contestar a penalidade viscoelástica da D3, e nesse caso a objeção vem antes da F4.
- **Fora:** código (F4 e F6), calibração (F5), estatística de sorteios reais, o ar no globo (P4) e o tempo real (P2).

## Decisoes tomadas
- **Globo de referência (P3):** a Stresa, por escolha do mantenedor. O contrato do épico mudou de "esfera girando num eixo horizontal" para "esfera parada com duas peças coaxiais de barras girando em sentidos opostos num eixo horizontal".
- **Mecanismo da Stresa pela patente:** a página do fabricante só diz "double reverse rotation". O mecanismo veio da patente US6145836A da Ryo-Catteau: duas peças concêntricas com barras radiais, girando em sentidos opostos, e saída por alçapão ou recorte. Ele foi confirmado nas fotos do site, nas imagens do site oficial que o mantenedor enviou e nos vídeos das máquinas da Caixa.
- **Rotação calibrada por vídeo:** não há rpm de catálogo. A F6 calibra as duas rotações pela distribuição de alturas das bolas e pelo tempo entre capturas medidos em vídeo, e não pelo diagrama de regimes de tambor rotativo, porque a parede da Stresa não gira.
- **Lei de contato da F4 dentro da D3:** Hertz com grandezas do par, mola tangencial com histórico por par e limite de Coulomb, rolamento e pivô limitados, restituição e atrito por par com regra padrão. Os testes de Chung e Ooi com duas esferas (1, 7, 8 e 9) validam.
- **Detecção sem CCD:** 1.770 pares por subpasso bastam até 100 bolas; a maior velocidade relativa (cerca de 7 m/s) anda 7,3 mm num subpasso, contra 25 mm de raio.
- **Inventário da F3 corrigido no épico:** a P51 e a P52 não citam Cross 2007 nem Berdeni et al., e a resposta da Pesquisa 10 está vazia.

## O que nao foi feito, e por que
- **Ficha técnica da Stresa:** espessura da parede, dimensões das barras e rotações nominais não são públicas. O melhor caminho é pedir ao fabricante, um contato que só o mantenedor pode fazer.
- **Rotação do conjunto de trás:** não foi medida, porque as barras saem borradas a 30 quadros/s. A rotação da frente (cerca de 37 rpm) tem incerteza alta.
- **Fator de câmera lenta do vídeo de 2017:** não foi calibrado, porque a bola no tubo fica parada numa comporta e não cai livre.
- **Leitura integral de Chung e Ooi (2011), de Ai et al. (2011) e de Mellmann (2001):** só resumos e listas. Os números esperados dos testes e a escolha do modelo de rolamento ficam para o plano da F4.
- **Medições do par de borracha:** atrito borracha–borracha, restituição bola–bola e atrito contra acrílico não existem publicados. São da F5.
- **Ar dentro do globo (P4) e tempo real (P2):** fora do escopo, antes da F6 e da F4.

## Testes de descoberta
Nenhum: a fatia não tem código. As checagens automáticas (G1 a G7, S1 a S7, seções do globo, nomes sem dois-pontos) foram escritas no Portão 1 e rodadas no fechamento.

## Aprendizados
- **A Caixa usa máquinas com o desenho da Stresa da Ryo-Catteau** (esfera em pé, cubo com três barras, tubos no alto, rampa de exibição). Os vídeos oficiais da Caixa em 1080p e as fotos do site do fabricante são a melhor referência visual para a F6 e para o modelo 3D.
- **Material da parede:** o dossiê da bola e o épico supunham policarbonato. A Myosotis, da mesma linha e com 700 mm, é de "plexiglass", então a Stresa provavelmente também é de acrílico.
- **Vídeo como instrumento de medida:**
  - quadros a 30 por segundo resolvem a rotação de três barras só se ela for lenta, porque a imagem se repete a cada terço de volta;
  - a altura que as bolas atingem é uma medida mais robusta do que a rotação;
  - montar folhas de quadros com canvas no navegador funciona bem para inspecionar vídeos longos.
- **Motor:** as barras girando em 3D são técnica nova (hoje só há corpos que andam no plano do piso), registrada como risco da F6 no épico.
- **Fechamento no mentor:** dois contornos da F1 foram repetidos.
  - Rodar com `core.quotepath=false` só no comando, por causa do nome acentuado de um dos índices.
  - Com autorização do mantenedor, o RF-7 voltou para `pendente`, porque o `task finalizar` o marcou como implementado de novo. O vínculo com as duas fatias foi mantido, e as vistas foram regeneradas.
- O fechamento também exigiu `estado_da_arte` e `custo_de_oportunidade`, porque o esforço da IA era G, e a `composicao` da fatia. Os três foram preenchidos no fechamento com o que foi aprovado e feito; com esforço G, convém escrevê-los já no Portão 1.
- **Ambiente:** o projeto agora compila no Windows (Rust 1.100, Build Tools 2022, MuJoCo 3.17.0 para Windows). O `-Wl,-rpath` de Linux do `.cargo/config.toml` só gera o aviso LNK4044. O benchmark sobrescreve o `telemetry/ai_calibration_report.json` versionado.

## Roteiro Sugerido de Validacao Manual (Usuario)
1. Abrir `docs/Pesquisas/pesquisas-estruturadas/pesquisa-fisica-geral/Pesquisa 12. Contato entre bolas/Resposta - Contato entre bolas.md` e conferir o resumo para a F4 e a lei de contato, item a item, com fonte e situação.
2. Na mesma resposta, conferir os casos de validação (G6) e a matriz de suficiência.
3. Abrir `docs/Pesquisas/pesquisas-estruturadas/pesquisa-modos/Sorteio/01 - Globo Stresa, mistura e captura.md` e conferir o mecanismo (§2) e a situação de cada dado.
4. Conferir as velocidades (§4) e as rotações (§5).
5. Comparar a descrição com um vídeo da Caixa, por exemplo a transmissão de 15/11/2026 de 12:58 a 13:00.
6. Ler as matrizes de suficiência e os vereditos, e aprovar ou não o fundamento para a F4 e para o plano da F6.

## Desfecho e Validacao Real
**Resultado:** pesquisa entregue em duas linhas, sem código.
- **Pesquisa 12:** pergunta e resposta, com a lei de contato recomendada para a F4, os testes de validação e a matriz de suficiência.
- **Modo Sorteio:** o roteiro e o arquivo do globo Stresa, com mecanismo, velocidades, captura, cenários de validação e matriz para a F4 e a F6.
- **Índices:** a Pesquisa 12 e o modo Sorteio estão registrados.
- **Épico:** contrato do globo, F3, F5, F6, riscos e histórico atualizados.

**Gates:** os critérios automáticos (0 a 4) foram evidenciados com o mentor. Os quatro gates de código rodaram de verdade em 15/11/2026, com `node mentor.mjs task gates TASK-RF-026`, nesta máquina Windows recém-preparada, e todos saíram com código 0:
- `tipos` (`cargo check`, 119 s);
- `lint` (`cargo clippy -- -D warnings`);
- `testes` (`cargo test`);
- `build` (`cargo build`).

A fatia só muda documentação, então os gates confirmam que nada do código foi afetado. O mentor marcou o `build` com "insumos modificados durante a execução", porque a narrativa e o épico, em `docs-mentor/`, foram editados enquanto os gates rodavam.

**Validação manual:** aprovada pelo mantenedor em 15/11/2026, como base da F4 e da F6. Registrada com `node mentor.mjs task validar TASK-RF-026 --aprovado`.

```json mentor:memoria
{
  "resultado": "Pesquisa da F3: Pesquisa 12 (contato entre bolas: Hertz do par, mola tangencial com limite de Coulomb, rolamento e pivô, combinação por par, testes de Chung e Ooi) e modo Sorteio (globo Stresa da Ryo-Catteau: esfera parada de 700 mm com duas peças coaxiais de barras girando em sentidos opostos, captura por gravidade).",
  "aprendizados": [
    "A Caixa usa máquinas com o desenho da Stresa; os vídeos oficiais em 1080p e as fotos do fabricante são a referência visual.",
    "A parede da Stresa é provavelmente de acrílico (PMMA), não de policarbonato.",
    "Rotação das barras não é pública; calibrar pela altura das bolas e pelo tempo entre capturas em vídeo.",
    "Barras girando em 3D são técnica nova para o motor (F6)."
  ],
  "limites_conhecidos": [
    "Rotações nominais, espessura da parede e dimensões das barras desconhecidas.",
    "Números esperados dos testes de Chung e Ooi e escolha do modelo de rolamento dependem de ler os artigos na F4."
  ]
}
```
