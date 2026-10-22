# TASK-CHORE-003 · Remover avisos Clippy preexistentes sem alterar o comportamento

## Plano aprovado

**Origem:** descoberta em TASK-CHORE-002. A migração para Bevy estável expôs seis avisos Clippy anteriores à migração; o mantenedor pediu correção separada para facilitar reversão.

**Problema:** `cargo clippy -- -D warnings` reprova três funções com muitas entradas, um condicional aninhado e duas expressões não idiomáticas.

**Escopo:**

- `src/physics/solver.rs`: três `#[expect(clippy::too_many_arguments)]` específicos e colapso equivalente do condicional de TOI.
- `src/main.rs`: `RangeInclusive::contains` e `Option::is_none_or` em substituição semântica às expressões apontadas pelo Clippy.
- Não alterar fórmulas, constantes, parâmetros, limites, controles ou comportamento; não adicionar dependências nem novos testes.

**Alternativas:** preferida a correção localizada e verificável por Clippy. Agrupar argumentos em structs alteraria interfaces e ampliaria risco. Desativar lints no crate esconderia outros problemas e enfraqueceria o gate.

**Critérios:** Clippy, tipos, testes e build passam; revisão confirma diff sem efeito físico; operador confirma que a janela e a interação básica continuam funcionando.

**Validação:** `node mentor.mjs task gates TASK-CHORE-003` e revisão das duas fontes. Depois, executar `cargo run` e confirmar sala/HUD, alternância de bola, lançamento com `1` + Espaço e reinício com `R`.

**Reversibilidade:** um commit próprio `chore(TASK-CHORE-003): corrigir avisos Clippy preexistentes`; pode ser revertido sem desfazer a migração Bevy.

## Decisoes tomadas
A execução permanece restrita aos seis diagnósticos Clippy existentes, em commit separado da migração Bevy.

## O que nao foi feito, e por que
Nenhuma alteração de fórmula, calibração, controle, assinatura ou dependência será incluída. Não serão criados testes novos: a suíte existente cobre a regressão necessária.

## Testes de descoberta
Nenhum teste novo é necessário; serão executados os testes existentes após as reescritas.

## Aprendizados
As três expectativas `#[expect]` restritas por função permitem manter assinaturas do solver sob `-D warnings`; as reescritas de condições passaram pela suíte sem exigir mudanças de comportamento.

## Roteiro Sugerido de Validacao Manual (Usuario)
A alteração é lint-only. Para confirmar que a execução continua normal, rode `cargo run` e verifique sala/HUD; alterne a bola; lance com `1` + Espaço; reinicie com `R`.

## Desfecho e Validacao Real
- **Comportamento observado:** as correções ficaram limitadas a anotações para três casos intencionais de aridade e três expressões equivalentes. Nenhuma fórmula, constante, parâmetro, controle ou dependência foi alterada.
- **Gates:** `cargo clippy -- -D warnings`, `cargo check`, `cargo test` (14 testes existentes) e `cargo build` passaram, registrados pelo Mentor. A revisão leve do diff examinou os dois arquivos de código e não encontrou achados.
- **Validação manual:** o operador confirmou que a sala/HUD, alternância com B ou 0, lançamento com 1 + Espaço e reinício com R continuam funcionando após a limpeza lint-only.
- **Ambiente e armadilhas:** a execução usa o diretório de build configurado pelo projeto fora do checkout; não houve falha de compilação ou bloqueio de lock nesta tarefa. Nenhuma alteração de dependência foi necessária.
- **Varredura obrigatória:** não foram identificados nesta tarefa riscos de segurança, dados pessoais expostos, problemas de desempenho com impacto de usuário, requisitos ausentes/contraditos ou gates declarados que não verifiquem nada.

## Plano Técnico Integral (Portão 1)
O objeto abaixo preserva integralmente o plano aprovado registrado no Mentor, sem resumo:

```json
{
  "muda": [
    "src/physics/solver.rs — add three narrow #[expect(clippy::too_many_arguments)] annotations with function-specific reasons; collapse the nested analytical TOI condition without changing its predicate or assignments.",
    "src/main.rs — replace the inclusive drop-height comparison with RangeInclusive::contains and map_or(true, ...) with is_none_or(...), preserving the expressions’ semantics.",
    "docs-mentor/tarefas/abertas/TASK-CHORE-003.json e .md — plano, evidências, resultado da revisão e gates registrados pelo Mentor."
  ],
  "criterios_aceite": [
    {
      "texto": "O gate Clippy passa sem novos avisos e sem ocultar avisos além das três aridades intencionais.",
      "teste": "node mentor.mjs task gate TASK-CHORE-003 lint"
    },
    {
      "texto": "A suíte existente, tipos e build passam após as mudanças.",
      "teste": "node mentor.mjs task gates TASK-CHORE-003"
    },
    {
      "texto": "O diff não altera fórmulas, constantes, parâmetros, controle ou resultado físico; as três expectativas Clippy são estreitas e justificadas.",
      "teste": "revisar o diff de src/physics/solver.rs e src/main.rs; node mentor.mjs verificar"
    },
    {
      "texto": "A aplicação continua utilizável na janela 3D após a limpeza lint-only, confirmada pelo operador.",
      "teste": "cargo run e validação manual interativa com o roteiro da narrativa."
    }
  ],
  "pedido_original": "Aplique todas as correções necessárias, mas faça a limpeza de lint em uma tarefa separada para facilitar reversão e recuperação.",
  "solucao_sugerida": "Tratar os seis avisos Clippy em tarefa e commit próprios: três #[expect] justificadas para funções com muitas entradas e três reescritas equivalentes.",
  "alternativas_profissionais": [
    {
      "pratica": "Correção lint-only localizada com #[expect(clippy::too_many_arguments)] em cada função e justificativa específica, além das três expressões idiomáticas equivalentes.",
      "pegaria_o_caso": "Sim. Mantém as fronteiras de cálculo atuais e satisfaz Clippy sem alteração semântica; #[expect] acusa se o lint deixar de ocorrer.",
      "custo": "Três justificativas devem permanecer válidas; o gate precisa ser executado após a edição."
    },
    {
      "pratica": "Agrupar parâmetros em structs de contexto e redesenhar as interfaces do solver.",
      "pegaria_o_caso": "Poderia remover os avisos de aridade, mas vai além da limpeza solicitada e altera as interfaces e o acoplamento do solver.",
      "custo": "Refatoração mais ampla, com maior risco físico e necessidade de calibração/revisão; inadequada para esta correção."
    },
    {
      "pratica": "Desativar ou permitir globalmente os lints no crate.",
      "pegaria_o_caso": "Faria o gate passar superficialmente, mas esconderia avisos atuais e futuros em mais código.",
      "custo": "Enfraquece a verificação do projeto e não corrige os casos específicos; descartada."
    }
  ],
  "problema_canonico": "Conformidade estática com Clippy sob -D warnings para lints preexistentes em código Rust.",
  "discordancia": {
    "o_que_faria_diferente": "Nada a objetar ao pedido de separar a mudança para reversibilidade; manter as assinaturas de solver nesta tarefa é proporcional.",
    "o_que_preocupa": "Uma expectativa ampla poderia silenciar problemas futuros; por isso cada #[expect] fica numa função, com razão específica e gate estrito.",
    "o_que_existe_pronto_80_porcento": "Clippy integrado ao Cargo e suíte de testes existente; nenhuma biblioteca ou dependência adicional é necessária."
  },
  "impacto": "Somente duas áreas de código existentes: funções e condição de busca de contato em src/physics/solver.rs, e duas expressões de telemetria em src/main.rs. Sem mudanças em dados físicos ou contrato externo.",
  "riscos": [
    "Uma justificativa genérica em #[expect] pode ocultar mudança futura de responsabilidade; cada expectativa será localizada e nominal.",
    "Uma reescrita de condição pode introduzir desvio de limite; testes existentes e revisão confirmam preservação de >= / <= e do fallback.",
    "O registro Clippy pode variar entre versões; o gate usa a versão instalada e continua sendo parte da proteção."
  ],
  "dependencias_novas": [],
  "proporcionalidade": "Foi pedido tirar seis avisos e preservar reversibilidade. A proposta altera só duas fontes com três expectativas pontuais e três expressões equivalentes; refatorar interfaces ou mexer no solver físico seria maior que o problema e dificultaria a reversão.",
  "decisoes_aplicaveis": {
    "motivo_ausencia": "Não há ADR aplicável a estilo de Clippy. O padrão Bevy/solver e a habilidade bevy-ball-physics aplicam-se para preservar o contrato numérico e o desempenho do solver.",
    "itens": []
  },
  "reuso": {
    "existentes": [
      "Gates Cargo declarados no contexto: cargo check, cargo clippy -- -D warnings, cargo test e cargo build.",
      "Funções existentes do solver e seus testes em src/physics; não será criado um novo framework de lint.",
      "Padrão docs-mentor/padroes-de-stack/bevy-ball-physics.md e habilidade bevy-ball-physics."
    ],
    "novos": [],
    "motivo_sem_reuso": null
  },
  "habilidades": {
    "planejamento": [
      {
        "nome": "planejamento",
        "motivo": "Replanejar a correção em tarefa separada, com escopo e rollback próprios.",
        "origem": ".agents/skills/planejamento/SKILL.md"
      }
    ],
    "execucao": [
      {
        "nome": "bevy-ball-physics",
        "motivo": "Preservar matemática em f64, alocação zero no solver e semântica das condições de contato ao fazer alterações lint-only.",
        "origem": ".agents/skills/bevy-ball-physics/SKILL.md"
      },
      {
        "nome": "test-design",
        "motivo": "Usar a suíte existente como proteção de regressão sem adicionar testes desnecessários.",
        "origem": ".agents/skills/test-design/SKILL.md"
      }
    ]
  },
  "avaliacao": {
    "planejamento": {
      "tamanho": "P",
      "complexidade": "moderada",
      "dimensao_dominante": "profundidade_raciocinio",
      "justificativa": "Seis diagnósticos simples, mas em solver de física com limiares semânticos; preservar exatamente operadores e resultados requer revisão cuidadosa.",
      "perfil_modelo": "geral",
      "effort": "medio"
    },
    "execucao": {
      "tamanho": "P",
      "complexidade": "moderada",
      "dimensao_dominante": "validacao_discriminatoria",
      "justificativa": "Alterações locais sem dependências novas; Clippy, testes existentes, revisão do diff e confirmação visual separam mudanças de estilo de regressões.",
      "perfil_modelo": "geral",
      "effort": "medio"
    }
  },
  "restricoes_reavaliadas": [],
  "meio_de_validacao": {
    "tipo": "testes_automatizados",
    "por_que_nao_basta": "Compilação e testes existentes não substituem a validação visual solicitada pelo contexto do projeto; o operador confirmará o uso básico depois da alteração.",
    "porque_nao_automatizado": "A abertura da janela, HUD e interação 3D só podem ser confirmadas pelo operador.",
    "roteiro": "cargo run; verificar sala/HUD, alternar a bola, lançar com 1 + Espaço e reiniciar com R.",
    "artefato": "Evidência manual registrada em TASK-CHORE-003.",
    "casos": "Inicialização da sala/HUD, alternância de bola, lançamento e reinício respondem após o commit lint-only."
  },
  "composicao": null
}
```
