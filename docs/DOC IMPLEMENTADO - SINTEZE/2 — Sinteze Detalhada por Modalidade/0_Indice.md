# Arquitetura e Planejamento do Motor de Física de Bolas (`BallPhysicsEngine`)

> [!IMPORTANT]
> **Documento Vivo e Incremental:** Este documento consolida a arquitetura unificada do motor de física de bolas e os perfis paramétricos/funcionais de cada modalidade. Ele está sendo construído **uma bola por vez**, analisando integralmente todos os arquivos de pesquisa estática, dinâmica, síntese e funções de cada bola sem omitir nenhum dado experimental, normativo ou de modelagem.
>
> **Progresso de Análise:**
> 
> - [x] **1. Bola de Futebol de Campo (`Futebol de campo`)** — *Análise completa dos 8 documentos (5 principais + 3 em `Outros/`) integrada.*
> - [x] **2. Basquete (`Basquete`)** — *Análise completa dos 5 documentos integrada.*
> - [x] **3. Tênis de Mesa / Ping-Pong (`ping-pong`)** — *Análise completa dos 8 documentos (5 principais + 3 em `outros/`) integrada.*
> - [x] **4. Tênis de Campo (`tenis de campo`)** — *Análise completa dos 6 documentos (5 principais + `outros/`) integrada.*
> - [x] **5. Golfe (`golfe`)** — *Análise completa dos 7 documentos (5 principais + 2 em `outros/`) integrada.*
> - [x] **6. Beisebol (`beisebol`)** — *Análise completa dos 8 documentos (5 principais + 3 em `Outros/`) integrada.*
> - [x] **7. Superball (`superball`)** — *Análise completa dos 4 documentos padronizados integrada.*
> - [x] **8. Futsal (`futsal`)** — *Análise completa dos 7 documentos (5 principais + 2 em `outros/`) integrada.*
> - [x] **9. Vôlei Indoor (`Volei indoor`)** — *Análise completa dos 9 documentos (5 principais + 4 em `outros/`) integrada.*
> - [x] **10. Bola de Sorteio (`bola-de-sorteio`)** — *Dossiê de 4 arquivos da TASK-RF-024 integrado; implementada na TASK-RF-025 (`CANONICAL_LOTTERY_DRAW`), sem norma de federação.*
> - [x] **(nao feito). Softbol (`sofball`)** — *Síntese canônica e funções (`3.` e `4.`) integradas na Parte III.*
>    [x] *(Perdido)*. Vôlei de Praia (`Volei de praia`)** — *Síntese canônica e funções (`3.` e `4.`) integradas na Parte III.*

---


## Modos de jogo por bola

Cada modo que nasce de uma bola tem ficha na subpasta `Modos/` dessa bola: como rodar, controles,
código e regras. Os comandos de todos os modos estão na tabela "Modos e comandos" do `README.md`.

| Bola | Modos (ficha em `<bola>/Modos/`) |
| :--- | :--- |
| 1 - Futebol de campo | [Cobrança de falta com chuteira](<1- Bola de Futebol de Campo/Modos/Cobranca de falta com chuteira.md>) · [Desafio da falta](<1- Bola de Futebol de Campo/Modos/Desafio da falta.md>) · [Bancada do carrinho RC](<1- Bola de Futebol de Campo/Modos/Bancada do carrinho RC.md>) · [Laboratório biomecânico](<1- Bola de Futebol de Campo/Modos/Laboratorio biomecanico.md>) |
| 10 - Bola de sorteio | [Globo de sorteio](<10 - Bola de Sorteio/Modos/Globo de sorteio.md>) |
