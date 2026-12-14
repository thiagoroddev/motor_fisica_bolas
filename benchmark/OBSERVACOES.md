# Observações do benchmark de engines

O que as medidas já mostraram e vale saber antes de escolher engine ou linguagem. Cada observação diz
onde foi medida, com o quê e de onde vem o número. Os dados brutos de cada rodada estão em `resultados/`
(índice em `resultados/indice.json`).

## 1. Linguagens no passo de contato entre bolas (desktop)

**Onde:** desktop Linux, Intel Core i5-10400F, 13/12/2026. **Ainda não medido no celular.**

**O que mede:** o laço mais quente da física, o contato entre 60 bolas (Hertz com amortecimento
Hunt–Crossley, todos os pares). O mesmo algoritmo foi escrito operação por operação em cada linguagem,
sem FMA e na mesma ordem de somas, para que o resultado saia **bit a bit igual**. Saiu igual em todas: a
diferença é só de tempo. Melhor de 3 rodadas.

| Linguagem | Versão | ns por par de bolas | Vezes o Rust |
|---|---|---|---|
| C++ | g++ 15.2, `-O2` | 2,8 | 0,98 |
| Rust | rustc 1.99.1, release | 2,8 | 1,00 |
| C# | .NET 10.0.116 (console) | 4,4 | 1,57 |
| GDScript | Godot 4.8 | 180,8 | 112,5 |

O C++, o Rust e o C# rodaram 100 mil passos; o GDScript, 5 mil, comparado com o Rust nos mesmos 5 mil.

**O que isso quer dizer:**
- C++ e Rust empatam; o C# fica uns 60% mais lento, ainda na mesma ordem de grandeza.
- O GDScript é **mais de 100 vezes** mais lento nesse tipo de conta. Escrever a física do jogo em
  GDScript não é viável; na Godot ela tem de vir de código nativo (aqui, o núcleo Rust por GDExtension).
- Isso compara a linguagem, não a engine: nas engines a física é a mesma biblioteca Rust para todas.

**Como repetir:** `node benchmark/microteste/comparar.mjs` na raiz do repositório; o algoritmo está em
`benchmark/microteste/ALGORITMO.md` e a saída cai em `benchmark/microteste/saida/` (fora do git).
Relatórios: `docs-mentor/rascunhos/analises/relatorios/2026-12-13--e11-f1-base-nativa.md` e
`2026-12-13--e11-f2a-godot-base.md`.

## 2. O mesmo sorteio no celular e no computador

**Onde:** desktop Linux (x86_64) e Samsung M35 (ARM, Android 16), Godot 4.8 com o núcleo Rust,
13/12/2026.

A semente 1 terminou com o mesmo digest (`34fd7be2d5a90bd0`) e os mesmos números nos dois processadores.
A física do sorteio é determinística entre arquiteturas, condição para o sorteio verificável.
