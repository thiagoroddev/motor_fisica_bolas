# Rascunho de épico · Teste de engines nativas (desktop e Android)

13/12/2026 · gerado pela F4 do E2 (TASK-SPIKE-009) · **rascunho:** não foi planejado nem aprovado.

## Problema de fundo

O E2 decidiu a web: Babylon.js (ADR-010). O app nativo ainda não tem plataforma.
- **O Bevy está fora:** o mantenedor o considera perdido no multiplataforma, porque o Bevy web não passa
  no celular. O Bevy nativo no Android nunca foi medido.
- **O objetivo:** uma engine que rode bem no desktop e no Android com a mesma cena, a mesma física e o
  mesmo visual de referência.

## Ordem combinada (13/12/2026)

1. **Godot 4:** é aberta e leve, e exporta para o Android. A física entra pelo núcleo Rust via
   GDExtension (`gdext`).
2. **Unity:** a física entra pelo núcleo como biblioteca nativa (C ABI) chamada do C#.
3. **Unreal:** por último. É a mais pesada no celular, e a física entra pelo núcleo como biblioteca
   nativa em C++.

## O que o E2 já deixa pronto

**Contratos neutros de engine:**
- a cena: `cena.json` v1 e os glb, com a versão universal sem compressão;
- o quadro da física;
- a bola por shader: `bola.json` e `bola.wgsl`, que precisa ser traduzido para a linguagem de shader de
  cada engine.

**Réguas de medida:**
- o roteiro de 70 s, os perfis mínimo, normal e completo, e o critério do celular (30 FPS no plano aberto,
  primeiro quadro em até 10 s);
- o digest da física `34fd7be2d5a90bd0`.

## Alternativas a ponderar no planejamento

- **Babylon Native, ou empacotar o Babylon web num app (WebView ou Capacitor):** reaproveita o código do
  E6. No M35, a página web já dá 54–58 FPS no mínimo.
- **Bevy nativo no Android:** nunca foi medido e é o menor custo de porte. Vale uma medida curta antes de
  descartá-lo.

## Perguntas em aberto

- **Escopo da medida:** cada engine mede só o desempenho, ou também a beleza com um painel de efeitos?
- **Aparelhos:** o M35 basta, ou entra outro aparelho Android?
- **Ordem com o E6:** o épico vem antes, depois ou em paralelo ao E6?
