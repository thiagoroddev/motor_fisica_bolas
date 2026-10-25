# Melhorias do pacote, vistas daqui

> Anotado por `mentor anotar --sobre pacote`. **Nao vira tarefa deste projeto.**
> Entra no relatorio de campo, e o trabalho acontece no repositorio do `mentor-agent`.

- **25/10/26 16:45** · task revisar quebra com ENOENT quando o diff tem caminho com acento: o git devolve o caminho citado com escapes octais (core.quotePath) e o script abre o literal. Contorno usado em 25/10/2026: GIT_CONFIG_COUNT=1 GIT_CONFIG_KEY_0=core.quotepath GIT_CONFIG_VALUE_0=false. Também: o escopo de task revisar inclui arquivos mudados por outras tarefas durante as pausas, embora o finalizar exclua esses períodos.
