# TASK-RF-037 · Corrigir z-fighting de malhas 3D do globo no Blender (motor frontal e teto interno da mesa)

## Plano Tecnico Integral (Portao 1)

1. **Auditoria geometrica exata no Blender (`globo3-catraca-completo-editato-th-2.8.1-atual.blend`):**
   - `motor_externo`: identificadas 2 tampas circulares internas redundantes (`r = 0,047 m`, 46 faces cada) exatamente coplanares com os flanges externos (`r = 0,053 m`) em `y = +0,3300 m` (frente) e `y = +0,5500 m` (tras), alem de faces inferiores ocultas em `z = 0,6930 m` encostadas no tampo da `mesa`.
   - `pedestal` x `mesa`: `pedestal` tinha tampa superior (`z = 0,6780 m`, 3 faces) exatamente coplanar com a face inferior da `mesa` (`z = 0,6780 m`), ambos com `use_backface_culling = False`, alem de divisorias internas de extrusao em `y = 0,450 / 0,451 m` e fundo do `pedestal` sobressaindo 10 mm atras da `mesa` (`y = 0,699 m`).
   - `coletor-zig-zag-caixa`: vertices superiores em `z = 0,6930 m` coplanares com o tampo superior da `mesa`.
2. **Saneamento deterministico em `ferramentas/blender/preparar_globo_th.py`:**
   - Adicionar `sanear_malhas_zfighting()` usando `bmesh` antes de `auditar_geometria()` para remover as tampas internas redundantes e faces inferiores ocultas do `motor_externo` (`104` faces), alinhar o fundo traseiro do `pedestal` sob a `mesa` (`y = 0,685 m`) removendo tampa superior coplanar e divisoria interna (`5` faces), remover divisoria interna e recalcular normais da `mesa` (`2` faces) e recuar 1 mm os vertices superiores do `coletor-zig-zag-caixa` (`48` vertices).
   - Adicionar assercoes anti-z-fighting em `auditar_geometria()` garantindo tampa unica no `motor_externo` e zero faces do `pedestal` em `z = 0,678 m`.
3. **Reexportacao e validacao visual:**
   - Reexportar `assets/sorteio/globo_stresa_th.glb`, validar visualmente em renders macro EEVEE (tampa frontal do motor, teto interno da mesa e vista traseira) e em captura Bevy `--release`.

## Decisoes tomadas

- Corrigir proceduralmente no exportador `ferramentas/blender/preparar_globo_th.py` preservando os `.blend` originais do usuario intactos como backup e garantindo que toda futura reexportacao do `.glb` ja saia saneada e auditada.

## O que nao foi feito, e por que

- Nao foi modificado nenhum arquivo `.blend` local do usuario (preservado como backup) nem codigo de fisica em `src/physics/`.

## Testes de descoberta

- Assercoes automatizadas adicionadas em `ferramentas/blender/preparar_globo_th.py > auditar_geometria()` impedindo regressao de tampas duplicadas no `motor_externo` e plano coplanar `pedestal`/`mesa` em `z = 0,678 m`.

## Aprendizados

- Quando dois objetos compartilham o mesmo plano exato (`z = 0,6780 m`) e os materiais do `.blend` tem `use_backface_culling = False` (`doubleSided: true` no glTF), ate faces voltadas em sentidos opostos (`+Z` e `-Z`) causam z-fighting severo ao olhar por dentro ou por baixo da peca.
- Em `motor_externo`, `remove_doubles` sozinho nao elimina z-fighting de discos coplanares de raios diferentes (`r = 0,047 m` dentro de `r = 0,053 m`); e preciso identificar a ilha coplanar interna por raio/plano e remove-la.

## Roteiro Sugerido de Validacao Manual (Usuario)

1. Execute `cargo run --release -- --sorteio`, aproxime a camera da tampa circular frontal do motor (abaixo do globo) e orbite ao redor: a tampa deve permanecer uniforme, sem triangulos piscando.
2. Abaixe/aproxime a camera na parte superior interna da mesa/pedestal e gire: o teto interno da mesa deve aparecer limpo e estavel, sem ruido de sobreposicao.

## Desfecho e Validacao Real

- **Exportacao Blender (`preparar_globo_th.py`):**
  - `motor_externo`: `104` faces coplanares/ocultas removidas.
  - `pedestal`: `5` faces coplanares/internas removidas e fundo alinhado sob a mesa (`y = 0,685 m`).
  - `mesa`: `2` faces internas removidas e normais recalculadas.
  - `coletor-zig-zag-caixa`: `48` vertices superiores recuados 1 mm sob o tampo (`z = 0,6920 m`).
  - `auditar_geometria()`: `43 objetos, 114592 faces | agitador folga minima = +5,49 mm | Anti-z-fighting OK`.
- **Inspecao visual:** renders macro EEVEE na tampa frontal do motor (`zfight-v1-motor-frente.png`), teto interno da mesa (`zfight-v1-mesa-teto-interno.png`) e vista traseira (`zfight-v1-mesa-traseira.png`), alem da captura Bevy `--release` (`zfight-v1-bevy-release.png`), todos limpos e sem z-fighting.
- **Integridade da fisica:** `git diff --stat src/physics/` vazio.
- **Gates formais:** verificados via `node mentor.mjs task gates TASK-RF-037` e `node mentor.mjs verificar`.

```json mentor:memoria
{
  "resultado": "Z-fighting eliminado na tampa frontal/traseira do motor_externo (104 faces coplanares/ocultas) e no encontro mesa/pedestal/coletor via saneamento deterministico e auditoria em preparar_globo_th.py, reexportando assets/sorteio/globo_stresa_th.glb sem alterar .blend ou src/physics/.",
  "aprendizados": [
    "Materiais com use_backface_culling = False (doubleSided no glTF) fazem faces coplanares de normais opostas (+Z e -Z) brigarem no Z-buffer quando vistas por dentro da peca.",
    "Tampas circulares coplanares de raios distintos (r=0,047 m vs r=0,053 m) nao sao removidas por remove_doubles e exigem remocao da ilha interna redundante."
  ],
  "limites_conhecidos": [
    "Os arquivos .blend originais locais foram preservados intactos como backup; toda correcao vive de forma reproduzivel em ferramentas/blender/preparar_globo_th.py."
  ]
}
```
