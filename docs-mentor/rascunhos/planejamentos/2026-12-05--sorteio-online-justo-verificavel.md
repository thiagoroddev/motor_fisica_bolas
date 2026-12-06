# Épico · Sorteio online justo e verificável (`--sorteio`)

- **Data:** 2026-12-05
- **Status:** ideia guardada. O mantenedor decidiu em 05/12/2026 não executar por enquanto; nenhuma fatia registrada nem aprovada.
- **Análise base:** `docs-mentor/rascunhos/analises/2026-12-05--sorteio-justo-verificavel-e-dados-reais.md` (diagramas com e sem dados reais, modelo de ameaça, raciocínio completo).
- **Épico relacionado:** `docs-mentor/rascunhos/planejamentos/2026-12-03--ambiente-real-localidade-e-entropia-sorteio.md` (Fatia 3 de lá traz o liga/desliga de dados reais; Fatia 5, a vibração do globo).

---

## 1. Pedido do mantenedor

> "primeiro registre esse diagrama, e toda a ideia que sugeriu, que só existe na conversa. Depois planeje a implementação num épico. Porém, em quais plataformas isso seria jogável pelo público, além da web? (sem dinheiro real)"

Visão de produto, nas palavras do mantenedor: o jogo vira público e desafia pessoas e hackers a prever o sorteio; sorteios em horário marcado (2 min ou 6 h), apostas feitas antes, local aleatório com dados reais na semente e na física. **Sem dinheiro real.**

## 2. Problema real

Hoje o sorteio é seguro para quem joga sozinho no próprio computador: a semente nasce do `getrandom` local. Num jogo público isso não basta, por três motivos:

1. A semente nasce na máquina de quem joga; ele pode ler e simular antes.
2. Não existe compromisso prévio: nada prova que o resultado não foi escolhido.
3. Ninguém consegue conferir depois, porque o clima consultado não fica guardado.

**Objetivo:** nem o jogador nem o dono do servidor conseguem prever ou escolher o resultado, e qualquer pessoa consegue conferir depois.

**Problema canônico:** *provably fair* / *commit-reveal* com **farol de aleatoriedade pública** (*public randomness beacon*), mais **determinismo de ponto flutuante entre plataformas** para a verificação pelo cliente (o mesmo problema de jogos em *lockstep*).

## 3. Alternativas profissionais

### 3.1 Origem da aleatoriedade

| Alternativa | Pegaria o caso? | Custo |
|---|---|---|
| **A · Segredo S + farol `drand` (recomendada)** | Sim. S impede o jogador; o `drand` impede o dono; publicar `hash(S)` antes prova que S não foi trocado. | Guardar S com segurança até revelar; se o servidor cair antes de revelar, a rodada fica sem prova e precisa ser anulada. |
| **B · Só farol `drand`** | Sim para o objetivo declarado: ninguém prevê a rodada futura, nem o dono. | Mais simples (sem segredo nem revelação). Depende só da honestidade do grupo do `drand` (limiar de várias organizações independentes); perde a camada extra de S. |
| **C · Só `getrandom` do servidor** | Não: o dono vê a semente antes e poderia escolher. | É o que existe hoje, só que mudado para o servidor. |

**Discordância registrada:** a conversa apresentou S como peça central, mas a alternativa B já cumpre "nem o dono sabe". S vira defesa em profundidade. Para um jogo só com pontos, B é suficiente e mais barata; A passa a valer se um dia houver prêmio. **Decisão pendente do mantenedor.**

### 3.2 O que o cliente faz na hora do sorteio

| Alternativa | Pegaria o caso? | Custo |
|---|---|---|
| **R · Servidor simula e o cliente reproduz a trajetória gravada** | Sim, em qualquer plataforma, mesmo sem determinismo entre máquinas. | Download da trajetória (60 bolas × posição e rotação; ordem de MB por sorteio com quadros-chave e interpolação). Conferir exige rodar a física num ambiente igual ao do servidor. |
| **L · Cliente simula localmente com a mesma semente** | Só se a física der resultado bit a bit igual em todas as plataformas. | Exige a Fatia 1 provar o determinismo (ou trocar as funções matemáticas por implementação em software). Se uma plataforma divergir, a animação mostraria outra bola. |
| **H · Híbrido (provável)** | Sim: simula local onde a Fatia 1 provar igualdade, reproduz a trajetória onde não. | Dois caminhos para manter. |

A escolha sai do relatório da Fatia 1.

## 4. Contrato entre fatias

**Comprovante da rodada** (JSON versionado, `versao: 1`), o artefato que liga servidor, cliente e verificador:

- `rodada_id`, `agendada_para` (UTC), `fechamento_apostas` (UTC)
- `compromisso`: `hash(S)` em hex (ausente na alternativa B)
- `drand`: `rede`, `rodada`, `assinatura`, `randomness`
- `segredo_revelado`: S em hex (preenchido só depois)
- `modo_entropia`: `com_dados_reais` | `sem_dados_reais`
- `localidade` e `retrato_clima` (os números exatos usados; só com dados reais)
- `modo_fisica`: `AmbienteRealCompleto` | `EstudioClimatizado` | `PadraoIsa`
- `motor`: versão do jogo, commit e alvo de compilação de quem simulou
- `semente_u64` e `resultado`: as 6 bolas, em ordem

**Regras:**
- Derivação da semente: `BLAKE3(dominio || S || drand.randomness || localidade || retrato_clima)`, com os campos em ordem e codificação fixas e documentadas.
- Cidade: `BLAKE3(dominio_cidade || S || drand.randomness)` reduzido ao índice de um catálogo versionado.
- Passo fixo de `1/240 s` em 4 subpassos, independente de velocidade de exibição (garantido desde a `TASK-BG-005`).

## 5. Fatias (ondas)

```mermaid
flowchart LR
    F1["F1 SPIKE<br/>determinismo<br/>multiplataforma"] --> F5
    F2["F2 Protocolo puro<br/>e verificador"] --> F4
    F3["F3 Farol drand"] --> F4
    F4["F4 Servidor<br/>de rodadas"] --> F5["F5 Cliente online"]
    F5 --> F6["F6 Pontos<br/>sem dinheiro"]
```

F1, F2 e F3 são independentes entre si e podem correr em paralelo.

### Fatia 1 · SPIKE: a física dá o mesmo resultado em todas as plataformas? *(próxima onda, detalhada)*

- **Pergunta:** a mesma semente produz as mesmas 6 bolas, bit a bit, em Linux x86_64 nativo, WebAssembly e ARM64 (Android ou aarch64)?
- **Como:** um executável sem janela roda N sorteios com sementes fixas e grava um hash das posições finais e da sequência de bolas; compara entre os alvos. Inventariar as funções transcendentais usadas em `src/physics/` (`sin`, `cos`, `exp`, `powf`, `atan2`, `tanh`) e testar a troca pela crate `libm` (implementação em Rust puro, igual em todo alvo).
- **Três réguas:**
  - **Piso:** mesmo binário na mesma máquina, 100% idêntico (já garantido).
  - **Teto:** 100% bit a bit entre todos os alvos.
  - **Padrão da indústria:** jogos em *lockstep* chegam a 100% com ponto fixo ou matemática em software; é a referência a igualar.
- **Saída do laboratório:** relatório em `docs-mentor/rascunhos/analises/relatorios/` com a tabela de igualdade por alvo, a lista de funções que divergem e a decisão R / L / H da seção 3.2. O código do experimento precisa de caminho de laboratório declarado em `contexto.laboratorio.caminhos` (hoje só existe o do futebol).
- **Risco:** WASM e ARM sem ambiente de teste local; mitigação: `wasmtime` para WASM e emulação ou cross-compilação para aarch64.
- **Avaliação:** esforço M/M; complexidade alta; dimensão dominante: incerteza; perfil avançado, effort alto.

### Fatia 2 · Protocolo puro e verificador local *(detalhe na próxima onda)*

- Módulo puro (sem rede e sem Bevy) com: geração de compromisso, derivação de semente e de cidade, montagem e validação do comprovante.
- Comando `--verificar comprovante.json` no app desktop: refaz a simulação e confirma o resultado.
- Cartão `[I]` passa a esconder a semente completa enquanto o sorteio não termina, quando o modo for online.
- Testes com vetores fixos. Já entrega valor sem servidor: dá para gerar e conferir comprovantes localmente.

### Fatia 3 · Farol `drand` *(detalhe na próxima onda)*

- Cliente HTTP da rede `quicknet` (rodada a cada 3 s): calcula a rodada a partir do horário agendado, busca e **verifica a assinatura** antes de usar.
- Sem `drand` na hora, a rodada é **adiada ou anulada**, nunca resolvida com fonte previsível.
- Dependência nova provável (verificação de assinatura BLS), decidida nesta fatia.

### Fatia 4 · Servidor de rodadas *(resultado esperado)*

- Executável Rust sem janela, reaproveitando `src/physics/` e a Fatia 2: agenda rodadas, publica o compromisso, fecha apostas, busca `drand` e clima, simula e publica o comprovante (e a trajetória, se a Fatia 1 indicar R ou H).
- Decisões desta onda: frequência (2 min, 6 h ou configurável), armazenamento dos comprovantes, API, hospedagem e custo.

### Fatia 5 · Cliente online *(resultado esperado)*

- O jogo se conecta, mostra a contagem regressiva e o compromisso, exibe o sorteio ao vivo (simulação local ou trajetória) e oferece "conferir".
- Builds por plataforma conforme a seção 6.

### Fatia 6 · Pontos e apostas sem dinheiro *(resultado esperado)*

- Pontos sem valor em dinheiro: não se compram nem se trocam por prêmio.
- Identidade: jogar anônimo ou com conta. Conta traz dado pessoal (LGPD) e exige revisão de segurança e privacidade nesta fatia.

## 6. Plataformas jogáveis pelo público (sem dinheiro real)

A justiça do sorteio não depende da plataforma: o servidor é a autoridade, e o cliente só exibe e confere. Qualquer plataforma com internet serve. O Bevy compila para todas abaixo.

| Plataforma | Distribuição | O que pesa |
|---|---|---|
| **Web (WASM, WebGPU/WebGL2)** | Site próprio, itch.io | Mais fácil de distribuir. No navegador o Bevy roda praticamente numa thread só (6 globos em paralelo perdem desempenho); efeitos pesados (SSAO, feixes volumétricos) precisam de preset leve; binário grande; `getrandom` exige backend próprio para o modo local. |
| **Desktop (Windows, Linux, macOS)** | Steam, itch.io, download direto | Melhor desempenho; é o alvo atual. Lojas aceitam sorteio simulado sem dinheiro, normalmente com classificação etária. |
| **Android e iOS** | Google Play, App Store | Física a 960 Hz efetivos com 60 bolas é mais pesada no celular (no desktop leva ~2 ms por quadro); pede gráficos reduzidos ou o modo R (só reproduzir a trajetória, sem física no aparelho). As lojas tratam "jogo de azar simulado" com regras próprias e costumam exigir classificação etária adulta; conferir as políticas vigentes na hora de publicar. |
| **Consoles** | — | O Bevy não tem suporte oficial; exige kit de desenvolvimento e acordo com cada fabricante. Fora do horizonte. |

**Ordem sugerida:** desktop (já existe) → web (alcance) → Android. iOS e consoles só com demanda.

## 7. Riscos do épico

1. **Determinismo entre plataformas falhar:** mitigado pelo modo R (trajetória) e decidido pela Fatia 1 antes de qualquer cliente online.
2. **Revelação de S falhar (alternativa A):** rodada sem prova; regra de anulação documentada no protocolo.
3. **Dependência de terceiros (`drand`, Open-Meteo):** sem `drand`, adiar ou anular; sem clima, a rodada cai para `sem_dados_reais` **anunciado antes** do fechamento das apostas, nunca escolhido depois.
4. **Escopo:** servidor, rede e contas tiram o projeto do "protótipo local". Cada fatia de rede passa por revisão de segurança (skill `seguranca-privacidade`).
5. **Políticas de loja e regulação:** pontos que possam ser comprados ou trocados por valor mudam a classificação legal; manter fora.

## 8. Reuso e decisões aplicáveis

- **Reuso:** `src/physics/` (sem Bevy, já roda sem janela em `src/physics/spike_ambiente.rs`), `src/sorteio/entropia.rs` (BLAKE3), `src/sorteio/localidade.rs` (catálogo e Open-Meteo), padrão de teste com relógio manual (`src/sorteio/mod.rs`, `src/desafio/mod.rs`).
- **ADRs:** `DIR-ADR-005-01` e `DIR-ADR-006-01` (passo de cena do solver próprio) continuam valendo; a Fatia 1 pode exigir uma nova decisão sobre matemática em software (`libm`), que seria ADR se adotada.
- **Habilidades:** `spike-e-investigacao` e `physics-test-validator` (F1); `contratos-de-api` (F2, F4); `seguranca-privacidade` (F3, F4, F6); `github-ci` se entrar esteira para builds multiplataforma.

## 9. Proporcionalidade

Pediram registrar a ideia e planejar a implementação; proponho 1 análise e 1 épico em rascunho, sem tarefa registrada. Só a Fatia 1 está detalhada; as fatias com servidor e rede ficam no nível de resultado até o SPIKE responder se o cliente simula ou só reproduz.

## 10. Decisões pendentes do mantenedor

1. Alternativa A (S + `drand`) ou B (só `drand`).
2. Frequência das rodadas: 2 min, 6 h ou configurável.
3. Plataformas prioritárias além do desktop.
4. Começar pela Fatia 1 (SPIKE) ou pela Fatia 2 (protocolo puro, útil já no desktop).

## Destino

Ideia guardada (05/12/2026): "apenas deixe o planejamento salvo, é só uma ideia, não vou executar". Não registrar no mentor. Se for retomada, começar pelas decisões da seção 10.

Retomada como base do **E9 · Sorteio oficial** no roteiro `docs-mentor/rascunhos/planejamentos/2026-12-05--roteiro-do-produto-sorteio-web.md` (05/12/2026): semente no servidor com compromisso e revelação, palpites sem dinheiro.
