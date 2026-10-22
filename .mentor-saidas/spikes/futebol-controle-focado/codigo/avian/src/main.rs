use avian3d::prelude::*;
use bevy::prelude::*;
#[path = "../../controle_comum.rs"]
mod comum;
use comum::*;

fn main() {
    let (mut app, diagnostico) = preparar_app(env!("CARGO_PKG_NAME"));
    app.add_plugins(PhysicsPlugins::new(FixedUpdate))
        .insert_resource(Gravity(Vec3::new(0.0, -9.81, 0.0)))
        .insert_resource(SubstepCount(8))
        .add_systems(Startup, montar_rig)
        .add_systems(PreUpdate, reiniciar_corpos.after(comum::controles_de_teste))
        .add_systems(
            FixedUpdate,
            atuar_juntas.before(PhysicsSystems::StepSimulation),
        )
        .add_systems(FixedUpdate, contato_bola.after(PhysicsSystems::Writeback));
    if diagnostico {
        executar_diagnostico(app);
    } else {
        app.add_systems(Startup, montar_visuais.after(montar_rig))
            .add_systems(Update, (atualizar_visuais, atualizar_hud))
            .add_systems(
                FixedUpdate,
                comum::iniciar_medicao_fisica.before(atuar_juntas),
            )
            .add_systems(
                FixedUpdate,
                comum::finalizar_medicao_fisica.after(contato_bola),
            )
            .add_systems(Update, comum::registrar_amostra_desempenho);
        match comum::iniciar_telemetria_desempenho(&mut app, "avian", "0.8.0", 8) {
            Ok(caminho) => println!("[PERF_TELEMETRY] arquivo={}", caminho.display()),
            Err(erro) => eprintln!("[PERF_TELEMETRY] não foi possível criar o log: {erro}"),
        }
        app.run();
    }
}
fn colisor(forma: Forma) -> Collider {
    match forma {
        Forma::Caixa(t) => Collider::cuboid(t.x, t.y, t.z),
        Forma::Capsula { raio, trecho } => Collider::capsule(raio, trecho),
        Forma::Esfera(r) => Collider::sphere(r),
    }
}
fn montar_rig(mut commands: Commands) {
    commands.spawn((
        RigidBody::Static,
        Collider::cuboid(8.0, 0.10, 5.0),
        CollisionLayers::new(2u32, 1u32),
        Transform::from_xyz(0.0, -0.05, 0.0),
    ));
    let pelve = montar_referencia(&mut commands);
    commands.entity(pelve).insert(RigidBody::Static);
    let [coxa, canela, pe] = segmentos_direitos().map(|(peca, posicao, massa)| {
        let pose = Transform::from_translation(posicao);
        commands
            .spawn((
                RigidBody::Dynamic,
                colisor(peca.forma),
                Mass(massa),
                CollisionLayers::new(1u32, 2u32),
                SleepingDisabled,
                LinearVelocity::ZERO,
                AngularVelocity::ZERO,
                AngularDamping(0.12),
                ConstantTorque(Vec3::ZERO),
                pose,
                PoseInicial(pose),
                peca,
            ))
            .id()
    });
    commands.entity(pe).insert(PeDireito);
    commands.spawn((
        SphericalJoint::new(pelve, coxa)
            .with_local_anchor1(Vec3::new(0.0, 0.0, DIREITA_Z))
            .with_local_anchor2(Vec3::Y * COXA * 0.5)
            .with_twist_axis(Vec3::Y)
            // O limite estreito de twist desta API restringiu o recuo no diagnóstico.
            // Mantemos o limite de balanço e a rigidez passiva no eixo de torção.
            .with_swing_limits(0.0, 1.10),
        JointCollisionDisabled,
    ));
    commands.spawn((
        RevoluteJoint::new(coxa, canela)
            .with_hinge_axis(Vec3::Z)
            .with_local_anchor1(Vec3::NEG_Y * COXA * 0.5)
            .with_local_anchor2(Vec3::Y * CANELA * 0.5)
            .with_angle_limits(-2.40, 0.02),
        JointCollisionDisabled,
    ));
    commands.spawn((
        SphericalJoint::new(canela, pe)
            .with_local_anchor1(Vec3::NEG_Y * CANELA * 0.5)
            .with_local_anchor2(Vec3::new(-0.10, TAMANHO_PE.y * 0.5, 0.0))
            .with_swing_limits(0.0, 0.70),
        JointCollisionDisabled,
    ));
    commands.insert_resource(Rig {
        pelve,
        coxa,
        canela,
        pe,
    });
}
fn atuar_juntas(
    teclas: Res<ButtonInput<KeyCode>>,
    rig: Res<Rig>,
    corpos: Query<(&Rotation, &AngularVelocity)>,
    mut forcas: Query<&mut ConstantTorque>,
) {
    let ids = [rig.coxa, rig.canela, rig.pe];
    let Ok(dados) = corpos.get_many(ids) else {
        return;
    };
    let torques = torques_da_perna(&teclas, dados.map(|(r, _)| r.0), dados.map(|(_, w)| w.0));
    for (id, torque) in ids.into_iter().zip(torques) {
        if let Ok(mut forca) = forcas.get_mut(id) {
            forca.0 = torque;
        }
    }
}
fn reiniciar_corpos(
    mut controle: ResMut<ControleTeste>,
    mut corpos: Query<(
        &PoseInicial,
        &mut Transform,
        &mut Position,
        &mut Rotation,
        &mut LinearVelocity,
        &mut AngularVelocity,
    )>,
) {
    if !controle.reiniciar {
        return;
    }
    for (inicial, mut transform, mut posicao, mut rotacao, mut linear, mut angular) in &mut corpos {
        *transform = inicial.0;
        posicao.0 = inicial.0.translation;
        rotacao.0 = inicial.0.rotation;
        linear.0 = Vec3::ZERO;
        angular.0 = Vec3::ZERO;
    }
    controle.reiniciar = false;
}
fn contato_bola(
    tempo: Res<Time<Fixed>>,
    mut bola: ResMut<SimulacaoBola>,
    mut pes: Query<(&Transform, &mut LinearVelocity, &mut AngularVelocity), With<PeDireito>>,
) {
    let Ok((pose, mut linear, mut angular)) = pes.single_mut() else {
        return;
    };
    let (impulso, torque) = passo_bola(
        &mut bola,
        *pose,
        linear.0,
        angular.0,
        tempo.delta_secs_f64(),
    );
    linear.0 += impulso / MASSA_PE;
    angular.0 += variacao_angular_pe(pose.rotation, torque);
}
