# Ideia · Software de benchmark de engines

- **Data:** 2026-12-13
- **Relacionado:** épico E11 (`docs-mentor/rascunhos/planejamentos/2026-12-13--teste-de-engines-nativas.md`, seção 12); E2 (`2026-12-12--e2-teste-da-plataforma-web.md`).

## A ideia, nas palavras do mantenedor

> "esse projeto vem mostrando o potencial de ser um software de benckmark de engines."

## O que já existe e serviria

- **Cena neutra:** `cena.json` e os `.glb` universais, lidos igual por Babylon, Three, Bevy web e Godot.
- **Painel e presets comuns:** `painel.json`, com o que cada engine não tem desligado e o motivo.
- **Física única:** o núcleo Rust por ABI C (nativo) ou wasm (web), com digest conferido. A carga de CPU
  é a mesma em todas as engines, e a comparação mede só a engine.
- **Registro único** (a partir da F2a): `benchmark/esquema/registro.schema.json` e
  `benchmark/resultados/<engine>/<plataforma>/`.
- **Microteste de linguagens:** o mesmo passo de contato em Rust, C++, C# e GDScript, com bits iguais.

## Perguntas em aberto

- Público: quem usaria (estúdios escolhendo engine, criadores de conteúdo, estudantes)?
- Forma: página pública com os resultados do projeto, ou ferramenta que terceiros rodam nos aparelhos deles?
- Cena: a do sorteio basta, ou um benchmark precisa de cenas por tipo de carga (muitas luzes, muitos
  objetos, física pesada)?
- Licenças: o que as licenças da Unity e do Unreal permitem publicar sobre desempenho comparado.

## Destino

Ideia anotada, sem escopo. O E11 é a prova de que as peças funcionam; a decisão de seguir vem depois da F5.
