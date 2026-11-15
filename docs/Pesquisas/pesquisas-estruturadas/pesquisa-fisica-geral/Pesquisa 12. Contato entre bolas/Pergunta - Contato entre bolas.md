# Pergunta · Pesquisa 12 · Contato entre bolas

Roteiro da física geral do contato entre duas bolas, aberto pela `TASK-RF-026` (F3 do épico `TASK-RF-023`, simulador de sorteio de alta fidelidade). Resposta: `Resposta - Contato entre bolas.md`, nesta pasta.

## Objetivo

Escolher, com evidência, a lei de contato entre duas bolas que a F4 vai implementar no solver próprio, e os casos de validação que provam que ela funciona. A lei vale para qualquer par de perfis (decisão D4 do épico). A calibração do par bola de sorteio–bola de sorteio fica para a F5.

**Limites dados pelo épico:**
- **D3:** penalidade viscoelástica contínua, com reação igual e oposta nas duas bolas nos mesmos micro-passos.
- **DIR-ADR-003-01:** física só no solver próprio; Rapier e Avian não podem ser a autoridade sobre a bola.
- **Contrato entre fatias:** SI, `f64`, 240 Hz com 4 subpassos e micro-passos de cerca de 20 µs.

## Escopo

- **Dentro:** contato normal entre duas esferas deformáveis, atrito tangencial e transferência de giro, resistência ao rolamento e ao giro entre bolas, muitos contatos ao mesmo tempo e bolas em repouso umas sobre as outras, combinação de dois perfis diferentes, casos de validação e detecção.
- **Fora:** o globo, a captura e a mistura (modo Sorteio, `pesquisa-modos/Sorteio/`), o código (F4) e a calibração (F5).

## O que o projeto já sustenta

| Documento | O que cobre | Situação para esta pesquisa |
|---|---|---|
| `01_fisica_inicial/06_bola_contra_bola.md` | geometria do contato, grandezas efetivas (m*, R*, E*), Hertz com R* e E*, restituição emergente pela energia de cada bola, μ do par pela média geométrica, troca de giro por impulso, detecção de todos os pares até cerca de 100 bolas e casos de validação (pêndulo de Newton, empilhamento ideal, Kajiyama, bilhar) | parcial: resumo inicial, sem fonte por item; o atrito está no modo impulsivo |
| `01_fisica_inicial/05_atrito_spin_rolamento.md` | mola tangencial de Mindlin com limite de Coulomb; k_t/k_n = 2/3 para ν = 0,5 (confirmado no catálogo) | já sustentado para bola contra superfície |
| `pesquisa-fisica-geral/Pesquisa 3 — contato deformável, Hertz e Hunt–Crossley/` | Hertz esfera–esfera e esfera–plano, lei de potência, Kelvin–Voigt, Hunt–Crossley (com a versão parametrizada pela restituição), Lankarani–Nikravesh e o problema da força negativa | já sustentado para o contato normal |
| `pesquisa-fisica-geral/Pesquisa 6. Como combinar material da bola + material da superfície/` | combinação de materiais entre bola e superfície | parcial: não trata dois perfis de bola |
| `pesquisa-fisica-geral/Pesquisa 10. Colisões em alta velocidade e CCD/` | só a pergunta; a resposta está vazia | desconhecido |
| `pesquisa-fisica-geral/Pesquisa 11. Timestep e estabilidade/` | passo de integração e estabilidade | parcial: não trata muitos contatos simultâneos |
| `pesquisas-iniciais-racunhos/temas-pesquisa/P51.md` e `P52.md` | bolas alinhadas: Kajiyama (2019), teoria com e = 1; nenhum dado real de contato entre bolas empilhadas | só referência candidata |
| `src/physics/solver.rs` | `analytical_toi_sphere_sphere` existe e não é chamado; `integrate_contacts` com micro-passos; atrito do par bola–superfície pela média aritmética | código atual (fonte primária do implementado) |

## Perguntas

Estados: **pendente**, **respondida**, **parcial** (há evidência, mas não para todas as condições) ou **lacuna** (sem evidência; vira hipótese de projeto).

| ID | Pergunta | Decisão que sustenta | Depende de | Estado |
|---|---|---|---|---|
| G1 | No contato normal entre duas esferas deformáveis, que lei de força e que amortecimento os códigos e estudos de elementos discretos (DEM) usam, e como o amortecimento se liga à restituição do par sem força de atração na separação? | Força normal da F4 | — | respondida (Resposta, G1) |
| G2 | No contato tangencial entre duas esferas que giram, que modelos (mola de Mindlin com limite de Coulomb, Coulomb regularizado, mola e amortecedor de Cundall e Strack) as fontes comparam, com que rigidez tangencial e com que resultado contra dados de impacto oblíquo? | Atrito e transferência de giro da F4 | G1 | respondida para o modelo (Resposta, G2) |
| G3 | Que modelos de resistência ao rolamento e ao giro (torção) entre partículas o DEM usa, com que parâmetros, e quando eles importam para o movimento de um conjunto de bolas? | Torques de rolamento e de pivô no contato entre bolas | G2 | parcial: família de modelos conhecida, parâmetros entre bolas desconhecidos (Resposta, G3) |
| G4 | Com vários contatos ao mesmo tempo e bolas em repouso umas sobre as outras, que condição de passo, que amortecimento e que modelo tangencial evitam tremor, ganho de energia e escorregamento lento numa pilha, segundo as fontes de DEM? | Estabilidade da cena com 60 bolas e critério de repouso | G1, G2 | parcial: mecanismos claros, prova no teste da F4 (Resposta, G4) |
| G5 | Como os códigos DEM combinam as propriedades de dois materiais diferentes num contato (módulo, restituição, atrito), e que regra serve ao contato entre dois perfis de bola do motor? | Combinação de perfis (D4) | G1, G2 | respondida para a regra (Resposta, G5) |
| G6 | Que casos de validação com números de referência (soluções analíticas, testes de referência de DEM, medições de impacto entre esferas) servem para provar a lei de contato da F4? | Testes da F4 | G1 a G5 | respondida para a lista; números no artigo de Chung e Ooi (Resposta, G6) |
| G7 | Na faixa de velocidade de um globo de sorteio e com o passo do motor, a detecção de contato entre 60 bolas precisa de detecção contínua (CCD) ou de estrutura espacial, e quanto custa testar todos os pares? | Detecção e custo da F4 | — | respondida, derivado (Resposta, G7) |

## Regras de evidência

As mesmas do dossiê da bola de sorteio (`pesquisa-bolas/bola-de-sorteio/processo de pesquisa - bola de sorteio.md`):
- **Fonte direta sempre:** artigo, norma ou documentação oficial de código DEM.
- **Não contam como fonte:** resposta de IA, relatório gerado por caderno de IA e página que só repete outra.
- **Situação de cada achado:** medido, normativo, documentado oficialmente, derivado, hipótese ou desconhecido.
- **Sem média** entre fontes de condições diferentes.
