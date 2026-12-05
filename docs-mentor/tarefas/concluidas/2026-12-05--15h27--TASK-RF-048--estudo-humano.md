# TASK-RF-048 · Clima salvo por cidade no catálogo do sorteio, gerado de dados históricos reais (Open-Meteo ERA5 e CAMS)

## Pedido

> "não é mais termo 'clima estimado' pois dá a entender que pode mudar. É o clima padrão salvo no código, que usa dados reais coletados e estimados em algum momento, de uma das 70 cidades (...) Aprovar as duas"

Antes, quando o clima ao vivo não respondia, toda cidade recebia o mesmo ambiente fixo (21 °C, 55% de umidade, ar limpo), e só a pressão variava pela altitude. O catálogo guardava apenas nome, coordenadas e altitude.

## Plano aprovado (Portão 1)

- `ferramentas/clima/gerar_clima_salvo.py` (novo): para cada cidade do catálogo, baixa médias históricas reais (temperatura, umidade e pressão da reanálise ERA5; PM2.5, PM10 e poeira do modelo CAMS, via Open-Meteo) e grava o bloco `clima_salvo`, com período e fonte.
- `assets/sorteio/localidades_base.json`: `clima_salvo` em cada uma das 70 cidades.
- `src/sorteio/localidade.rs`: `ClimaSalvo`; a reserva usa o clima salvo da cidade ou, sem ele (cidade da busca), o padrão do motor; `OrigemLeitura` passa a `AoVivo` / `ClimaSalvo` / `Padrao`; "offline" sai dos textos.
- `src/physics/ambiente.rs`: `estimativa_offline` passa a `padrao_na_altitude`.
- Doc "Como funciona o sorteio e a aleatoriedade".

**Alternativas:** normais oficiais do INMET (só Brasil, sem poeira, coleta manual) e manter as constantes globais (não atende ao pedido).

**Proporcionalidade:** 1 script gerador, 1 bloco por cidade no catálogo e a troca da reserva em `localidade.rs`, sem dependência nova.

## Desfecho e Validação Real

### O que foi feito

- **Catálogo:** as 70 cidades têm `clima_salvo` de 2024. Exemplos: Manaus 28,3 °C / 78,3% / 1005,2 hPa; Curitiba 18,3 °C / 81,5% / 914,2 hPa; La Paz 10,6 °C / 56,0% / 668,9 hPa; San Pedro de Atacama 19,6% de umidade e poeira 60,1 µg/m³; Cairo poeira 16,9 µg/m³.
- **Reserva por cidade:** `ambiente_de_reserva` monta o ambiente a partir do clima salvo; sem ele, `padrao_na_altitude`. Vale enquanto a consulta corre e quando ela falha.
- **Falha parcial:** se a consulta do clima responde e a de qualidade do ar falha, os particulados ficam com os do clima salvo (antes ficavam com os valores fixos de ar limpo).
- **Textos:** cartão `[I]` com "clima salvo (média anual real)" ou "padrão do motor (cidade sem clima salvo)". Nenhum texto fala mais em "estimativa".

### Ajustes pedidos pelo mantenedor na validação

Ao testar, o mantenedor viu `Vitória da Conquista, BA · 21°C salvo` funcionando e pediu:

- **Selo colorido só na palavra de origem**, dentro da pílula: cinza `offline (2024)` (o período vem do clima salvo da cidade; `offline (padrão)` para cidade sem clima salvo) e verde `Online (15:00 - 05/12/26)`, com a hora da leitura. Enquanto consulta, âmbar `consultando...`. "Online" evita confusão com o "AO VIVO" do placar de TV.
- **Hora da leitura:** vem do próprio Open-Meteo (`current.time` com `timezone=auto`), no horário da cidade, em passos de 15 min. Sem biblioteca nova de fuso horário; para cidades de outro fuso (Tóquio, Manaus) a hora é a local delas.
- **Painel de local:** linhas finas e espaço entre as fileiras de países, estados e cidades.
- A cor do selo para falha só da qualidade do ar fica na TASK-RF-049.

Num segundo teste, o mantenedor apontou que a tela só mostrava a temperatura, embora a API traga mais:

- **Pílula (compacta):** temperatura, umidade e pressão, como `Salvador, BA · 28°C · 65% · 1005 hPa`, mais o selo.
- **Painel de local (completo):** a linha "Atual" virou o bloco **Local atual**, com a cidade, o selo e quatro cartões gerados por `dados_do_local`:
  - Clima: temperatura, umidade e pressão;
  - Ar: PM2.5, PM10 e poeira;
  - Posição: latitude, longitude e altitude;
  - Na física: gravidade, densidade do ar, quique × e atrito ×, calculados pelo mesmo `calcular_parametros_ambientais` que monta o globo, conforme o modo físico.
- `rotulo_local_com_clima` deixou de ter uso e saiu (código morto).

### Descobertas que mudaram o desenho

- **Limite do plano gratuito do Open-Meteo:** consulta longa conta como várias chamadas (600 por minuto, 5.000 por hora). O plano previa 2021–2025; a primeira execução recebeu 429 na 6ª cidade e a segunda na 29ª. O período virou **2024 inteiro** para clima e ar (mesmo ano para tudo, ~52 chamadas por cidade).
- **Rede instável:** uma execução caiu na 22ª cidade por timeout de TLS sem gravar nada. O script passou a tentar de novo em falha de rede, gravar a cada cidade e retomar pulando as já feitas; a execução final teve uma falha de rede, resolvida pela nova tentativa.
- **A pressão real difere do cálculo pela altitude:** La Paz tem 668,9 hPa salvos contra ~646 hPa pela fórmula ISA. O teste aceita até 60 hPa de diferença, para pegar dado de outra cidade sem barrar a diferença real.

### Evidência TDD

- Vermelho registrado com `--esperando-vermelho`, antes de existirem os dados: "Rio Branco sem clima salvo" e "cidade do catálogo tem clima salvo".
- Verde: 234 passaram, 7 ignorados (inclui os testes do selo e dos dados do local, acrescentados com os ajustes).
- Armadilha: a primeira versão do teste esperava quique ×0,966 para 10,6 °C; a conta certa é 1 + 0,0035 × (10,6 − 20) = 0,967. O código estava certo; a expectativa foi corrigida.
- Capturas com `--painel-local` conferiram o selo verde `Online (15:15 - 05/12/26)`, as divisórias e os quatro cartões.
- O teste da reserva simula a falha da consulta pelo canal interno, sem depender da rede.

### Gates

| Gate | Rótulo | Evidência |
|---|---|---|
| tipos | APROVADO | `cargo check`, `docs-mentor/.evidencias/logs/TASK-RF-048-tipos-1796494922013.log` |
| lint | APROVADO | `cargo clippy -- -D warnings`, `docs-mentor/.evidencias/logs/TASK-RF-048-lint-1796494924353.log` |
| testes | APROVADO (vermelho registrado antes) | `cargo test`, `docs-mentor/.evidencias/logs/TASK-RF-048-testes-1796494964116.log` |
| build | APROVADO | `cargo build`, `docs-mentor/.evidencias/logs/TASK-RF-048-build-1796495011392.log` |
| validação manual | APROVADO | mantenedor em 05/12/2026: selo cinza `offline (2024)` e verde `Online (hora)`, painel separado por linhas, pílula com temperatura, umidade e pressão e bloco Local atual |

### Roteiro de validação manual

1. Desligue a internet (Wi-Fi ou cabo) e rode `cargo run --release -- --sorteio`.
2. A pílula do topo deve mostrar a cidade com a temperatura e, ao lado, o selo cinza `offline (2024)`.
3. Aperte `I`: a origem deve aparecer como "clima salvo (média anual real)", com os valores da cidade.
4. Ainda sem internet, abra o painel `[L]`: países, estados e cidades separados por linhas, e o bloco "Local atual" com os quatro cartões; escolha outra cidade pela lista e os valores mudam, com o selo ainda cinza.
5. Religue a internet e troque de cidade: o selo fica âmbar `consultando...` e depois verde `Online (hora - data)`.

### Varredura §6

Nada encontrado nas cinco classes. O script só envia coordenadas públicas das cidades do catálogo.
