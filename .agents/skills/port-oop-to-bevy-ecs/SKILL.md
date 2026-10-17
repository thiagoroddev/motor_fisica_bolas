---
name: port-oop-to-bevy-ecs
description: >-
  Port legacy game mechanics and OOP code (Unity C#, Unreal C++, Godot GDScript/C#, Python)
  into idiomatic, high-performance Data-Oriented Bevy ECS in Rust without borrow checker conflicts.
---

# Porting Legacy OOP Game Code to Bevy ECS

Esta habilidade fornece instruções, padrões determinísticos de transformação e regras para converter mecânicas de jogos de arquiteturas orientadas a objetos (OOP de Unity C#, Unreal C++, Godot C#/GDScript) para o modelo orientado a dados (**Bevy ECS em Rust**), eliminando conflitos de *borrow checker*, vazamentos de memória e anti-padrões.

---

## 1. Mudança de Paradigma: OOP vs. Bevy ECS

| Padrão Legado / OOP (Unity/Unreal/Godot) | Equivalente Idiomático no Bevy ECS (Rust) |
|---|---|
| **Classe Monolítica / Actor** (`class Player : Actor`) | **Entity + Component Bundle** (`Entity` com `Player`, `Health`, `Transform`) |
| **Árvore de Herança** (`Vehicle -> Car -> SportsCar`) | **Composição e Marker Components** (`struct Vehicle;`, `struct Car;`) |
| **Métodos `Update()` / `Tick()` dentro da classe** | **Sistemas Desacoplados** (`fn player_movement_system(query: Query<...>)`) |
| **Atributos membros privados** (`private float hp;`) | **Componentes Granulares POD** (`#[derive(Component)] struct Health(pub f32);`) |
| **Ponteiros/Referências a Objetos** (`Player* target;`) | **Identificadores de Entidade** (`#[derive(Component)] struct Target(pub Entity);`) |
| **Singletons / Global Managers** (`GameManager.Instance`) | **ECS Resources** (`#[derive(Resource)] struct GameConfig;`) |
| **Interfaces / Métodos Virtuais** (`IDamageable`) | **Eventos ou Trait Components** (`EventWriter<DamageEvent>` ou Observers) |
| **Callbacks / Sinais / Delegates** | **Bevy Events** (`EventWriter<T>`, `EventReader<T>`) ou Observers (`Trigger<T>`) |
| **Máquinas de Estado na classe** (`switch(state)`) | **Bevy States** (`#[derive(States)]` com `OnEnter`, `OnExit`, `run_if`) |

---

## 2. Metodologia de Portabilidade Passo a Passo

### Passo 1: Separar Dados de Comportamento
1. Remova todos os métodos da classe original.
2. Divida os atributos da classe em *Components* pequenos e de responsabilidade única (`#[derive(Component)]`).
3. Prefira structs planas (Plain Old Data / POD) para maximizar o uso do cache L1/L2 da CPU (*Struct of Arrays - SoA*).

### Passo 2: Traduzir Referências Diretas para IDs de Entidade (`Entity`)
* **Nunca** tente guardar referências Rust (`&T` ou `&mut T`) dentro de componentes para apontar para outras entidades.
* Guarde o identificador numérico `Entity`.
* Para hierarquias de transformação (ex.: membros, equipamentos, rodas presas ao chassi), use os componentes nativos `Parent` e `Children` do Bevy via `commands.entity(pai).add_child(filho)`.

### Passo 3: Converter Métodos de Instância em Sistemas Globais
1. Mapeie o loop `void Update()` para uma função solta: `fn nome_do_sistema(query: Query<...>)`.
2. Especifique o acesso mínimo necessário:
   * Leitura: `Query<(&Position, &Velocity)>`
   * Escrita: `Query<(&mut Position, &Velocity)>`
   * Filtros: `Query<&Transform, (With<Player>, Without<Enemy>)>`

### Passo 4: Comunicação Inter-Entidades via Eventos
* **Chamada Direta no OOP:** `targetActor->TakeDamage(amount);`
* **Padrão de Eventos no Bevy:**
  1. O sistema causador emite o evento:
     ```rust
     ev_writer.send(DamageEvent { target: enemy_entity, amount: 15.0 });
     ```
  2. O sistema de dano consome os eventos em lote:
     ```rust
     for ev in ev_reader.read() {
         if let Ok(mut health) = query.get_mut(ev.target) {
             health.current = (health.current - ev.amount).max(0.0);
         }
     }
     ```

---

## 3. Resolução de Conflitos do Borrow Checker

### Regra 1: Aliasing de Queries Sobrepostas
* **Problema:** `Query<(&mut Position, &Position)>` falha porque `Position` não pode ser emprestado de forma mutável e imutável ao mesmo tempo.
* **Solução:** `Query<&mut Position>` já fornece acesso de escrita e leitura simultâneos.

### Regra 2: Acesso Mutável a Múltiplas Entidades na Mesma Query
* **Problema:** Tentar chamar `query.get_mut(target)` dentro de um loop `query.iter_mut()` gera erro de empréstimo duplo.
* **Solução:** Use `Query::get_many_mut` para acesso disjunto seguro:
  ```rust
  // Acesso seguro e mutável a duas entidades distintas ao mesmo tempo:
  if let Ok([mut atacante, mut defensor]) = query.get_many_mut([entity_a, entity_b]) {
      // Processa o choque entre as duas entidades
  }
  ```

### Regra 3: Nunca Use `Arc<Mutex<T>>` Dentro de Componentes ECS
* Encapsular dados em mutexes anula o escalonador paralelo do Bevy e causa gargalos de sincronização de threads.
* Deixe o Bevy gerenciar o paralelismo automaticamente através das assinaturas dos sistemas.

---

## 4. Estruturação em Plugins

Organize as mecânicas migradas em `Plugin` modulares e independentes:

```rust
use bevy::prelude::*;

pub struct MecanicaMigradaPlugin;

impl Plugin for MecanicaMigradaPlugin {
    fn build(&self, app: &mut App) {
        app.add_event::<DamageEvent>()
           .init_resource::<GameConfig>()
           .add_systems(
               FixedUpdate,
               (
                   sistema_movimento,
                   sistema_colisao,
                   sistema_dano,
               ).chain() // Garante execução sequencial determinística
           );
    }
}
```

---

## 5. Diretrizes para IAs durante a Conversão de Código

1. **Nunca gere ponteiros estilo C ou herança de classes em Rust.**
2. **Decomponha cada classe em Components (dados puros), Systems (lógica pura), Events (mensagens) e Resources (estado global único).**
3. **Use a API mais recente do Bevy:** `delta_secs()`, `trigger_targets` (Observers), `get_many_mut` e `chain()`.
4. **Respeite o modelo de memória de Rust:** entidades são índices numéricos leves; o acesso a componentes sempre ocorre através de `Query`.
