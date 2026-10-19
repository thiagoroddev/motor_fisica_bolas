# Contexto do projeto

<!-- Gerado por `node mentor.mjs gerar`. Nao edite a mao: a proxima geracao sobrescreve. -->

**Fase:** construcao · **Rigor:** N1
**Respondido por voce:** 135 · **Padrao do pacote:** 33 · **Em aberto:** 49

Todos os portoes foram respondidos ou dispensados com motivo.

## Respondido por voce

- `projeto.nome`: sala_bolas
- `projeto.uma_frase`: Motor de física 3D em Rust e Bevy com solver viscoelástico contínuo e calibração por IA para bolas esportivas oficiais.
- `projeto.repositorio`: git@github.com:thiagoroddev/motor_fisica_bolas.git
- `projeto.idioma_do_codigo`: pt-BR
- `projeto.licenca`: MIT
- `projeto.classificacao.finalidade`: pessoal
- `projeto.classificacao.maturidade`: prototipo
- `projeto.classificacao.visibilidade_codigo`: publico
- `projeto.classificacao.uso_atual`: somente_autor
- `estado.fase`: construcao
- `rigor.nivel`: N1
- `rigor.promovido_por.dado_pessoal`: false
- `rigor.promovido_por.cobranca_ou_dinheiro`: false
- `rigor.promovido_por.uso_por_terceiros`: false
- `rigor.promovido_por.decisao_automatizada_sobre_pessoa`: false
- `rigor.riscos.dado_pessoal`: ausente
- `rigor.riscos.cobranca_ou_dinheiro`: ausente
- `rigor.riscos.uso_por_terceiros`: ausente
- `rigor.riscos.decisao_automatizada_sobre_pessoa`: ausente
- `rigor.tamanho_do_time`: 1
- `rigor.revisar_em`: 2027-04-19
- `negocio.problema`: Modelagem física simplificada em motores de jogos comerciais (inversão instantânea em 1 frame) que não reproduz a viscoelasticidade contínua, deformação de membrana, saturação Magnus e perda viscoelástica dependente da velocidade em bolas esportivas.
- `negocio.de_quem`: Desenvolvedores de simuladores e jogos esportivos de alta fidelidade física.
- `negocio.como_resolvem_hoje`: Aproximações empíricas rígidas ou scripts ad-hoc sem fundamentação aerodinâmica e biomecânica.
- `negocio.por_que_nao_serve`: Ignora amortecimento Hunt-Crossley, histerese na deformação, crise de arrasto e dados de túnel de vento.
- `negocio.diferencial`: Solver contínuo f64 com micro-substepping viscoelástico acoplado à GPU, calibração automatizada por IA baseada em normas FIFA/CBFS e ensaios laboratoriais.
- `negocio.publico_real`: Desenvolvedores de jogos, pesquisadores e entusiastas de física esportiva.
- `negocio.como_se_paga`: Projeto pessoal / pesquisa open source.
- `negocio.custo_mensal_estimado`: 0
- `negocio.folego_disponivel`: indefinido
- `negocio.criterio_de_sucesso`: Aprovação nos benchmarks normativos oficiais de queda livre, contato contínuo, túnel de vento e aerodinâmica com score >= 90%.
- `negocio.prazo_do_criterio`: 2026-12-31
- `conformidade.jurisdicao_dos_usuarios`: Brasil
- `conformidade.jurisdicao_de_operacao`: Brasil
- `conformidade.relacao`: Open Source
- `conformidade.setor_regulado`: nenhum
- `conformidade.norma_aplicavel`: FIFA Quality Programme / CBFS
- `conformidade.medidas_para_menores`: nao_se_aplica
- `conformidade.dado_pessoal`: false
- `conformidade.dado_sensivel`: false
- `conformidade.fundamentos_por_finalidade`: nao_se_aplica
- `conformidade.conteudo_de_terceiros`: false
- `conformidade.processo_de_moderacao`: nao_se_aplica
- `conformidade.cobranca.modelo`: gratuito
- `conformidade.decisao_automatizada.onde`: calibracao_de_ia
- `conformidade.decisao_automatizada.explicabilidade`: relatorios_json
- `conformidade.decisao_automatizada.contestacao`: parametrizacao_manual
- `conformidade.licencas_verificadas_em`: 2026-10-19
- `conformidade.revisar_em`: 2027-04-19
- `qualidade.metas_nao_funcionais.adequacao_funcional.meta`: 100% dos testes unitários e benchmarks normativos aprovados
- `qualidade.metas_nao_funcionais.adequacao_funcional.aferida_em`: 2026-10-19
- `qualidade.metas_nao_funcionais.adequacao_funcional.resultado`: conforme
- `qualidade.metas_nao_funcionais.desempenho.meta`: Substepping físico a 240 Hz e benchmark headless em < 50 ms
- `qualidade.metas_nao_funcionais.desempenho.aferida_em`: 2026-10-19
- `qualidade.metas_nao_funcionais.desempenho.resultado`: conforme
- `qualidade.metas_nao_funcionais.compatibilidade.meta`: Linux Ubuntu x86_64 e Rust estável
- `qualidade.metas_nao_funcionais.compatibilidade.aferida_em`: 2026-10-19
- `qualidade.metas_nao_funcionais.compatibilidade.resultado`: conforme
- `qualidade.metas_nao_funcionais.usabilidade.meta`: Controles interativos 3D com presets 1-7, alternância B/0 e HUD com toggle X/F10
- `qualidade.metas_nao_funcionais.usabilidade.aferida_em`: 2026-10-19
- `qualidade.metas_nao_funcionais.usabilidade.resultado`: conforme
- `qualidade.metas_nao_funcionais.confiabilidade.meta`: Zero panics no loop de física, ausência de NaN e divisão por zero
- `qualidade.metas_nao_funcionais.confiabilidade.aferida_em`: 2026-10-19
- `qualidade.metas_nao_funcionais.confiabilidade.resultado`: conforme
- `qualidade.metas_nao_funcionais.seguranca.meta`: Execução local sem dependências de rede e sem segredos expostos
- `qualidade.metas_nao_funcionais.seguranca.aferida_em`: 2026-10-19
- `qualidade.metas_nao_funcionais.seguranca.resultado`: conforme
- `qualidade.metas_nao_funcionais.manutenibilidade.meta`: Arquitetura modular em Rust com fichas técnicas e auditoria por bola
- `qualidade.metas_nao_funcionais.manutenibilidade.aferida_em`: 2026-10-19
- `qualidade.metas_nao_funcionais.manutenibilidade.resultado`: conforme
- `qualidade.metas_nao_funcionais.portabilidade.meta`: Rust puro com Bevy sem bindings nativos externos em C/C++
- `qualidade.metas_nao_funcionais.portabilidade.aferida_em`: 2026-10-19
- `qualidade.metas_nao_funcionais.portabilidade.resultado`: conforme
- `problema.processos`: 3 item(s)
- `problema.atores`: 2 item(s)
- `problema.fora_de_escopo`: 2 item(s)
- `uso.perfis`: 3 item(s)
- `uso.tarefa_principal`: Simular, verificar e calibrar o comportamento físico de bolas esportivas oficiais em tempo real e headless.
- `uso.ambiente`: Desktop / Estação de trabalho
- `uso.dispositivo`: Computador com GPU e teclado
- `uso.conexao`: offline
- `uso.atencao_disponivel`: foco total
- `uso.contexto_mais_dificil`: Calibração simultânea de múltiplos parâmetros não lineares de contato e aerodinâmica.
- `uso.necessidades_de_acessibilidade`: HUD alternável em alto contraste e exportação em texto limpo.
- `arquitetura.forma`: Motor de física modular orientado a dados (ECS) em Rust com Bevy
- `arquitetura.estabilidade_dos_requisitos`: estável
- `arquitetura.processo_de_trabalho`: iterativo por modalidade esportiva oficial
- `arquitetura.camadas`: 5 item(s)
- `arquitetura.decisoes_irreversiveis`: 2 item(s)
- `arquitetura.onde_ficam_as_adrs`: docs-mentor/decisoes/
- `persistencia.paradigma`: arquivos locais estruturados (JSON / CSV / JSONL)
- `persistencia.justificativa_se_nao_relacional`: Os dados de telemetria e calibração são relatórios temporais de sessão autocontidos, não demandando transações relacionais.
- `persistencia.entidades_principais`: 4 item(s)
- `persistencia.politica_de_remocao`: Sobrescrita do relatório mais recente e retenção do histórico em JSONL
- `persistencia.retencao`: local permanente
- `persistencia.copia_de_seguranca.configurada`: true
- `persistencia.copia_de_seguranca.restauracao_testada_em`: 2026-10-19
- `persistencia.migracoes.versionadas`: false
- `seguranca.ativos_protegidos`: 2 item(s)
- `seguranca.ameacas_mapeadas`: 1 item(s)
- `seguranca.matriz_de_autorizacao`: local_single_user
- `seguranca.regra_de_posse`: autor_local
- `seguranca.inventario_de_dado_pessoal`: nenhum
- `seguranca.plano_de_incidente`: nao_se_aplica
- `seguranca.segredos.onde_moram`: nenhum segredo utilizado
- `seguranca.segredos.rotacao`: nao_se_aplica
- `ferramentas`: 2 item(s)
- `gates.tipos.comando`: cargo check
- `gates.tipos.declarado_em`: Cargo.toml
- `gates.lint.comando`: cargo clippy -- -D warnings
- `gates.lint.declarado_em`: Cargo.toml
- `gates.testes.comando`: cargo test
- `gates.testes.declarado_em`: Cargo.toml
- `gates.build.comando`: cargo build
- `gates.build.declarado_em`: Cargo.toml
- `gates.validacao_manual.existe`: true
- `gates.validacao_manual.o_que`: Executar cargo run e testar alternância visual e física de bolas no 3D
- `convencoes.idioma`: pt-BR
- `convencoes.commit`: conventional
- `convencoes.nomes_de_arquivo`: kebab-case
- `convencoes.onde_ficam_as_adrs`: docs-mentor/decisoes/
- `versionamento.ramo_principal`: main
- `versionamento.estrategia_de_ramos`: direto-no-main
- `versionamento.revisao_antes_do_merge`: false
- `versionamento.quem_aprova`: autor
- `versionamento.protecao_do_ramo_principal`: false
- `versionamento.esquema_de_versao`: semver
- `versionamento.release_automatizado`: false
- `versionamento.uma_tarefa_por_ramo`: false
- `versionamento.apaga_ramo_no_merge`: false
- `configuracoes_de_plataforma.protecao_do_ramo_principal`: false
- `configuracoes_de_plataforma.apagar_ramo_apos_merge`: false
- `configuracoes_de_plataforma.alertas_de_vulnerabilidade`: true
- `configuracoes_de_plataforma.atualizacoes_de_seguranca`: true
- `configuracoes_de_plataforma.segredos_do_ambiente_de_esteira`: false
33 campo(s) vieram preenchidos pelo pacote e ainda nao foram olhados.
Valem enquanto ninguem decidir outra coisa.

> O JSON completo, com os campos em aberto, esta' em `docs-mentor/contexto.json`.
