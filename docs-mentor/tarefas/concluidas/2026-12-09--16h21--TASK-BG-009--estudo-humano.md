# TASK-BG-009 · Registro de cada sorteio e modo --reproduzir no app: replay com todas as entradas do sorteio original

## Contexto

`cargo run --release -- --sorteio --semente 2026` rodado duas vezes dava numeros diferentes, embora a ficha prometesse "Replay exato". O diagnostico (relatorio da sessao de origem, 08/12/2026) achou tres mecanismos: o instante do Espaco (resolvido na TASK-BG-008, commit 2b7165c), a semente que avanca a cada remontagem pelo clima com `--semente` (`src/sorteio/mod.rs`, `alocar_semente` +1009) e a cidade sorteada com o clima ao vivo exato. Esta tarefa e a Tarefa B do plano aprovado: registro de cada sorteio e modo Reproduzir.

## Plano tecnico (Portao 1, revisao 2, aprovado em 08/12/2026)

### 3. O que "replay exato" passa a significar (revisão 2)

**Decisões do mantenedor (2026-12-08), nas palavras dele:**
1. "pq a cidade tem que ser fixa? O que estamos tratando é poder reproduzir uma semente, obviamente, todas as variaveis tem que ser a mesma se estiver no modo 'Reproduzir semente', fora desse modo/objetivo, não há porque tornar nada fixo."
2. "tick fica irrelevante (mas mantenha possivel de religa-lo se quiser falsimente com true/false)."

> **Replay exato** é o modo **Reproduzir**. Ele carrega o **registro de um sorteio já feito**, com todas as entradas daquele sorteio: semente de cada globo, cidade, `AmbienteLocal` exato bit a bit, modo de física, rpm, passo da simulação, o valor da regra da largada e, quando a regra estava desligada, o tick da largada. Com isso ele refaz o mesmo sorteio. No fim, confere os números com os que o registro guardou.
>
> **Fora do modo Reproduzir nada fica fixo:** a cidade é sorteada, o clima vem ao vivo, a semente é criptográfica e o globo é remontado com semente nova quando o clima chega, como hoje.

**O que mudou desde a revisão 1:**
- Saem a cidade fixa e o clima congelado no clima salvo.
- Entram o registro de cada sorteio e o modo Reproduzir.
- A regra da Tarefa A ganha um booleano, ligado por padrão.


#### Tarefa B · Registro de cada sorteio e modo Reproduzir (app)

- **Tipo / cerimônia:** BG · Standard · perfil completo. Há decisões de formato e de entrada no modo, e esforço G.
- **Origem:** a mesma; depende da Tarefa A (o registro guarda o valor do booleano).
- **Problema canônico:** *replay* determinístico por registro de entradas, como as demos de Doom e Quake ou os replays de StarCraft e Factorio, que guardam semente e entradas com o tick de cada uma. É também a versão local de um certificado de sorteio verificável (E9): entradas exatas, mais o identificador do código ou da configuração, mais o resultado.

**Fora do modo Reproduzir, o comportamento atual não muda**, com uma exceção: o app passa a gravar o registro de cada sorteio.

##### O registro

O app grava um arquivo JSON pequeno (cerca de 2 KB) em `telemetry/sorteios/`, fora do git, em dois momentos:
- **na largada**, quando o globo sai de `Loading` e as entradas já não mudam;
- **ao terminar o sorteio**, quando completa o mesmo arquivo com os números.

Gravar já na largada faz o registro sobreviver a um fechamento no meio do sorteio. Cada largada gera um arquivo com o instante no nome, e o app copia o último para `telemetry/sorteios/ultimo.json`.

| Campo | Conteúdo | Por quê |
|---|---|---|
| `formato` | `1` | Ler registros antigos quando o formato mudar. |
| `config_id` | FNV-1a 64 do texto do `globo_stresa.json` | O registro de uma configuração diferente é avisado. O app tem o mesmo arquivo embutido, sem mexer no núcleo. |
| `app_versao` | `CARGO_PKG_VERSION` | Informativo. Ver o limite honesto abaixo. |
| `passo` | Bits do subpasso usado e subpassos por tick | O passo é variável da simulação (§2.5). Com ele, o registro continua válido mesmo se o item D mudar o passo do app. |
| `congelar_carga_ate_o_inicio` | O valor da Tarefa A naquela execução | Reproduzir com o mesmo valor. |
| `globos[]` | Índice, semente `u64` em texto decimal e ticks em carga até o início | A semente é o que o globo recebeu, sem a mistura; o texto evita que um leitor em JavaScript (E9) perca precisão. Os ticks só são usados com a regra desligada. |
| `localidade` | País, código, estado, UF, cidade, município, lat, lon, altitude | Rótulo do HUD. A física usa o `ambiente`. |
| `leitura` | Origem (`AoVivo`, `AoVivoParcial`, `ClimaSalvo`, `Padrao`) e hora | O selo do modo Reproduzir mostra de onde veio o clima original. |
| `ambiente` | Os 9 `f64` do `AmbienteLocal`, cada um com `bits` (canônico) e `valor` (legível) | Ver "bits, não decimal" abaixo. |
| `modo_fisica` | `ModoFisicaAmbiental` | Entrada da física. |
| `rpm` | Bits das rpm da calota e do agitador | As teclas mudam a rpm (`src/sorteio/mod.rs:1947`). |
| `semente_auditoria` | `ultimo_hash_curto` | Informativo: liga o registro ao cartão `[I]`. |
| `resultado` | Números de cada globo, preenchidos ao terminar | A conferência da reprodução. |

**Bits, não decimal.** O `serde_json` deste projeto não liga o recurso `float_roundtrip`, e sem ele a leitura de um `f64` em decimal pode errar o último bit. No globo caótico, um bit muda o sorteio (§2.4). O valor canônico é o padrão de bits em hexadecimal, que qualquer linguagem reconstrói exatamente. O decimal fica só para leitura humana. A alternativa seria ligar o `float_roundtrip` no `Cargo.toml`, mas isso amarra a exatidão a um recurso de uma biblioteca e não ajuda um verificador em JavaScript.

**Limite honesto.** Uma mudança no código da física, como foi a troca para a `libm` na F3, muda o sorteio sem mudar a configuração. Nada barato detecta isso antes de rodar. Por isso a reprodução **confere o resultado no fim**: se os números baterem, a reprodução está provada; se divergirem, o app avisa que o registro é de outra versão da física ou da configuração.

##### Como entrar no modo Reproduzir (alternativas)

| Forma | Prós | Contras |
|---|---|---|
| **`--reproduzir <arquivo>`, e `--reproduzir` sem arquivo para `telemetry/sorteios/ultimo.json`** (recomendada) | Explícita e roteirizável; o arquivo pode ser compartilhado; "reproduzir o último" sai de graça. | Exige terminal. |
| Botão ou tecla "Reproduzir o último" dentro do app | Não exige terminal. | UI nova, com estados e atalho no catálogo. Fica melhor depois, sobre a mesma base. |
| Reaproveitar `--semente S` para achar o registro com aquela semente | Nenhuma flag nova. | Ambíguo: a mesma semente aparece em sorteios com climas diferentes. Recusada. |

**O papel do `--semente` atual (alternativas):**
- (a) **Manter como sequência fixa de sementes para depuração, com a documentação corrigida** (recomendada). O texto deixa de prometer replay: diz que o 1º sorteio usa `S + 1009·k`, com `k` igual ao número de remontagens antes da largada, e aponta para o `--reproduzir`. Isso segue o critério do mantenedor: fora do modo Reproduzir nada é fixo, e o `--semente` só fixa a semente.
- (b) Retirar o `--semente`, já que o `--reproduzir` cobre o caso. Perde-se o jeito barato de rodar sementes conhecidas, útil para testes visuais e comparação entre globos.
- (c) Fazer o `--semente` manter a semente nas remontagens. Resolve só o mecanismo 2, e o replay continua inexato pela cidade e pelo clima. Seria um meio-termo confuso ao lado do `--reproduzir`.

##### O modo Reproduzir

1. **Lê e valida o registro.** Formato desconhecido ou arquivo ilegível encerra com uma mensagem clara, sem pânico. Um `config_id` diferente gera um aviso no terminal e no `[I]`, e a execução continua.
2. **Monta o estúdio pelo registro.**
   - A localidade é a gravada e o ambiente usa os bits gravados.
   - Não consulta o Open-Meteo, não sorteia a cidade e não sorteia nenhuma semente.
   - Os globos são os gravados, cada um com a sua semente.
   - Modo de física, rpm, passo e regra da largada são os gravados.
3. **Trava as entradas.** Com o registro carregado, as teclas e os botões que mudariam uma entrada não fazem nada: rpm, `[Q]`/`[E]`, `[L]`, `Shift+L` e o painel de local. O selo do topo mostra "Reproduzindo · leitura de <hora original>". A trava fica concentrada em `src/sorteio/mod.rs`: `alterar_quantidade_globos` serve aos dois chamadores, e as aberturas do painel e as teclas de rpm ficam no mesmo arquivo.
4. **Largada.**
   - Com a regra ligada, o Espaço vale a qualquer momento.
   - Com a regra desligada, o app solta as bolas sozinho no tick gravado e ignora o Espaço. É o que mantém o replay exato também nesse caso.
5. **Conferência.** Ao terminar, o app compara os números com o `resultado` do registro e mostra "Reprodução confere" ou "Reprodução diverge (esperado …)" no `[I]` e no terminal.
6. **Repetição.** O `[R]`, ou o Espaço depois do fim, refaz a mesma reprodução, sem avançar semente. A reprodução não grava registro novo.

##### O que muda (arquivo por arquivo)

- `[NEW] src/sorteio/registro.rs`
  - `RegistroSorteio` (serde), conversão de `f64` para bits, `config_id`, gravar e ler, conferência do resultado.
  - Testes unitários.
  - Arquivo novo porque o registro é um contrato de dados próprio, que o E9 vai querer levar ao núcleo. Hoje ele fica no app porque grava arquivo e usa a `Localidade` do app (DIR-ADR-008-01).
- `[MODIFY] src/sorteio/mod.rs`
  - Ler o `--reproduzir [arquivo]`.
  - `EstadoSorteio` ganha a reprodução opcional.
  - Montagem pelo registro: `InstanciaGlobo::nova` passa a receber o passo e a regra.
  - Sem `alocar_semente` no modo Reproduzir.
  - Gravação na largada e no fim, com o contador de ticks em carga por globo; a gravação do arquivo acontece no `Update`, não no `FixedUpdate`.
  - Travas, largada automática no tick gravado, conferência e linha no `[I]`.
  - Testes de ponta a ponta.
- `[MODIFY] src/sorteio/localidade.rs`: abertura `iniciar_reproduzindo(localidade, ambiente, leitura)`, sem cidade sorteada e sem consulta; selo "Reproduzindo".
- `[MODIFY] .gitignore`: `telemetry/sorteios/`.
- `[MODIFY] docs/DOC IMPLEMENTADO - SINTEZE/2 — Sinteze Detalhada por Modalidade/10 - Bola de Sorteio/Como funciona o sorteio e a aleatoriedade.md`
  - A linha 76 deixa de prometer replay no `--semente`.
  - Seção nova "Registro e reprodução": o que se grava, onde, o modo Reproduzir, o limite honesto e a regra da Tarefa A.
- `[MODIFY] docs/DOC IMPLEMENTADO - SINTEZE/2 — Sinteze Detalhada por Modalidade/10 - Bola de Sorteio/Modos/Globo de sorteio.md`: as flags `--reproduzir` e `--semente` com o papel corrigido, e o selo "Reproduzindo" (DIR-ADR-009-02). Não entra tecla nova, então o catálogo do `atalhos.rs` não muda.

##### Testes

1. **Ida e volta do registro** (`registro.rs`): gravar e ler devolve os mesmos bits para valores difíceis, como `0.1 + 0.2`, `-0.0`, um subnormal e os valores de João Pessoa.
2. **Reproduzir não consulta nem sorteia** (`mod.rs`): com o estado montado de um registro, uma resposta de clima simulada (`simular_resposta_do_clima`) não muda ambiente, cidade nem semente; as sementes são as do registro; `[Q]` e a rpm não mudam nada.
3. **Ponta a ponta, regra ligada** (harness `app_passo_fixo`): um sorteio normal com remontagem pelo clima e Espaço no tick X gera o registro na largada. O modo Reproduzir com esse registro e Espaço no tick Y ≠ X dá os mesmos `bits()` poucos segundos depois da largada.
4. **Ponta a ponta, regra desligada:** o original com Espaço no tick 301; o modo Reproduzir solta sozinho no tick gravado e dá os mesmos `bits()`.
5. **Conferência** (unitário): mesmos números → confere; um número trocado → diverge.
6. **Sem regressão fora do modo:** `clima_atrasado_nao_muda_sorteio_em_andamento` e `clima_que_chega_depois_do_espaco_nao_cancela_o_sorteio` seguem verdes.

Para não pesar no perfil dev, os testes comparam bits poucos segundos depois da largada, sem sorteio completo. Com a física determinística, estado igual implica sorteio igual.

##### Critérios de aceite

1. Todo sorteio fora do modo Reproduzir grava um registro na largada e o completa com os números no fim.
2. `--reproduzir <arquivo>` refaz o sorteio do registro e informa "confere" para os registros desta versão, com o Espaço a qualquer momento (regra ligada) ou sozinho no tick gravado (regra desligada).
3. No modo Reproduzir, nenhuma consulta ao Open-Meteo, nenhuma cidade sorteada, nenhuma semente nova, e entradas travadas.
4. Fora do modo Reproduzir, o comportamento atual se mantém.
5. As duas fichas foram atualizadas; gates verdes; validação manual (abaixo) confirmada pelo mantenedor.

##### Roteiro de validação manual

Primeiro, um sorteio normal:

```bash
cargo run --release -- --sorteio
```

1. Troque de cidade se quiser, aperte Espaço e anote os 6 números. O arquivo `telemetry/sorteios/ultimo.json` deve existir, com o `resultado` preenchido.

Depois, a reprodução do último registro:

```bash
cargo run --release -- --sorteio --reproduzir
```

2. O selo deve mostrar "Reproduzindo · leitura de <hora>", com a mesma cidade, sem consulta ao clima. Aperte Espaço em outro momento e confira os mesmos 6 números e "Reprodução confere" no `[I]`.
3. Tente `[L]`, `[Q]` e a rpm: nada muda.
4. Rode a mesma reprodução de novo, com o arquivo pelo nome (troque `<arquivo>` pelo nome do registro gravado): mesmo resultado.

```bash
cargo run --release -- --sorteio --reproduzir telemetry/sorteios/<arquivo>.json
```

##### Estado da arte e custo de oportunidade (esforço G)

| Referência | O que faz | Por que não se adota |
|---|---|---|
| Demos de Doom e Quake (`.lmp`, `.dem`) | Guardam semente e entradas com o tick de cada uma. | É a mesma ideia, adaptada aqui; não há biblioteca, cada motor grava as suas entradas. |
| Replays de StarCraft e Factorio | Simulação em *lockstep* mais as entradas; checam a versão do jogo. | O mesmo princípio. Daqui vêm o `config_id` e a conferência do resultado. |
| *Save states* de emuladores | Guardam o estado inteiro da simulação. | Pesado (60 bolas e os pares de contato) e frágil entre versões. As entradas bastam, porque a física é determinística. |
| Sorteios verificáveis (*commit-reveal*, beacons como o drand) | Publicam a origem da aleatoriedade e as entradas, para que qualquer um recalcule. | Assunto do E9. O registro local é o primeiro passo e já usa o mesmo formato de entradas. |

Não há biblioteca que entregue 80% disto. O `serde` já faz a serialização, e o resto é específico do domínio. O custo de oportunidade é baixo: o formato do registro é reaproveitado no E9.

**Por que não dividir a B:** um registro que ninguém lê não prova que está completo. A gravação só se valida reproduzindo. Separar "gravar" de "reproduzir" criaria uma entrega sem validação real. A tarefa fica inteira, em dois commits: o registro e a gravação primeiro, o modo Reproduzir e as travas depois.

##### Demais itens

**Riscos:**
- Um campo que a física use e fique fora do registro quebraria o replay. O teste de ponta a ponta 3 pega isso, porque o original passa por remontagem pelo clima.
- Registros acumulam em disco (cerca de 2 KB por sorteio, sem limpeza automática). Fica documentado; a limpeza pode vir depois, se incomodar.
- Um registro de outra versão da física diverge; a conferência avisa.
- Gravar arquivo no `FixedUpdate` atrasaria passos, por isso a gravação acontece no `Update`.

**Decisões aplicáveis:**
- DIR-ADR-008-01: arquivo, clima e cidade são da plataforma e ficam no app.
- DIR-ADR-009-02: a ficha do modo traz as flags.
- DIR-ADR-009-01: o README não muda, porque o `--reproduzir` é flag de um modo que já existe, não modo novo.

**Reuso:**
- `Localidade`, que já é `Serialize`;
- `AmbienteLocal` e `ModoFisicaAmbiental`, que já são `Serialize`;
- `simular_resposta_do_clima`, `app_passo_fixo` e `localidade_de_teste`;
- o FNV-1a, no mesmo padrão do digest dos testes do núcleo.

**Habilidades:** `test-design`, `physics-test-validator`, `contratos-de-api` (contrato do registro e validação na leitura), `ui-design` (estados do selo), `consistencia-do-projeto`.

**Avaliação:** complexidade alta; a dimensão dominante é a validação discriminatória (provar que o registro tem tudo), seguida do acoplamento (estado do sorteio, localidade, UI e documentação). Esforço humano M e IA G (6 arquivos, 1 novo). Modelo geral de maior capacidade, effort alto.

**Proporcionalidade:** pediram que, no modo Reproduzir, todas as variáveis sejam as mesmas, e que fora dele nada fique fixo. Proponho 1 módulo novo de registro, a leitura e a montagem no `mod.rs`, uma abertura nova na localidade e as fichas. Nenhuma dependência nova. O tamanho vem do próprio pedido: cada variável do sorteio tem de ser gravada e reaplicada.


#### Item D · Passo do app igual ao passo do núcleo (opção, sem decisão ainda)

A recomendação da sessão de origem foi **uma tarefa própria do E1, separada da B**, e eu concordo. Com o passo gravado no registro, o item D não quebra registros antigos: a reprodução usa o passo gravado. Ele serve à paridade entre app e web (E9), não ao replay local.

#### Discordância (o dever de ponderar)

- **O que eu faria diferente:** nada de essencial. Só sugiro que o formato do registro já nasça pensando no E9: bits, semente em texto, `config_id` e resultado.
- **O que me preocupa:**
  - A B é a maior peça, e o risco real é esquecer uma variável. O teste de ponta a ponta com remontagem pelo clima é o que protege.
  - As travas tocam várias teclas; se alguma ficar de fora, a reprodução diverge, mas a conferência avisa.
- **O que existe pronto:** nenhuma biblioteca de replay serve a uma física própria; o padrão de mercado (entradas, versão e conferência) é o que o plano segue.


### Revisão 3 (09/12/2026, aprovada com a opção (b))

Na primeira apresentação do Portão 2, o registro guardava a rpm de cada globo e cada mudança de rpm com o subpasso, e a reprodução reaplicava as mudanças. O mantenedor recusou essa extensão, que ele não tinha pedido:
- "os oficiais não é pra permitir mudar nenhuma variavel livremente, usa-se sempre o rpm padrão, 27 e 57 dos dois rotores."
- "o modo reproduzir obviamente não pode permitir alterar nenhuma variavel do sorteio semente, [...] vc estaria provando que manipulou pra dar o mesmo resutado"
- "mesmo no sandbox, se for pra reproduzir, não se deve poder alterara nada, rpm, quantidade de bolas, local, etc"

Objetivo desta tarefa, confirmado: o modo oficial. Mexer em variável é do sandbox (que ainda não existe), e a reprodução não deixa mudar nada em modo nenhum.

**Desfeito:**
- a rpm inicial e as mudanças de rpm de cada globo no registro, e a gravação a cada mudança;
- o contador de subpassos que avançaram e a aplicação das entradas no meio do tick;
- a rpm do registro na montagem da reprodução e o `[I]` acompanhando a rpm gravada.

Volta o que o plano aprovado dizia: cada globo guarda os ticks em carga até o início, usados só com a regra da largada desligada. Com a regra desligada o globo nunca fica parado nos tubos, então o tick marca o mesmo ponto da física.

**Opção (b) para as teclas de rpm, escolhida pelo mantenedor:**
- as teclas `[` `]` `;` `'` continuam no `--sorteio` até o sandbox existir;
- cada globo do registro leva `rpm_fora_do_padrao`: verdadeiro se a rpm daquele globo saiu da padrão do `globo_stresa.json` (57 rpm, com os 27 rpm da fase lenta) em algum momento desde a montagem. Marca na montagem (rpm já mudada antes) ou na tecla, e o registro é regravado na hora;
- o `--reproduzir` recusa o registro com algum globo marcado: encerra com código 2 e a mensagem, como um arquivo ilegível;
- o registro não tem campo de rpm: num registro reproduzível a rpm é sempre a padrão, que o `config_id` já confere. A reprodução monta os globos com a rpm padrão, e a tecla continua travada.

**Mantidos da execução anterior:** resultado por globo, rodada que junta globos só com a mesma física bit a bit, nome do arquivo `sorteio-<unix ms>-<pid>-<n>.json`.

**Testes que mudam:**
- `reproducao_com_regra_ligada_igual_ao_original` perde a mudança de rpm. O controle negativo passa a ser o mesmo registro com 1 bit trocado na temperatura, que tem de dar outro estado (prova que o clima gravado entra na física). A comparação fica 4 s depois da largada, com os rotores já girando na rpm padrão;
- `reproducao_com_regra_desligada_solta_no_tick_gravado` (antes `..._no_subpasso_gravado`): o início gravado é o tick 301;
- novos: `rpm_fora_do_padrao_marca_o_registro` (`mod.rs`: na tecla durante o sorteio e na montagem com a rpm já mudada; sem tecla, não marca) e `leitura_recusa_rpm_fora_do_padrao` (`registro.rs`).

### Revisão 4 (09/12/2026, pedida pelo mantenedor)

Depois de testar a reprodução, o mantenedor trocou a opção (b) pela retirada das teclas de rpm. Nas palavras dele:
- "vc vai remover das infos, e do código, a possibilidade de alterarar a velocidade do rpm"
- "No modo simulador normal isso não estará disponível, vai ser sempre o rpm padrão configurado sem possibilidade de mudar antes ou durante."
- "nenhum dos modos seguintes deve permitir alterar o rpm, a não que seja o sandbox."
- "REMOVA, aproveite e melhore a UI onde aparecia essa mensagem, muito suja visualmente sem quebra de linha por coisa"

A rpm é uma variável de categoria especial, que pode mudar durante o sorteio, e fica só para o sandbox futuro. Ele também confirmou na mão que o `--reproduzir` confere num sorteio sem mexer na rpm.

**O que muda em relação à revisão 3:**
- **Saem do `--sorteio`:** as teclas `[` `]` `;` `'` (`teclas()` e `PASSO_RPM`), o `EstadoSorteio::ajustar_rpm` e os campos `rpm_calota`/`rpm_agitador`, a rpm das `EntradasDaMontagem` e a chamada `definir_rpm` na montagem. O globo já nasce na rpm do `globo_stresa.json` (`Globe::vazio`), então a física não muda. O `Globe::definir_rpm` do núcleo fica para o sandbox.
- **Saem do registro:** `rpm_fora_do_padrao`, `Gravador::rpm_saiu_do_padrao` e a recusa na leitura. Sem tecla, a rpm é sempre a padrão, e o `config_id` confere o arquivo.
- **Painel `[K]`:** saem os dois atalhos de rpm.
- **Cartão `[I]`:** passa a ter uma informação por linha, em seções (sorteio, local e clima, física local, globo 1, desempenho, reprodução), sem itens encadeados por "·". Linhas de até 48 caracteres cabem nos 404 px do cartão. A reprodução mostra só o nome do arquivo e quebra a divergência em linhas. O texto sai de uma função pura (`texto_info_tecnica`), testável sem a janela. Os rótulos longos da origem do clima ficam curtos (`OrigemLeitura::rotulo`, usado só no cartão).
- **Fichas:** saem as teclas de rpm e a marcação; a rpm é sempre a padrão, e mudá-la fica para o sandbox.

**Testes:**
- **Novos:** `nenhuma_tecla_muda_a_rpm` (`atalhos.rs`): o catálogo não tem atalho de rpm, e como toda tecla tratada está no catálogo, nenhuma tecla muda a rpm. `cartao_info_uma_informacao_por_linha` (`mod.rs`): cartão de uma reprodução divergente, com aviso de configuração, sem "·" e com linhas de até 48 caracteres.
- **Sai:** `rpm_fora_do_padrao_marca_o_registro` e `leitura_recusa_rpm_fora_do_padrao`. O teste do gravador volta a não marcar rpm.
- **Ajustado:** `reproducao_nao_consulta_nem_sorteia_e_trava_entradas` confere a rpm padrão no globo, sem chamar tecla nenhuma.

## Decisoes tomadas
- **Decisão do mantenedor (09/12/2026), depois da primeira apresentação do Portão 2:** o sorteio oficial não deixa mudar variável nenhuma (rotores sempre na rpm padrão, 57 rpm normal e 27 rpm na fase lenta), e o modo Reproduzir também não: "como iria permitir mudar rpm se tem que comparar esperando o mesmo resultado, vc estaria provando que manipulou pra dar o mesmo resutado". Mexer em rpm, quantidade de bolas e local é do sandbox, e mesmo no sandbox a reprodução não deixa alterar nada: "mesmo no sandbox, se for pra reproduzir, não se deve poder alterara nada, rpm, quantidade de bolas, local, etc". A extensão da rpm foi desfeita na revisão 3 (seção acima), e a decisão foi anotada no roteiro do produto (`docs-mentor/rascunhos/planejamentos/2026-12-05--roteiro-do-produto-sorteio-web.md`).
- **Plano B como aprovado, com as revisões 3 e 4:** por globo, semente, hash curto, tick do início e resultado; a rpm não é entrada do registro.
- **Rpm fixa (revisão 4, decisão do mantenedor):** saem as teclas de rpm do `--sorteio`; a rpm muda só no sandbox futuro. A opção (b) da revisão 3 (marcar o registro e recusar no `--reproduzir`) chegou a ser implementada e testada, e saiu inteira com as teclas.
- **Cartão `[I]` em seções, uma informação por linha** (revisão 4): texto montado por uma função pura (`texto_info_tecnica`), testada sem janela. A reprodução mostra só o nome do arquivo e quebra a divergência em linhas; o terminal continua com a frase inteira.
- **Rodadas.** Um globo que sai dos tubos entra na rodada aberta mais nova se ela não tem esse índice e tem a mesma física bit a bit (passo, regra, ambiente, modo); senão abre outra. Com o Espaço, todos caem na mesma rodada; `1..6` depois do fim abre outra. Uma rodada sai da memória quando todos os seus globos terminaram ou foram remontados.
- **Gravação na largada e no fim**, sempre no `Update` (`escrever_registros_e_avisos`); `ultimo.json` acompanha a rodada mais nova.
- **Travas em duas camadas.** O caminho dos dados fica travado na localidade (`definir_localidade` e `drenar_clima` não mudam nada) e no estado (`ajustar_rpm`, `alterar_quantidade_globos`, sementes do registro em `alocar_semente`); a interface não abre o painel de local (`[L]`, `Shift+L`, pílula, `--painel-local`).
- **`--semente` mantido como depuração** (alternativa a do plano), com a ficha e o comentário do campo corrigidos.
- **Arquivo ilegível ou de formato desconhecido** encerra com código 2 e a mensagem; `config_id` diferente só avisa; `--semente` e `--globos` são ignorados com aviso.
- **Passo fixo vira `EstadoSorteio::avancar_tick`**, com o mesmo `dt_base / subpassos` de antes: fora do modo Reproduzir a física não muda (testes antigos e digest do núcleo intactos).

## O que nao foi feito, e por que
- **Item D** (passo do app igual ao do núcleo): fora, registrado como dívida na TASK-BG-008. O registro guarda o passo, então registros antigos sobrevivem à troca.
- **Sandbox**: não existe ainda; quando existir, traz de volta a mudança de rpm durante o sorteio (o `Globe::definir_rpm` do núcleo ficou), e a reprodução dele também trava tudo.
- **Outros cartões e painéis**: só o `[I]` foi arrumado; o cartão de desempenho continua com os itens encadeados (fora do pedido).
- **Quantidade de globos e cidade no sorteio oficial**: continuam livres no `--sorteio` e gravadas no registro; se forem fixas no oficial, entra no E9.
- **Botão ou tecla "Reproduzir o último"** dentro do app: fica para depois, sobre a mesma base.
- **Limpeza de `telemetry/sorteios/`**: risco aceito no plano, documentado na ficha.
- **Verificador público (E9)**: o formato já nasce para ele (bits, semente em texto, `config_id`, resultado).
- **Travas de interface** (`[L]`, pílula, botões de globo): sem teste automatizado; ficam no roteiro de validação manual. As travas do caminho dos dados têm teste.

## Testes de descoberta
- Na execução anterior (extensão da rpm, desfeita), o controle negativo sem a mudança de rpm **não divergia** 0,75 s depois da largada: os rotores só partem 1,8 s depois (`atraso_dos_rotores_s`). Por isso a comparação ficou em 4 s depois da largada, o que também cobre os rotores girando na rpm padrão.
- O controle negativo da revisão 3 troca o bit 30 da temperatura gravada (cerca de 4 milionésimos de grau): o estado diverge, então o clima gravado entra mesmo na física (modo `AmbienteRealCompleto`: densidade, viscosidade e restituição dependem da temperatura).

## Aprendizados
- Recurso que já existe no app não entra no plano por conta própria: antes de cobrir as teclas de rpm no registro, a pergunta certa era se elas pertenciam ao sorteio oficial ou ao sandbox. A extensão custou uma rodada de implementação, gates e revisão, desfeita na revisão 3.
- Com a regra da largada desligada o globo nunca congela, então contar ticks desde a montagem basta para o início gravado; o contador de subpassos só existia por causa das mudanças de rpm.
- A captura de tela do app (`--captura`) não desenha o texto da interface: para conferir um cartão, o texto sai de uma função pura e um teste o imprime ou confere.
- O perfil de teste do app compila otimizado: os testes de ponta a ponta levam cerca de 6 s.

## Roteiro Sugerido de Validacao Manual (Usuario)
```bash
cargo run --release -- --sorteio --info
```

1. As teclas `[` `]` `;` `'` não mudam nada, e o painel `[K]` não tem mais atalho de rpm (a categoria virou "GLOBOS").
2. O cartão `[I]` mostra uma informação por linha, em seções (sorteio, local e clima, física local, globo 1, desempenho), e cabe na tela sem cortar. Na seção GLOBO 1: "Roda de pás: 57 rpm (27 na fase lenta)".
3. Aperte Espaço e anote os números. `telemetry/sorteios/ultimo.json` traz o `resultado`, sem campo de rpm.

```bash
cargo run --release -- --sorteio --info --reproduzir
```

4. Espaço em outro momento: os mesmos números. A seção REPRODUÇÃO do `[I]` mostra o nome do arquivo e "Reprodução confere"; o terminal também.
5. `[L]`, `Shift+L`, a pílula do local e `[Q]`/`[E]` continuam sem efeito; `[R]` e Espaço repetem a reprodução.
## Desfecho e Validacao Real
**Validação manual parcial do mantenedor (09/12/2026, antes da revisão 4):** o `--reproduzir` conferiu os números de um sorteio feito sem mexer na rpm. Foi nesse teste que ele pediu a retirada das teclas de rpm e um cartão `[I]` mais limpo.

**Comportamento observado (testes automatizados, 09/12/2026, depois da revisão 4):**
- **Regra ligada:** sorteio original com semente do sistema, remontagem pelo clima e Espaço no tick 300. O registro passa pelo texto do arquivo, e a reprodução com Espaço no tick 700 dá o mesmo estado bit a bit 4 s depois da largada: 60 bolas (posição, velocidade, giro) e os dois rotores. Com 1 bit trocado na temperatura gravada, o estado diverge (controle negativo).
- **Regra desligada:** Espaço no tick 301; o registro guarda o início no tick 301. Na reprodução, o Espaço no tick 50 é ignorado e a largada sai sozinha no tick gravado, com o mesmo estado bit a bit.
- **Rpm fixa:** o painel `[K]` não tem atalho de rpm, e como toda tecla tratada está no catálogo, nenhuma tecla muda a rpm. Os globos da reprodução nascem na rpm do `globo_stresa.json`.
- **Cartão `[I]`:** numa reprodução divergente com aviso de configuração, todas as linhas têm até 48 caracteres e nenhuma encadeia itens com "·". A divergência sai em linhas ("Globo 2: diverge", "Esperado: 31 24 51 40 41 56", "Saiu: ..."), e o arquivo aparece só pelo nome.
- **Travas:** resposta de clima simulada, troca e sorteio de cidade, `[Q]`/`[E]` e `[R]` não mudam cidade, ambiente, sementes nem globos. O selo fica `Reproduzindo · Online (15:00 - 05/12/26)`.
- **Registro:** bits, semente `u64::MAX` em texto, subnormal, `-0.0` e `0.1 + 0.2` voltam iguais. Formato desconhecido, JSON inválido, bits inválidos e lista de globos vazia são recusados com mensagem. O gravador junta os globos na rodada, completa no fim, abre rodada nova para o mesmo índice ou outra física e poda o que terminou ou foi remontado. Disco e `ultimo.json` são lidos de volta.
- Fora do modo Reproduzir, os testes antigos do sorteio (clima atrasado, clima depois do Espaço, espera do clima, câmera lenta) seguem verdes, e o núcleo não mudou.

**Gates (comandos declarados, rodados por `task gate`/`task gates`):**
- Primeira execução: testes vermelhos às 00:11 de 09/12/26, verdes às 00:25.
- Revisão 3: vermelhos às 00:58 (marcação de rpm), verdes às 01:01.
- Revisão 4: testes **vermelhos** às 15:24 (saída 101). Falharam só os dois testes novos: `nenhuma_tecla_muda_a_rpm`, com os atalhos `[ / ]` e `; / '` no painel, e `cartao_info_uma_informacao_por_linha`, com "Globos: 2 / 6 (120 bolas) · Estado G1: ..." numa linha só. **Verdes** às 15:28: núcleo 110 ok, app 162 ok.
- tipos (com o check wasm32 do núcleo), lint (`clippy -D warnings`) e build: APROVADO entre 15:26 e 15:29.

**Revisão de task (refeita sobre o diff da revisão 4):** 5 achados, nenhum bloqueante.
- Corrigidos: a leitura do relógio só na largada e o comentário do `--semente`.
- Descartados com motivo: o cartão `[I]` mais alto (pedido explícito; cabe na janela de 920 px), o cartão de desempenho ainda encadeado (fora do pedido) e separar o `mod.rs`. A pasta de registros sem limpeza segue nos riscos aceitos do plano.

**Varredura do §6 do núcleo:** nada encontrado. O registro guarda cidade e clima, sem dado pessoal, e a pasta fica fora do git. O crescimento da pasta (alguns KB por rodada) está nos riscos aceitos do plano.

**Armadilhas:**
- O gate de testes roda a suíte inteira (núcleo e app, 60-130 s): sempre dentro do `systemd-run` com `MemoryMax=8G`.
- Durante um gate em segundo plano, não editar código: a evidência fica presa à árvore em que o comando rodou.
- A captura do app (`--captura`) sai sem o texto da interface; o cartão foi conferido pelo texto da função pura.

**Validação manual:** aprovada pelo mantenedor em 09/12/2026, depois da revisão 4, pelo roteiro acima (teclas de rpm sem efeito, painel `[K]`, cartão `[I]` na tela real, reprodução conferindo): "Validei e autorizo".