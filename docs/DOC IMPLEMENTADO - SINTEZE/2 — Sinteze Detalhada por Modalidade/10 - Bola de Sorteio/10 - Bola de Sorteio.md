# 10 - Bola de Sorteio

Síntese canônica da bola de sorteio implementada no motor como `CANONICAL_LOTTERY_DRAW` (`TASK-RF-025`, F2 do épico `TASK-RF-023`). A pesquisa completa, com as fontes de cada número, está no dossiê `docs/Pesquisas/pesquisas-estruturadas/pesquisa-bolas/bola-de-sorteio/` (`TASK-RF-024`). Este arquivo resume e aponta para lá; não copia as tabelas.

## 1. Que bola é

Esfera maciça de borracha natural, como as 60 bolas do globo da Mega-Sena. Não há federação nem norma de desempenho para bola de sorteio, então os valores dinâmicos são **hipóteses ancoradas** em borrachas e bolas comparáveis. Os alvos da suíte headless são **sintetizados**, não normativos.

## 2. Envelope declarado

| Grandeza | Valor | Situação | Onde no dossiê |
|---|---|---|---|
| Massa | 66 g | declarado pela Caixa | arquivo 1, §1 |
| Diâmetro | 50 mm | declarado pela Caixa | arquivo 1, §1 |
| Densidade | 1,008 g/cm³ | derivado; indica composto pouco carregado | arquivo 1, §1 e §6 |
| Material | borracha natural maciça | fabricantes (Ryo-Catteau, Pierce-Roberts) | arquivo 1, §2 e §3 |
| Tolerância de massa no conjunto | ±1 g (procedimentos de loteria); ±0,6 g e ±0,25 g (fabricantes) | normativo e fabricante | arquivo 1, §3 e §4 |
| Numeração | 60 bolas, de 01 a 60; número impresso 12 vezes em cada bola, em tinta preta | declarado pela Caixa; fabricante, via fonte secundária | arquivo 1 |
| Cores | 10 cores pelo algarismo final, 6 bolas por cor. No dossiê, os finais 2, 3 e 4 estavam sem cor confirmada; a ficha do globo (§6.4) traz a tabela completa, citando a regra da Caixa, ainda não conferida na fonte | imprensa (dossiê); Caixa, pela ficha do mantenedor | arquivo 1; ficha do globo, §6.4 |

## 3. Comportamento dinâmico (resumo)

- **Restituição:**
  - 0,85 em baixa velocidade, pela resiliência de borracha natural; a bola de lacrosse, maciça, mede 0,82 constante de 0,8 a 3,6 m/s;
  - 0,80 na queda de 2 m;
  - 0,65 a 27 m/s, meio da faixa normativa da lacrosse.

  Tabela completa: arquivo 3, §2.
- **Rigidez:** Hertz com dureza hipotética de 55 Shore A (50 a 60). Na mesma dureza, o módulo varia até 1,6 vez entre as relações publicadas (arquivo 2, §2).
- **Atrito:** sem medição de borracha natural contra acrílico ou contra outra bola. A base de 1,00 e 0,85 é borracha contra borracha, do lado baixo do que se mede em vidro liso (arquivo 2, §3).
- **Rolamento e giro:** derivados da teoria (arquivo 2, §5).
- **Ar:** esfera lisa subcrítica; o arrasto quase não pesa dentro de um globo (arquivo 2, §6).

## 4. Onde a bola é usada

No globo Stresa da Ryo-Catteau, o mesmo desenho das máquinas da Caixa: `docs/Pesquisas/pesquisas-estruturadas/pesquisa-modos/Sorteio/01 - Globo Stresa, mistura e captura.md` (`TASK-RF-026`). No globo, os impactos ficam quase todos abaixo de 3,6 m/s, a parte da tabela de restituição que mais pesa.

Na mesma pasta do modo Sorteio:
- **Ficha do globo** (`03 - Ficha do globo para o modelo 3D funcional.md`): objetivo do modo e o que a bola faz no sorteio. Inclui o estado de cada bola (reservatório, câmara, captura, suporte, canaleta, bandeja), as cores e as 12 marcações.
- **Fotos de referência** (`fotos/`).

No código, a bola está no modo `--sorteio`: a F6a (`TASK-RF-029`) faz as 60 bolas misturarem no globo, e a F6b (`TASK-RF-031`, planejada) cuida dos tubos, da captura e da numeração.

## 5. Limites conhecidos

- Os valores dinâmicos não vêm de ensaio da bola real. Um ensaio caseiro (queda filmada, plano inclinado) está recomendado antes da calibração do contato (F5).
- O contato entre bolas (F4, `TASK-RF-027`) e com a parede e as peças do globo (F6a, `TASK-RF-029`) já existe. A calibração desses pares contra vídeo é da F5 (`TASK-RF-028`).

Os valores exatos no código e as fórmulas estão em `Ficha técnica e auditoria no código - Bola de Sorteio.md`; o registro da entrega está em `Alteraçoes feitas.md`.
