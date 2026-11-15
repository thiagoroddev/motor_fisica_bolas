# TASK-RF-024 · Dossiê de pesquisa da bola de sorteio

F1 do épico `TASK-RF-023` (simulador de sorteio de alta fidelidade). Plano do épico: `docs-mentor/rascunhos/planejamentos/2026-11-15--simulador-de-sorteio-de-alta-fidelidade.md`.

## Plano aprovado no Portão 1 (15/11/2026)

O plano integral está em `plano` no `TASK-RF-024.json`. Resumo do que foi aprovado:

- **Entrega:** cinco arquivos novos em `docs/Pesquisas/pesquisas-estruturadas/pesquisa-bolas/bola-de-sorteio/`, no padrão da `superball/`: o processo de pesquisa e as quatro etapas (levantamento estático, comportamento dinâmico, síntese e variáveis do motor). Sem código.
- **A ficha pedida pelo mantenedor** é o arquivo 3, a síntese: um valor para cada campo de `BallProfile`, com faixa, situação e fonte. A *Ficha técnica e auditoria no código* fica para depois do código, na F2 (decisão D1 do épico).
- **Critérios de aceite:**
  1. o arquivo 3 tem os 22 campos de `BallProfile` (comando automático);
  2. cada valor traz faixa, situação e fonte, sem mistura de amostras;
  3. o processo de pesquisa lista todas as perguntas com estado e link;
  4. a síntese termina com a matriz de suficiência e o veredito para a F2;
  5. nenhum arquivo de código ou de build muda;
  6. o `verificar` aprova e o plano do épico continua íntegro.

  Os critérios 2 a 4 são conferidos pela validação manual do mantenedor.
- **Quem conduz:** o Claude, uma frente por vez, com fonte direta; o roteiro versionado permite refazer qualquer frente em outra IA.
- **Alternativas consideradas:** ensaio físico próprio com bolas de 50 mm, e pedido de dados ao fabricante ou à Caixa. As duas ficaram fora desta fatia.
- **Riscos declarados:** poucos dados medidos; não importar valores da Super Ball; faixa de velocidade como hipótese; fonte secundária e resposta de IA não contam como fonte direta; nenhum nome de arquivo com `:`.

## Decisões tomadas

- **Âncoras da restituição:**
  - a bola de lacrosse, a única bola esportiva de borracha maciça com norma de desempenho publicada (NOCSAE ND049-19: 0,60 a 0,70 a 26,8 m/s);
  - a regra antiga de queda da lacrosse (0,77 a 0,84 a 6 m/s, fonte secundária);
  - a resiliência de compostos de borracha natural (Ismail et al. 2019: 70,55 a 75,43%, e ≈ 0,84 a 0,87).

  A tabela proposta vai de 0,85 a 0,65 e fica no meio das faixas.
- **Dureza:** sem dado da bola real. Adotei 55 Shore A (50 a 60), sustentado pela compressão normativa da lacrosse convertida por Hertz e Gent (de 47 a 55 Shore A). Rigidez, deformação e tempo de contato saem de Hertz com essa dureza.
- **Atrito da bola igual ao de borracha contra borracha (1,00 e 0,85), não ao de borracha contra policarbonato.** O solver combina bola e superfície pela média, então, com a mesma regra no contato entre bolas da F4, duas bolas de sorteio terão exatamente a base. O policarbonato vira superfície própria na F5.
- **`hard_limit_m` de 13 mm** para não truncar a queda de 10 m da suíte, sabendo que Hertz já não vale nessa deformação.
- **`axial_spin_decay_ground` de 40**, derivado do torque de pivô de Hertz e ajustado à forma que o solver usa (base × μ_k da superfície).
- **Magnus, decaimento do giro no ar e `spin_drag_slope`** iguais aos da Super Ball (também esfera lisa), declarados como hipótese. São desprezíveis no globo.
- **A especificação da SmartPlay** entrou como fonte secundária (página de entusiastas citando a ficha), porque o PDF original responde 404.
- **Rodada 2 (NotebookLM, pedida pelo mantenedor):** as respostas chegaram sem as citações. Só entrou no dossiê o que foi conferido no original:
  - Wang et al. 2025 (esfera de NBR);
  - Gugan 2000, conferido por He e Wettlaufer;
  - a relação dureza–módulo de Qi, Joyce e Boyce (2003);
  - o condicionamento da NOCSAE;
  - Tuononen 2016 (atrito contra vidro);
  - a tese de Cermik 2017 (lacrosse com 0,82 constante de 0,8 a 3,6 m/s), conferida no caderno a partir do link enviado pelo mantenedor.

  As tabelas de atrito e as afirmações novas sobre bolas de sorteio ficaram fora. Abrindo as citações no caderno, elas saíram de relatórios gerados pela função de pesquisa do próprio caderno, não de medições. Nenhum valor do perfil mudou; mudaram as faixas de rigidez, deformação e tempo de contato. O balanço está no roteiro, seção "Resultado da rodada 2".
- **Rodada 3 (outras IAs com busca na web, respostas coladas pelo mantenedor):** entrou no dossiê só o que foi conferido no original:
  - o texto integral da ND049-19, que confirma 130 ± 20 lbf; uma das respostas dizia 100 a 300 lbf;
  - a Pierce-Roberts, fabricante de bola de sorteio de borracha natural de 2 in com ±0,25 g;
  - Xu, Zhou e Persson 2025: borracha de pneu contra vidro liso, μ cinético de 0,90 a 1,40;
  - os detalhes da bola de 42 mm de Gorin et al.

  Os valores de atrito do perfil não mudaram. A medição em vidro os coloca do lado baixo; o par com policarbonato continua sendo da F5.

## O que não foi feito, e por quê

- **O PDF da norma NOCSAE não foi lido inteiro.** Ele vem criptografado, e ler exigiria instalar uma biblioteca de PDF (baixar software sem pedir). Os valores vêm da página da NOCSAE e de trechos do PDF indexados pela busca.
- **Atrito de borracha contra policarbonato:** nenhuma medição publicada encontrada. Ficou como lacuna, bloqueadora da F5.
- **Não pesquisados:** Magnus e decaimento do giro no ar (desprezíveis no globo) e a variação da resiliência com a temperatura (só qualitativa na ISO 4662).
- **Citados sem leitura do original:** Cross (2002), "Grip-slip behavior of a bouncing ball", e Greenwood, Minshall e Tabor (1961). As fórmulas usadas estão escritas no arquivo 2 para conferência.
- **Ensaio caseiro** (queda filmada e plano inclinado com bola real): fora do escopo. Fica recomendado antes da F5, como tarefa nova a decidir pelo mantenedor.
- **Globo, captura e velocidades reais no globo:** são da F3.

## Testes de descoberta

- A checagem automática dos 22 campos (critério 1) foi vista falhando antes de existir a síntese ("FALTA 22 de 22") e passando depois ("OK: 22 campos").
- Nenhum outro teste, porque a fatia não tem código.

## Aprendizados

- **Leitura do solver:**
  - o atrito do par é a média da base da bola com o μ da superfície;
  - a restituição tangencial e o rolamento são multiplicados por fatores da superfície;
  - o rolamento soma um arrasto residual com C_D fixo de 0,35;
  - `soft_limit_m` e `damping_ratio_ref` de `ElastomerPowerLaw` não são lidos.
- **Super Ball:** o `axial_spin_decay_ground` dela (2,0) fica muito abaixo do que o torque de pivô de Hertz dá para uma esfera de borracha deste tamanho. Registrado no arquivo 3 para quem revisar a Super Ball.
- **Mentor:** o `verificar` reprova o marcador de campo pendente em tarefa ainda não iniciada. Por isso a composição da fatia ficou `null` até o fechamento. O `task finalizar` também barra a narrativa que só cita esse marcador ao pé da letra, então ele não pode aparecer escrito nem como exemplo.
- **Mentor e nomes acentuados:** o `task finalizar` compara os arquivos alterados no Git com o `plano.muda`. Com a configuração padrão do Git (`core.quotepath` ligado), os nomes com acento saem escapados em octal (`\303\255`) e não batem com os nomes declarados. O fechamento rodou com `core.quotepath=false` só naquele comando, por variável de ambiente, sem mudar a configuração do repositório. Registrado como achado fora do escopo no plano do épico.
- **Mentor e requisito de épico:** ao fechar a tarefa, o `task finalizar` marcou o RF-7 inteiro como implementado. Ele faz isso com qualquer tarefa do tipo RF, mesmo que seja fatia de um épico aberto. Com autorização do mantenedor, o `status` do RF-7 voltou para `pendente` e o `implementado_em` para `null` em `docs-mentor/requisitos/requisitos.json`. O vínculo com esta tarefa, gravado pelo mentor, foi mantido, e as vistas foram regeneradas com `node mentor.mjs gerar`. Também registrado como achado no plano do épico.
- **PDFs:** a norma NOCSAE vem criptografada. Os outros PDFs (Morrison e Cross) têm o texto em streams FlateDecode, que dá para extrair com a biblioteca padrão do Python (zlib), sem instalar nada.
- **Ambiente:** esta máquina Windows não tem Rust. Os gates de Rust ficaram `NÃO EXECUTADO`, com motivo.
- **NotebookLM:** ao copiar uma resposta, os marcadores de citação se perdem. Para servir de fonte, a resposta precisa vir com o nome da fonte de cada número. Mesmo com o caderno limitado às fontes, ele errou:
  - atribuiu uma fórmula ao autor errado;
  - misturou dois ensaios da norma da lacrosse;
  - descreveu como borracha uma bola 40 vezes mais rígida;
  - apresentou tabelas de atrito tiradas de um relatório que o próprio caderno gerou, que aparece na lista de fontes como se fosse uma fonte;
  - atribuiu à lacrosse um tempo de contato de outro caso da mesma tese.

  Relatórios gerados (título que repete a busca, marcadores `[cite: N]`) precisam sair das fontes marcadas antes da pergunta. A regra entrou no roteiro.
- **Rigidez:** na mesma dureza Shore A, as três relações publicadas (Gent, BS 903, Qi, Joyce e Boyce) dão módulos que diferem até 1,6 vez. Por isso, rigidez derivada de dureza tem incerteza maior do que a da própria dureza.

## Roteiro Sugerido de Validação Manual (Usuario)

1. Abrir `docs/Pesquisas/pesquisas-estruturadas/pesquisa-bolas/bola-de-sorteio/3. Síntese em uma única bola de sorteio.md`.
2. Conferir, campo a campo, valor, faixa, situação e origem na tabela da seção 1.
3. Conferir que os valores iguais aos da Super Ball (`magnus`, `spin_decay_air`, `spin_drag_slope`, `sleep_velocity_threshold`) estão declarados como hipótese ou decisão de projeto.
4. Ler a matriz de suficiência (seção 6) e o veredito (seção 7) e decidir se a F2 pode começar com esses valores.
5. Decidir se quer o ensaio caseiro antes da F5.

## Desfecho e Validacao Real

**Resultado:** dossiê entregue com os cinco arquivos e as respostas brutas da rodada 2 (`Resposta - rodada 2 - NotebookLM.md`). A síntese tem os 22 campos de `BallProfile`. O veredito diz que a pesquisa basta para a F2 (a bola sozinha), com os valores dinâmicos declarados como hipótese ancorada. Bloqueiam a F4 e a F5, não a F2: o atrito entre bolas, o atrito entre bola e policarbonato e a restituição medida da bola real.

**Gates:**
- critério 1 evidenciado pelo mentor (código 0);
- critério 5 evidenciado com `git diff --stat --exit-code -- src Cargo.toml Cargo.lock` (código 0);
- `tipos`, `lint`, `testes` e `build` em `NÃO EXECUTADO`, com motivo: sem código, e sem Rust nesta máquina.

**Validação manual:** aprovada pelo mantenedor em 15/11/2026, depois das rodadas 2 e 3. O mantenedor revisou o arquivo 3 pelos passos do roteiro acima (campos, herdados da Super Ball, alvos da suíte, matriz e veredito) e o aprovou como base da F2. Registrada com `node mentor.mjs task validar TASK-RF-024 --aprovado`. A decisão sobre o ensaio caseiro antes da F5 (passo 5 do roteiro) ficou em aberto.

```json mentor:memoria
{
  "resultado": "Dossiê da bola de sorteio em pesquisa-bolas/bola-de-sorteio/: perfil sintetizado de esfera maciça de borracha natural de 66 g e 50 mm, com os 22 campos de BallProfile, tabelas de restituição e arrasto, alvos para a suíte headless e esboço do CANONICAL_LOTTERY_DRAW para a F2.",
  "aprendizados": [
    "Não há ensaio dinâmico publicado de bola de sorteio; a bola de lacrosse (NOCSAE ND049-19) é a âncora normativa mais próxima de borracha maciça.",
    "O solver combina o atrito pela média entre bola e superfície; a base da bola de sorteio é a de borracha contra borracha, para servir também ao contato entre bolas.",
    "ElastomerPowerLaw com k_ref = 52.700 N/m, delta_ref = 4 mm e expoente 1,5 reproduz a constante de Hertz da bola a 55 Shore A.",
    "soft_limit_m e damping_ratio_ref de ElastomerPowerLaw não são lidos pelo solver.",
    "Na mesma dureza Shore A, Gent, BS 903 e Qi, Joyce e Boyce dão módulos que diferem até 1,6 vez; a rigidez derivada de dureza herda essa incerteza.",
    "Respostas do NotebookLM copiadas perdem as citações; só entram no dossiê depois de conferidas no original.",
    "Relatórios gerados pela função de pesquisa do caderno aparecem como fontes; as tabelas de atrito da rodada 2 saíram de um deles. Excluí-los das fontes marcadas antes de perguntar.",
    "Bola de lacrosse maciça (63 mm, 146 g) tem restituição constante de 0,82 de 0,8 a 3,6 m/s contra madeira (Cermik 2017)."
  ],
  "limites_conhecidos": [
    "Dureza, restituição, atrito, rolamento e frenagem de giro são hipóteses ancoradas, não medições da bola real.",
    "Sem medição de atrito de borracha contra policarbonato nem entre duas bolas; bloqueia a F4 e a F5.",
    "Parede fina do globo pode reduzir a restituição (teoria de Zener); risco registrado para a F5.",
    "Magnus, decaimento do giro no ar e efeito da temperatura não foram pesquisados."
  ]
}
```
