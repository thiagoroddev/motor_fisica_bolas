# port-oop-to-bevy-ecs

Papel no projeto: Padrões de portabilidade de OOP (Unity/Godot) para ECS data-oriented em Rust · Versao: 1.0

## Decidido

- Separe completamente dados (componentes POD) de comportamento (sistemas puros)
- Substitua referências diretas de ponteiros/atores por identificadores `Entity`
- Isole o estado global de jogo em `Resource` do Bevy em vez de singletons
- Use eventos (`EventWriter`, `EventReader`) e triggers para comunicação inter-entidades
- Reutilize bundles de componentes para composição limpa sem árvores de herança

## Por quê

- Elimina conflitos de borrow checker em Rust e permite paralelização nativa multithread do scheduler ECS.

## Não usamos

- Estruturas de classes monolíticas estilo `MonoBehaviour` ou `Actor`.
- Referências mutáveis cruzadas ou ponteiros crus `*mut T` em componentes.

## Exemplo curto

```rust
#[derive(Component)]
struct BallKinematics { pos: DVec3, vel: DVec3 }

fn physics_step_system(mut query: Query<(&mut BallKinematics, &BallProfile)>) { ... }
```

## Revisar quando

- Se houver adoção de novos paradigmas de agendamento ou observers assíncronos no Bevy.
