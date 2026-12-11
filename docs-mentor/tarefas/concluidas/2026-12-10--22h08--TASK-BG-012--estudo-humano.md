# TASK-BG-012 · Arsenal da biomecânica deixa de gravar o estado de uso no arquivo versionado de assets

<!-- mentor:plano:inicio -->
## Plano (Portão 1)

**Origem:** RG-002-A02 (`docs-mentor/arquitetura/revisoes-gerais/RG-002.md`). Cerimônia Standard, perfil compacto.

### Problema

O modo biomecânica grava o estado de uso (a "Última Sessão" a cada ajuste, e os slots no F5) em `assets/data/biomecanica_arsenal.json`, que está no git. Toda sessão suja o `git status`; o commit `bb77e3d` (`chore(light): ajustes do arsenal salvo pelo modo biomecanica`) foi só isso.

O desenho original (TASK-RF-020) pedia "persistência em arquivo JSON local"; o arquivo foi versionado junto com a tarefa. **Os presets de fábrica não dependem dele:** vêm do código (`ArsenalStorage::default`, `KickPreset::parameters`), e `load_arsenal` já trata arquivo ausente ou inválido voltando aos padrões (critério da TASK-RF-020, teste `fallback_seguro_para_json_ausente_ou_invalido`). Então o arquivo no git é só estado de uso.

**Nome canônico:** separação entre configuração versionada e dados do usuário (12-factor; XDG Base Directory).

### Alternativas

| | Prática | Pega o caso? | Custo |
|---|---|---|---|
| **A (recomendada)** | Arquivo local ignorado pelo git, no mesmo caminho: `.gitignore` + `git rm --cached`, como já é feito com `telemetry/latest_run.json` | Sim. Nada versionado se perde | Sem código Rust: uma linha no `.gitignore`, o untrack e uma linha na ficha |
| B | Pasta de dados do usuário do sistema (XDG, `~/.local/share/sala_bolas/`, crate `directories`) | Sim; é o padrão de app desktop distribuído | Dependência nova, caminho por sistema, migração do arquivo atual. Desproporcional num protótipo que roda com `cargo run` |
| C | Só a "Última Sessão" sai do arquivo; os slots continuam versionados | Parcial: o F5 ainda sujaria o git | Dois arquivos e migração |

A RG-002 sugeria também ler o caminho em tempo de execução, em vez de `env!("CARGO_MANIFEST_DIR")` fixado na compilação. Fica fora: só importa se o binário for movido para outra pasta ou máquina, o que não acontece hoje.

### O que muda (opção A)

- **[MODIFY] `.gitignore`**: ignora `assets/data/biomecanica_arsenal.json`, com comentário (estado de uso do modo biomecânica; os presets de fábrica vêm do código).
- **[UNTRACK] `assets/data/biomecanica_arsenal.json`**: `git rm --cached`; o arquivo local fica no disco, intacto.
- **[MODIFY] ficha `Laboratorio biomecanico.md`**: a linha do arsenal diz que o arquivo é local, fora do git, e que sem ele o modo abre com os presets de fábrica (DIR-ADR-009-02).
- **[MODIFY] `src/biomecanica/rig.rs`**: só a doc de `arsenal_path`, com a mesma informação.

### Critérios de aceite

1. Usar o modo (salvar pose, trocar slot, ajustar) não muda o `git status`. Conferido com `git check-ignore -v` e `git status` depois de gravar o arquivo.
2. O arquivo local atual continua no disco, e o modo abre com a última sessão do mantenedor.
3. Sem o arquivo (clone novo), o modo abre com os presets de fábrica e cria o arquivo ao salvar. Teste existente `fallback_seguro_para_json_ausente_ou_invalido`.
4. Gates `testes`, `tipos` e `lint` verdes.

### Discordância e riscos

- **O que eu faria diferente:** nada para o escopo; B só vale quando o app for distribuído como binário.
- **Risco:** em outra cópia do repositório, o `git pull` que traz o untrack apaga o arquivo do disco dela, e o arsenal ali volta aos presets de fábrica. Se houver outra cópia com poses que importam, copie o arquivo antes do pull.
- **Anotado, fora do escopo:** os testes do arsenal compartilham um arquivo fixo no temp (`biomecanica_arsenal_test.json`) e rodam em paralelo. Nunca falharam, mas podem um dia interferir entre si.

### Proporcionalidade

Pediram que o arsenal pare de gravar o estado de uso num arquivo versionado; proponho ignorar e deixar de rastrear esse arquivo, sem mudar código, porque os presets de fábrica já estão no código. É menor que o sugerido porque o binário não é distribuído.

### Decisões, reuso e avaliação

- **DIR-ADR-009-02:** a ficha do modo é atualizada junto. DIR-ADR-008-01 não se aplica (núcleo intocado).
- **Reuso:** o padrão do `.gitignore` para saídas regravadas; os presets no código; `load_arsenal` com o fallback que já existe. Nada novo.
- **Avaliação:** P/P, complexidade baixa. A dúvida é de produto (o arsenal versionado era intencional?), não técnica.
- **Validação:** gates `tipos`, `lint`, `testes` (o código só muda em comentário); `determinismo` não se aplica.
<!-- mentor:plano:fim -->

## Decisoes tomadas
- **Opção A**, aprovada pelo mantenedor: o arquivo fica no mesmo caminho, ignorado pelo git e fora do índice (`git rm --cached`). Nenhuma mudança de comportamento no app.
- O comentário do `.gitignore` explica o porquê (estado de uso; presets de fábrica no código), para ninguém voltar a versioná-lo achando que é configuração.

## O que nao foi feito, e por que
- Caminho em tempo de execução no lugar de `env!("CARGO_MANIFEST_DIR")`: fora, porque o binário não é distribuído (decidido no Portão 1).
- Pasta de dados do usuário do sistema (opção B) e separação só da última sessão (opção C): descartadas no Portão 1.
- Testes do arsenal compartilhando um arquivo fixo no temp: anotado, sem mudança.

## Testes de descoberta
Nenhum. Conferido que um clone novo (sem `assets/data/`) funciona: `save_arsenal` cria o diretório pai antes de gravar, e `load_arsenal` volta aos presets quando o arquivo falta.

## Aprendizados
- Com o único arquivo de `assets/data/` ignorado, `git status --ignored` mostra a pasta inteira como ignorada (`!! assets/data/`), e a pasta deixa de existir num clone novo. O código já trata isso.
- `git rm --cached` num arquivo de estado vira exclusão no disco de quem fizer `git pull` em outra cópia.

## Roteiro Sugerido de Validacao Manual (Usuario)

1. Abrir o modo e mexer numa articulação (isso grava a "Última Sessão"):
   `cargo run --release -- --biomecanica`
2. Fechar e rodar `git status`: `assets/data/biomecanica_arsenal.json` não aparece.
3. Abrir de novo: a pose ajustada volta (o arquivo local continua sendo lido).

## Desfecho e Validacao Real

Entregue: `assets/data/biomecanica_arsenal.json` fora do git (`.gitignore` com comentário e `git rm --cached`). O arquivo local do mantenedor continua no disco, idêntico (conferido com `cmp` contra uma cópia feita antes). `git check-ignore -v` aponta a regra nova; a ficha do modo e a doc de `arsenal_path` dizem que o arquivo é local.

Gates (`task gates`): `tipos`, `lint`, `testes`, `build` e `determinismo` aprovados. O código Rust só mudou num comentário. Revisão de task registrada sem achados.

Validação manual: dispensada pelo mantenedor no Portão 2 (protótipo pessoal; o app não muda de comportamento). O roteiro acima fica como referência.

```json mentor:memoria
{
  "resultado": "O arsenal do modo biomecanica (assets/data/biomecanica_arsenal.json) passou a ser estado local fora do git; usar o modo nao suja mais o git status. Presets de fabrica continuam no codigo.",
  "aprendizados": [
    "git rm --cached num arquivo de estado vira exclusao no disco de quem faz git pull em outra copia",
    "Os presets de fabrica do arsenal vem de ArsenalStorage::default e KickPreset::parameters; o JSON nunca foi fonte deles"
  ],
  "limites_conhecidos": [
    "O caminho continua fixado na compilacao por env!(CARGO_MANIFEST_DIR); so importa se o binario for movido",
    "Os testes do arsenal compartilham biomecanica_arsenal_test.json no temp e rodam em paralelo"
  ]
}
```
