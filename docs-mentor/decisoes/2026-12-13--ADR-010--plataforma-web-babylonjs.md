# Decisão — ADR-010 · Plataforma web: Babylon.js

**Estado:** aceita pelo mantenedor em 13/12/2026.

## Contexto e restrições

**O que se decide:** o E6 (produto web) e o E7 (estúdio em primeira pessoa) precisam de uma plataforma
só. Escolhida tarde, ela obrigaria a construir tudo duas vezes.

**Como se comparou:** o E2 mediu três candidatos (TASK-SPIKE-003 a 009) nas mesmas condições:
- a mesma cena (`cena.json` e os glb);
- o mesmo núcleo de física em wasm num Web Worker (digest `34fd7be2d5a90bd0`);
- o mesmo roteiro e os mesmos perfis.

**Critérios:** o celular (Galaxy M35) é decisivo: pelo menos 30 FPS no plano aberto e o primeiro quadro em
até 10 s (Revisão 3). Entre os que passam, desempata a beleza julgada pelo mantenedor.

A tabela está em `docs-mentor/rascunhos/analises/relatorios/2026-12-13--e2-f4-comparacao-e-decisao.md`.

## Alternativas

1. **Bevy web 0.20:**
   - **a favor:** é Rust, a mesma linguagem do núcleo e do app;
   - **contra:** não passa no celular. Mesmo no perfil mínimo faz 8,6 FPS pelo WebGL2 e 6 pelo WebGPU,
     baixa 6,0 a 6,7 MB e cada iteração leva minutos de compilação.
2. **Three.js r187:**
   - **a favor:** passa no celular com folga (59–60 FPS no mínimo sem estúdio) e tem o maior
     ecossistema;
   - **contra:** no desktop cai de 116 para 76 FPS ao longo das rodadas, o primeiro quadro no Firefox
     leva de 5,9 a 10,7 s, não tem caminho nativo oficial, e o mantenedor julgou a imagem dele menos
     limpa.
3. **Babylon.js 9.39:**
   - **a favor:** passa no celular (54–58 FPS no mínimo sem estúdio), fica no teto de 120 Hz no desktop,
     estável entre as rodadas, e baixa cerca de 1,6 MB. É uma engine completa (GUI, inspetor, pós
     pronto) e tem o Babylon Native;
   - **contra:** no WebGPU aceita no máximo 8 luzes por material e não tem neblina volumétrica nem SMAA
     prontos.

## Decisão

**Opção 3: Babylon.js é a plataforma do produto web (E6) e do estúdio (E7).** Veredito de beleza do
mantenedor em 13/12/2026, com o painel de efeitos.

## Consequências

- **Na web, a interface e o visual saem do Bevy:**
  - o sandbox e o estúdio da web são escritos em JavaScript;
  - o app desktop em Bevy continua como laboratório da física e do visual de referência.
- **O nativo é outro épico:** Godot primeiro, depois Unity, e Unreal por último, combinado em
  13/12/2026. Esta ADR não decide o nativo.
- **Contratos que a web herda do E2:**
  - a cena (`cena.json` v1);
  - o quadro da física (o contrato do Worker, F1);
  - a bola desenhada pelo shader (`bola.json` e `bola.wgsl`).
  
  Esses contratos continuam neutros de engine.
- **O que fica difícil de reverter:** o código de cena, materiais e pós do E6. A física e os contratos não
  dependem do Babylon.
- **Riscos que seguem para o E6:**
  - medir em mais de um celular;
  - o primeiro quadro no Firefox (5,0–5,8 s);
  - o limite de luzes por material no WebGPU, que pesa nas luzes de show.

## Diretrizes operacionais

```json mentor:diretrizes
[
  {
    "id": "DIR-ADR-010-01",
    "adr": "2026-12-13--ADR-010--plataforma-web-babylonjs",
    "titulo": "Babylon.js é a engine 3D da web",
    "estado": "aceita",
    "regra": "O produto web (E6) e o estúdio (E7) desenham com Babylon.js (@babylonjs/core em módulos ES, empacotado pelo projeto). Nenhuma outra engine 3D entra na web sem nova ADR. A física roda no núcleo em wasm num Web Worker; o desenho só lê os quadros.",
    "alcance": "código web do E6 e do E7",
    "excecoes": ["laboratórios de spike em .mentor-saidas/"],
    "substitui": []
  },
  {
    "id": "DIR-ADR-010-02",
    "adr": "2026-12-13--ADR-010--plataforma-web-babylonjs",
    "titulo": "Perfis gráficos da web",
    "estado": "aceita",
    "regra": "No celular, o padrão é o perfil mínimo (web/comum/minimo.js do E2). No desktop, o padrão não liga efeitos que embaçam a imagem (neblina, bloom forte, profundidade de campo); o completo liga o máximo da engine. O ajuste fino é um painel com uma chave por efeito e o FPS ao vivo.",
    "alcance": "código web do E6 e do E7",
    "excecoes": [],
    "substitui": []
  }
]
```
