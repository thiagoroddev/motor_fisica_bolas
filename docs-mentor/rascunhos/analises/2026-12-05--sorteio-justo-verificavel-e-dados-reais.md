# Análise · Sorteio justo e verificável, com e sem dados reais

- **Data:** 2026-12-05
- **Origem:** conversa com o mantenedor em 04 e 05/12/2026, depois da `TASK-RF-045` (semente BLAKE3 e clima real) e da `TASK-BG-005` (câmera lenta com passo fixo).
- **Planejamento derivado:** `docs-mentor/rascunhos/planejamentos/2026-12-05--sorteio-online-justo-verificavel.md`

---

## 1. A pergunta do mantenedor

> "digamos que vire um jogo disponível na web, e desafia as pessoas, ou hackers, a descobrirem padrões e descobrirem o que vai ser sorteado, já que isso é tudo programação. Usar dados reais evita que saibam qual variáveis serão usadas, tornando quase impossível saber. Mas se ficar sem dados reais, basta obter o código do jogo."

Ideia do mantenedor para o jogo online: um sorteio a cada 2 minutos (depois considerado a cada 6 horas), cada um usando os dados de um local aleatório; as apostas são feitas antes e a coleta acontece no horário marcado. Os dados entram na semente e na física, "duas coisas diferentes que se multiplicam em variações possíveis".

## 2. O que sustenta (e o que não sustenta) a imprevisibilidade

### 2.1 O resultado é função pura da semente

A simulação é determinística: mesma semente e mesmas entradas dão o mesmo sorteio, bola por bola. O único segredo que precisa existir é a semente até o sorteio terminar.

### 2.2 Quem garante o segredo é o `getrandom`, não o clima

Na mistura da `TASK-RF-045` (`src/sorteio/entropia.rs`), o ingrediente forte são os 256 bits do CSPRNG do sistema operacional:

- O kernel coleta ruído físico (instantes de interrupções, tremor do relógio da CPU, `RDSEED`/`RDRAND` com ruído térmico do chip), mistura num reservatório secreto por hash (BLAKE2s no Linux atual) e gera a saída com ChaCha20, realimentando com ruído novo.
- Ninguém prevê o próximo número vendo os anteriores; 2²⁵⁶ possibilidades tornam a força bruta fisicamente impossível.
- Ponto fraco: o segredo só dura enquanto o servidor não for invadido.

### 2.3 Por que o clima sozinho é fraco contra um atacante

- **Público:** qualquer pessoa consulta a mesma API para a mesma cidade.
- **Lento e arredondado:** o "tempo atual" do Open-Meteo muda em degraus de 15 min e a qualidade do ar de hora em hora; os valores vêm arredondados (0,1 °C, 0,1 hPa, umidade inteira).
- **Não se multiplica com a física:** semente e física vêm do mesmo dado; quem descobre local e clima sabe as duas coisas. O desconhecido é um só, contado duas vezes.
- **Ordem de grandeza:** 5.570 municípios × poucos estados de clima prováveis ≈ 30 a 40 bits; o padrão criptográfico é 128 bits.
- **2 minutos vs 6 horas:** com 2 min os valores na hora do sorteio são quase sempre os mesmos de minutos antes. Com 6 h o atacante depende da previsão do tempo (erro típico de 1 a 2 °C, alguns hPa, 5 a 10% de umidade) e teria de acertar ~9 números arredondados ao mesmo tempo; contra jogadores comuns fica impraticável, mas continua abaixo do padrão criptográfico.
- **Não auditável depois:** o Open-Meteo não guarda o "valor atual" de forma imutável; consultado mais tarde, volta diferente.

### 2.4 Código aberto não quebra o sorteio

Princípio de Kerckhoffs: o sistema continua seguro com o algoritmo público, porque o segredo está na chave (a semente). Sem dados reais o sorteio continua imprevisível graças ao `getrandom`. A exceção é o `--semente <N>`, previsível de propósito para replay.

### 2.5 RSA não participa

O projeto usa BLAKE3, um hash de mão única. RSA serve para cifrar e assinar; poderia assinar resultados no futuro, mas não é o que impede a previsão.

## 3. Os riscos reais num jogo online

1. **Semente gerada no navegador do jogador:** ele lê a semente da memória e simula sem gráficos mais rápido que a animação, sabendo as 6 bolas antes da primeira cair.
2. **Cartão `[I]` mostra a semente completa no início:** útil para auditoria local, entregaria o resultado na web.
3. **`getrandom` no navegador exige backend próprio:** se falhar, o código atual cai para um plano B só com relógio, que é previsível.
4. **O dono do servidor:** vê a semente antes de todos e poderia escolher o local ou repetir o sorteio até sair o resultado desejado.
5. **API fora do ar na hora:** sem ingrediente, o plano B offline seria previsível.

## 4. Calculado antes vs tempo real

- Com passo fixo, mesma semente e mesmas entradas, calcular antes e animar depois dá exatamente o mesmo resultado que simular em tempo real (na mesma máquina). A `TASK-BG-005` corrigiu o único ponto que quebrava isso no sorteio (câmera lenta mudando o dt).
- Tempo real só gera variação se algo entrar durante o sorteio. Hoje o clima só é aplicado antes de as bolas caírem.
- Nenhuma API de clima atualiza a cada segundo, e o ambiente não muda de forma relevante em um minuto. Fontes por segundo existem (sensor próprio como BME280, farol `drand` a cada 3 s).
- Mais variação não deixa "mais aleatório": por causa do caos, 0,1 °C já muda o sorteio inteiro.
- O que entradas durante o sorteio realmente trazem: **o resultado não existe em lugar nenhum antes da última bola**, nem no servidor. Custo: auditoria precisa da sequência inteira de entradas, e todos os clientes precisam recebê-las em sincronia.

| | Calcular antes, animar depois | Entradas durante o sorteio |
|---|---|---|
| Mesmo resultado com as mesmas entradas | Sim | Sim, gravando todas as entradas |
| Resultado existe antes do show | Sim, pode vazar ou ser manipulado | Não |
| Conferir antes de mostrar | Sim, mas abre a tentação de "sortear de novo" | Não |
| Auditoria | Semente e dados iniciais | Sequência inteira de entradas |
| Custo | Calcula uma vez | Entradas ao vivo e em sincronia |

## 5. O desenho proposto: commit-reveal com farol público

Nome canônico: **provably fair / commit-reveal**, com **farol de aleatoriedade pública** (`drand`, da League of Entropy, um número a cada 3 s assinado por várias organizações; alternativa: farol do NIST, a cada 60 s).

1. Antes de abrir as apostas, o servidor gera o segredo `S` (`getrandom`) e publica só `hash(S)`.
2. As apostas fecham.
3. Na hora marcada entra a rodada `N` do `drand`, que ninguém controla e qualquer um confere.
4. A cidade sai de `BLAKE3(S + drand)`: ninguém sabe o local até a hora, e o servidor não escolhe a dedo.
5. Coleta-se o clima dessa cidade; ele entra na semente e na física, e o retrato exato dos números é publicado com o resultado.
6. Depois do sorteio, `S` é revelado; qualquer jogador refaz a conta e a simulação.

Opcional para "tempo real": durante o sorteio, as rodadas `N+1`, `N+2`, … do `drand` entram como variação mínima da física (por exemplo, micro-oscilação do motor), ligando com a Fatia 5 do épico de ambiente real (vibração estrutural).

| Ingrediente | Imprevisível? | Secreto? | Auditável depois? | Papel |
|---|---|---|---|---|
| `getrandom` do servidor | Sim, 256 bits | Sim, até invadirem | Sim, com `hash(S)` publicado antes | Base contra jogadores |
| Farol `drand` | Sim, até a hora marcada | Não, e não precisa | Sim, assinado | Base contra o dono e contra invasão |
| Cidade + clima | Pouco em 2 min, razoável em 6 h | Não | Só se o retrato for publicado | Identidade do jogo e física real |

### 5.1 Com dados reais

```mermaid
flowchart TD
    S["Segredo S<br/>getrandom no servidor"]:::secreto --> H["Publica hash(S)<br/>compromisso público"]
    H --> A["Apostas fecham<br/>ninguém conhece S"]
    A --> D["Farol drand<br/>número futuro, assinado"]:::publico
    S --> C["Cidade sorteada<br/>BLAKE3(S + drand)"]
    D --> C
    C --> K["Clima da cidade<br/>Open-Meteo na hora"]:::publico
    K --> M["Semente<br/>BLAKE3(S + drand + cidade + clima)"]
    D --> M
    M --> F["Física do globo<br/>clima muda g, ar, quique, atrito"]
    F --> R["Resultado + revela S e clima<br/>qualquer um refaz e confere"]
    classDef secreto fill:#EEEDFE,stroke:#534AB7,color:#3C3489
    classDef publico fill:#E1F5EE,stroke:#0F6E56,color:#085041
```

### 5.2 Sem dados reais

```mermaid
flowchart TD
    S["Segredo S<br/>getrandom no servidor"]:::secreto --> H["Publica hash(S)<br/>compromisso público"]
    H --> A["Apostas fecham<br/>ninguém conhece S"]
    A --> D["Farol drand<br/>número futuro, assinado"]:::publico
    S --> M["Semente<br/>BLAKE3(S + drand)"]
    D --> M
    M --> F["Física do globo<br/>ambiente fixo: estúdio ou ISA"]
    F --> R["Resultado + revela S<br/>qualquer um refaz e confere"]
    classDef secreto fill:#EEEDFE,stroke:#534AB7,color:#3C3489
    classDef publico fill:#E1F5EE,stroke:#0F6E56,color:#085041
```

Roxo: secreto até o fim. Verde-água: público, só existe na hora. A segurança é a mesma nos dois; o liga/desliga de dados reais (Fatia 3 do épico de ambiente real) controla só a cidade e o clima.

## 6. Avisos que valem para qualquer implementação

- **Determinismo entre plataformas:** para o jogador refazer a simulação, a física em `f64` precisa dar o mesmo resultado no servidor e no cliente (WASM, ARM). `src/physics/` usa `sin`, `cos`, `exp` e `powf`, cuja implementação pode variar entre bibliotecas matemáticas de cada sistema. Precisa ser medido.
- **Dinheiro real:** apostas com dinheiro caem na regulação brasileira de apostas de quota fixa (Lei 14.790/2023). Com pontos sem valor em dinheiro, que não se compram nem se trocam por prêmio, esse problema não existe.

## Destino

Ideia guardada: virou o planejamento de épico `2026-12-05--sorteio-online-justo-verificavel.md`, que o mantenedor decidiu não executar por enquanto (05/12/2026). Esse épico virou a base do **E9** do roteiro `docs-mentor/rascunhos/planejamentos/2026-12-05--roteiro-do-produto-sorteio-web.md`.
