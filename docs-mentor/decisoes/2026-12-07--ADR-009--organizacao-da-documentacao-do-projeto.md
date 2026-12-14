# Decisão — ADR-009 · Organização da documentação do projeto

## Contexto e restrições

O projeto tem 10 bolas e 6 modos de jogo saindo do mesmo binário, e cada modo tem teclas próprias.
O `README.md` da raiz acumulava dois papéis: era a porta de entrada e também o manual da sala
principal, com o mapa de teclas dela, o roteiro de quedas altas, o diagnóstico de F1 a F6 e a
telemetria. Isso tinha dois custos:

- **Quem chegava não via a visão geral.** Faltava saber quantas bolas e modos existem e como rodar
  cada um.
- **A revisão de documentação de 07/12/2026 achou cópias do código envelhecidas.**
  (`docs-mentor/rascunhos/analises/2026-12-07--revisao-de-documentacao.md`). Achou uma tecla
  trocada no README e uma função citada que não existe mais. Depois que a física foi para
  `crates/nucleo_bolas` (ADR-008), 12 documentos ficaram com caminhos `src/physics/` mortos. Também
  achou tabelas de LUT copiadas que já divergiam do `profile.rs`, e o mapa da documentação apontava
  um desenho de outubro como "parâmetros no código".

A TASK-DOC-006 já tinha criado uma ficha para cada modo nascido de uma bola, na pasta `Modos/` dessa
bola. Faltava registrar a regra e completar o que ficou de fora: a sala principal, que usa todas as
bolas, continuava descrita no README.

O problema canônico é o **documentation drift** (*docs-as-code*). A divisão adotada segue o
Diátaxis: uma porta de entrada, uma referência por funcionalidade e a explicação separada da
referência.

## Alternativas

1. **Manter o README como manual da sala.** Não custa nada agora, mas mistura visão geral com a
   referência de um modo, e o mapa de teclas de um modo ocupa o lugar da visão de todos.
2. **Diátaxis completo** (tutorial, guia, referência, explicação em quatro pastas). Reorganizaria as
   sínteses e as pesquisas sem necessidade e quebraria os links do mapa.
3. **README como visão geral, uma ficha por modo e um diagrama das pastas.** Usa a estrutura que já
   existe (`<bola>/Modos/`) e move o conteúdo da sala para a ficha dela.
4. **Gerar a referência de teclas a partir do código**, como `src/sorteio/atalhos.rs`, que tem teste.
   Não envelhece, mas a sala principal trata teclas soltas em `src/main.rs`. Exige mudança de código.

## Decisão

Adotar a opção 3. A opção 4 fica como o caminho preferido para cada modo quando o código ganhar um
catálogo de atalhos.

- **README da raiz:** porta de entrada. Diz o que é o projeto, quais e quantas bolas existem, quais
  modos existem e o comando de cada um, como rodar os testes, onde fica o código e onde está a
  documentação, com o diagrama das pastas.
- **Ficha de modo:** cada modo tem uma ficha `.md`, que é dona das teclas, dos controles, das flags
  e das regras do modo.
  - Modo que nasce de uma bola: a ficha fica em `<bola>/Modos/`.
  - Modo que usa várias bolas (a sala principal): a ficha fica em
    `2 — Sinteze Detalhada por Modalidade/Modos/`.
- **Diagrama:** fica no README e mostra as pastas da documentação, não os arquivos. O mapa por
  pergunta (`docs-mentor/referencias.md`) continua apontando os documentos um a um.
- **Valor copiado do código:** o documento diz de qual constante o valor veio. Quando o documento e o
  código divergem, vale o código. Âncoras apontam pelo nome da constante ou da função, nunca pelo
  número da linha.
- **Desenho anterior ao código:** documento que descreve o desenho, e não o que está implementado,
  traz na primeira linha que é desenho e que o código é a fonte.
- **Resultados de benchmark** (TASK-SPIKE-012, replanejamento do E11 de 13/12/2026): a pasta
  `benchmark/` na raiz, versionada, guarda o esquema de toda rodada (`esquema/registro.schema.json`) e
  as rodadas em `resultados/<engine>/<plataforma>/`, uma por arquivo, com o `indice.json` gerado por
  `benchmark/registro.mjs` e as rodadas do E2 em `resultados/legado-e2/`. Só entra rodada do botão
  Medir; teste de laboratório fica fora do git.
- **Código do benchmark de engines** (TASK-SPIKE-019): sai do laboratório e mora em `benchmark/`, ao
  lado dos resultados. `contrato/painel.json` é o contrato do painel que toda engine lê;
  `servidor/` recebe as rodadas e serve a página de links e os APKs; `nucleo_nativo/` é o núcleo por
  ABI C (membro do workspace do Cargo, conferido pelos gates); `microteste/` compara as linguagens;
  `engines/<engine>/` guarda o preparo e o projeto de cada engine; `atalhos/` gera os atalhos do
  desktop; `OBSERVACOES.md` registra o que as medidas mostraram. O que os scripts geram (exportados,
  cópias da cena, chave de assinatura, APKs, saídas) fica fora do git pelo `.gitignore`.

## Consequências

- Criar um modo novo inclui escrever a ficha dele, pôr uma linha na tabela "Modos e comandos" do
  README e uma entrada no mapa. Isso já é o Passo 4 da skill `ball-lifecycle-engineer`.
- Criar uma pasta ou um tipo novo de documento inclui atualizar o diagrama do README.
- A tabela de teclas na ficha ainda é cópia do código. Ela é conferida na tarefa que muda as teclas,
  até o modo ganhar um catálogo de atalhos testado, como o do sorteio.
- A organização pode ser revertida movendo texto. O custo permanente é seguir a fronteira entre
  README e ficha ao documentar.

```json mentor:diretrizes
[
  {
    "id": "DIR-ADR-009-01",
    "adr": "2026-12-07--ADR-009--organizacao-da-documentacao-do-projeto",
    "titulo": "README da raiz é visão geral",
    "estado": "aceita",
    "regra": "O README.md da raiz diz o que é o projeto, quais e quantas bolas existem, quais modos existem com o comando de cada um e a ficha de cada modo, como rodar os testes, onde fica o código e onde está a documentação, com o diagrama das pastas. Mapa de teclas, controles e guia de uso de um modo não entram no README; vão para a ficha do modo.",
    "alcance": "README.md",
    "excecoes": [],
    "substitui": []
  },
  {
    "id": "DIR-ADR-009-02",
    "adr": "2026-12-07--ADR-009--organizacao-da-documentacao-do-projeto",
    "titulo": "Cada modo tem uma ficha com as suas teclas",
    "estado": "aceita",
    "regra": "Todo modo do binário (inclusive a sala principal) tem uma ficha .md com como rodar, teclas e controles, flags e regras que não podem quebrar. Modo nascido de uma bola fica em docs/DOC IMPLEMENTADO - SINTEZE/2 — Sinteze Detalhada por Modalidade/<bola>/Modos/; modo de várias bolas fica em 2 — Sinteze Detalhada por Modalidade/Modos/. Quando o modo tem catálogo de atalhos com teste (src/sorteio/atalhos.rs), a ficha aponta para ele em vez de copiar a lista.",
    "alcance": "docs/DOC IMPLEMENTADO - SINTEZE/2 — Sinteze Detalhada por Modalidade e README.md",
    "excecoes": [],
    "substitui": []
  },
  {
    "id": "DIR-ADR-009-03",
    "adr": "2026-12-07--ADR-009--organizacao-da-documentacao-do-projeto",
    "titulo": "Diagrama da estrutura da documentação no README",
    "estado": "aceita",
    "regra": "O README.md tem um diagrama das pastas da documentação (docs/ e docs-mentor/), no nível de pasta. Criar, mover ou apagar uma pasta ou um tipo de documento atualiza o diagrama na mesma tarefa.",
    "alcance": "README.md, docs/ e docs-mentor/",
    "excecoes": [],
    "substitui": []
  },
  {
    "id": "DIR-ADR-009-04",
    "adr": "2026-12-07--ADR-009--organizacao-da-documentacao-do-projeto",
    "titulo": "Valor copiado do código cita a constante e perde para o código",
    "estado": "aceita",
    "regra": "Documento que copia valor do código (LUT, constante de perfil, tecla) diz de qual constante ou arquivo ele vem; em divergência, vale o código e o documento é corrigido. Âncoras apontam pelo nome da constante, da função ou da seção, nunca por número de linha.",
    "alcance": "docs/DOC IMPLEMENTADO - SINTEZE e README.md",
    "excecoes": [
      "Alteraçoes feitas.md por bola, que é registro histórico das mudanças"
    ],
    "substitui": []
  },
  {
    "id": "DIR-ADR-009-05",
    "adr": "2026-12-07--ADR-009--organizacao-da-documentacao-do-projeto",
    "titulo": "Desenho anterior ao código é marcado",
    "estado": "aceita",
    "regra": "Documento em docs/DOC IMPLEMENTADO - SINTEZE que descreve desenho e não o que está implementado traz, logo abaixo do título, a linha de status dizendo que é desenho original e que o código é a fonte.",
    "alcance": "docs/DOC IMPLEMENTADO - SINTEZE",
    "excecoes": [],
    "substitui": []
  }
]
```
