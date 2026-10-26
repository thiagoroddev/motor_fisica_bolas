# TASK-BG-002 · Bola em contato com o chão atravessa as paredes no solver

<!-- mentor:plano:inicio -->
## Plano aprovado (Portão 1 · 25/10/2026)

**Problema confirmado pelo mantenedor nos dois modos:** com a bola em contato com o chão, `step_single_ball` (`src/physics/solver.rs`) entra no ramo `is_grounded`, calcula só o rolamento e retorna, sem testar paredes nem teto. No ar, ela colide normalmente. Experimento sem janela na sala padrão do principal (6×8 m): lançada no ar a 8 m/s, bate e volta (x máximo 2,92 m com a parede em 3,00 m), mas depois rola até a parede oposta e sai (x final −9,18 m); rolando a 3 m/s, atravessa e para em x = 5,25 m.

**Por que não basta “descolar” a bola do chão:** no ramo do ar, o piso tem tempo de impacto zero com a bola apoiada; o solver a devolve ao rolamento e para antes de chegar à parede.

**Correção:**
1. Extraio o tratamento do encontro com um plano para uma função auxiliar, sem mudar a lógica: contato contínuo viscoelástico ou impulso instantâneo, conforme `use_continuous_contact`, com atrito e giro. O ramo do ar passa a chamá-la.
2. No ramo de rolamento, antes de rolar, a bola calcula o tempo até encostar numa parede (planos com normal quase horizontal), com a mesma `analytical_toi_sphere_plane` de hoje. Se não encosta no passo, nada muda. Se encosta, rola até o instante do toque e entra na mesma função de encontro, exatamente como uma bola no ar que bate na parede. Se o atrito com a parede lançar a bola para cima, ela sai do rolamento e o ramo do ar continua.
3. O teto não entra (bola rolando não o alcança). Nenhuma física nova: só a ordem de quem é testado.

Isso muda o modo principal, que é o objetivo: bola rolando contra a parede passa a voltar, nos dois modos.

**Critérios de aceite:**
0. Gates do produto passam.
1. Testes de regressão na sala padrão do principal (6×8 m): bola rolando a 3 m/s contra a parede não passa dela e volta, com contato contínuo ligado e desligado; a bola lançada no ar do experimento fica dentro da sala até parar.
2. Sem efeito colateral: rolar paralelo à parede não gera impacto; longe das paredes, rolamento e repouso iguais; teste da bola no ar contra a parede para provar que o caminho do ar não mudou.
3. Benchmark sem janela com relatórios idênticos aos commitados (usa só o piso).
4. Validação manual: nos dois modos, a bola que chega rolando à parede bate e volta.

**Riscos:** pequeno pulo da bola ao bater rolando, pelo atrito com o giro (física real); bolas que já saíram da sala antes da correção não voltam; a extração mexe no coração do solver, por isso o benchmark byte a byte e o teste da bola no ar.

**Alternativas:** descolar a bola e reaproveitar o ramo do ar (não funciona, pelo motivo acima); regra de parede só no modo carrinho (descartada pelo mantenedor: o defeito é dos dois).

**Proporcionalidade:** pediram corrigir a bola que atravessa a parede; proponho uma função extraída, uma checagem a mais no ramo de rolamento e testes, num arquivo só.

**Decisões aplicáveis:** `bevy-ball-physics.md` (solver próprio como única autoridade da bola) e `rust.md` (f64, sem alocação no laço de subpassos).

**Habilidades:** `bevy-ball-physics` e `physics-test-validator`.

**Avaliação:** tamanho P; complexidade moderada, dominada pelo raciocínio sobre o estado da bola; perfil avançado, esforço alto.

**Varredura obrigatória:** nada novo.
<!-- mentor:plano:fim -->

## Decisoes tomadas
- O encontro com um plano (contato contínuo ou impulso instantâneo) saiu do laço do ramo do ar para `begin_plane_encounter`, que devolve o que o laço faz em seguida (`PlaneEncounter::Stop`, `ContinueWith`, `Advance`), preservando os `break`/`continue` originais.
- No ramo de rolamento, `earliest_wall_contact` acha o primeiro toque em plano de normal quase horizontal (|n.y| < 0,5) dentro do passo; a bola rola até ele e entra no mesmo encontro. Se sai da parede rente ao piso, volta a rolar no que sobra do passo; se o atrito a lançou para cima, o ramo do ar segue no passo seguinte.
- O teto ficou de fora, como no plano: bola rolando não o alcança.

## O que nao foi feito, e por que
Bolas que já tinham saído da sala antes da correção não são trazidas de volta; nenhuma mudança no ramo do ar além da extração.

## Testes de descoberta
- Antes da correção, a referência do caminho no ar foi capturada com o solver original (posição, velocidade e giro após 400 passos, bola que bate na parede ainda no ar, contato contínuo ligado e desligado) e virou o teste `caminho_no_ar_igual_ao_de_antes` (tolerância 1e-12); passou depois da extração.
- O teste da bola lançada que sai pela parede oposta passou antes da correção na primeira escrita, porque usava a sala de 4 m e a bola de futebol de campo; o experimento original usou sala de 3 m e bola de futsal. Refeito com a configuração do experimento, falhou como devia (x = −3,001) antes da correção.
- Vermelho registrado com 3 testes falhando (rolando com contato contínuo, rolando com impulso instantâneo, lançada que sai pela parede oposta); verde com 50 testes. Benchmark headless com os 10 relatórios idênticos aos commitados; os dois modos abriram e fecharam sem erro.
- **Anomalia relatada na validação:** o mantenedor viu, no modo carrinho, a bola ganhar força anormal ao tocar a parede em 2 de 5 tentativas. Varredura sem janela de 3.000 lançamentos determinísticos com `BallLaunchConfig::execute_on_ball` (lançamento direto, posição, direção, inclinação, velocidade e giros variados, bola de futebol de campo, sala 44×8×24 m), marcando quando a energia total fora de contato sobe mais de 2%: 68 casos depois desta correção e **60 com o solver de antes dela** (mesmos casos e números, inclusive 51 J → 4.120 J). O defeito é anterior, no contato contínuo com a parede; esta correção expôs 8 casos de bolas rolando que antes atravessavam a parede. Nos casos, a bola está em contato contínuo com uma parede, rente ao chão (y ≈ 0,114 m) e girando, e sai com velocidade normal à parede muito maior (até 137 m/s). Hipótese testada e refutada: penetração profunda no início do contato (compressões medidas de 0,7 a 6,8 mm). O retorno da mola pode devolver até 1,15× por desenho (ganho por amassamento, F7/F8), o que não explica o salto. Diagnóstico fica para tarefa própria; a varredura serve de teste de regressão.

## Aprendizados
- Teste de regressão que passa antes da correção não prova nada: o da bola que sai pela parede oposta só discriminou depois de usar a configuração exata do experimento (sala de 3 m, bola de futsal).
- Capturar a referência numérica antes de mexer permite provar que uma extração não mudou o comportamento (tolerância 1e-12).
- Defeito intermitente na janela pede varredura automática com uma grandeza que não pode subir (energia total); assim se separa defeito novo de defeito antigo comparando com o solver anterior.

## Roteiro Sugerido de Validacao Manual (Usuario)
1. Modo principal (`cargo run`): lance a bola baixa (pouca inclinação) para ela chegar rolando a uma parede; ela deve bater e voltar. Lance também no ar contra a parede, como sempre: deve continuar igual.
2. Modo carrinho (`cargo run -- --carrinho`), no lançador (`Enter`): lance a bola rolando contra a parede lateral e contra o fundo do gol (a bola passa a rede, que ainda não tem colisão, e deve voltar da parede da sala).
3. Observe se, ao bater rolando, a bola dá um pequeno pulo pelo atrito com o giro.

## Desfecho e Validacao Real
A bola em contato com o chão passou a colidir com as paredes nos dois modos: o encontro com um plano saiu do ramo do ar para `begin_plane_encounter` sem mudar a lógica, e o ramo de rolamento acha o primeiro toque numa parede (`earliest_wall_contact`), rola até ele e entra no mesmo encontro. O caminho no ar ficou idêntico à referência capturada antes da mudança (1e-12), o benchmark headless segue com os 10 relatórios iguais aos commitados, e o mantenedor validou nos dois modos que a bola rolando bate e volta.

Armadilhas: o teste da bola que sai pela parede oposta passou antes da correção até usar a sala de 3 m e a bola de futsal do experimento. Na validação, o mantenedor viu a bola ganhar força anormal ao tocar a parede em 2 de 5 tentativas; uma varredura de 3.000 lançamentos mostrou ganho de energia em 60 casos com o solver anterior e 68 com o corrigido, no contato contínuo com a parede. O defeito é anterior a esta tarefa e vai para tarefa própria, com a varredura como teste.

Gates: tipos, lint, testes (50) e build aprovados; vermelho registrado antes da implementação com 3 testes falhando. Critérios 0–4 evidenciados.

Varredura obrigatória: segurança, nada novo; dados pessoais, nada; performance, uma checagem a mais por subpasso com a bola rolando, sem alocação; requisitos, o comportamento previsto para a arena do RF-3 (bola quicando nas paredes) passa a valer para a bola rolando; gates, executaram de fato, com o vermelho registrado.

```json mentor:memoria
{
  "resultado": "Bola em contato com o chão colide com as paredes nos dois modos; caminho no ar idêntico e benchmark igual; validado pelo mantenedor.",
  "aprendizados": [
    "No ramo do ar, o piso tem tempo de impacto zero com a bola apoiada; a parede precisa ser tratada dentro do ramo de rolamento.",
    "Referência numérica capturada antes da mudança prova que a extração não alterou o caminho no ar.",
    "Varredura de energia separa defeito novo de antigo: o ganho no contato com a parede já existia (60 de 3.000 antes, 68 depois)."
  ],
  "limites_conhecidos": [
    "Ganho de energia intermitente no contato contínuo com a parede, para tarefa própria.",
    "Durante o contato com a parede, o piso fica ignorado; num canto, a segunda parede fica para o subpasso seguinte."
  ]
}
```
