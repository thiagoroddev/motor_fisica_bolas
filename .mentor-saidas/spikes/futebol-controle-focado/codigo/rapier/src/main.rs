use bevy::prelude::*;
use bevy_rapier3d::prelude::*;
#[path = "../../controle_comum.rs"]
mod comum;
use comum::*;

fn main() {
    let (mut app, diagnostico) = preparar_app(env!("CARGO_PKG_NAME"));
    app.add_plugins(RapierPhysicsPlugin::<NoUserData>::default().in_schedule(FixedUpdate))
        .insert_resource(TimestepMode::Fixed {
            dt: 1.0 / HZ as f32,
            substeps: 4,
        })
        .add_systems(Startup, montar_rig)
        .add_systems(PreUpdate, reiniciar_corpos.after(comum::controles_de_teste))
        .add_systems(FixedUpdate, atuar_juntas.before(PhysicsSet::SyncBackend))
        .add_systems(FixedUpdate, contato_bola.after(PhysicsSet::Writeback));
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
        match comum::iniciar_telemetria_desempenho(&mut app, "rapier", "0.37.0", 4) {
            Ok(caminho) => println!("[PERF_TELEMETRY] arquivo={}", caminho.display()),
            Err(erro) => eprintln!("[PERF_TELEMETRY] não foi possível criar o log: {erro}"),
        }
        app.run();
    }
}
fn colisor(forma: Forma) -> Collider {
    match forma {
        Forma::Caixa(t) => Collider::cuboid(t.x * 0.5, t.y * 0.5, t.z * 0.5),
        Forma::Capsula { raio, trecho } => Collider::capsule_y(trecho * 0.5, raio),
        Forma::Esfera(r) => Collider::ball(r),
    }
}
fn montar_rig(mut commands: Commands) {
    commands.spawn((
        RigidBody::Fixed,
        Collider::cuboid(4.0, 0.05, 2.5),
        CollisionGroups::new(Group::GROUP_2, Group::GROUP_1),
        Transform::from_xyz(0.0, -0.05, 0.0),
    ));
    let pelve = montar_referencia(&mut commands);
    commands.entity(pelve).insert(RigidBody::Fixed);
    let [coxa, canela, pe] = segmentos_direitos().map(|(peca, posicao, massa)| {
        let pose = Transform::from_translation(posicao);
        commands
            .spawn((
                RigidBody::Dynamic,
                colisor(peca.forma),
                ColliderMassProperties::Mass(massa),
                CollisionGroups::new(Group::GROUP_1, Group::GROUP_2),
                Sleeping::disabled(),
                Velocity::zero(),
                ExternalForce::default(),
                Damping {
                    linear_damping: 0.0,
                    angular_damping: 0.12,
                },
                pose,
                PoseInicial(pose),
                peca,
            ))
            .id()
    });
    commands.entity(pe).insert(PeDireito);
    commands.entity(coxa).insert(ImpulseJoint::new(
        pelve,
        SphericalJointBuilder::new()
            .local_anchor1(Vec3::new(0.0, 0.0, DIREITA_Z))
            .local_anchor2(Vec3::Y * COXA * 0.5)
            .contacts_enabled(false)
            .limits(JointAxis::AngX, [-0.65, 0.05])
            .limits(JointAxis::AngY, [-0.05, 0.05])
            .limits(JointAxis::AngZ, [-1.05, 1.10]),
    ));
    commands.entity(canela).insert(ImpulseJoint::new(
        coxa,
        RevoluteJointBuilder::new(Vec3::Z)
            .local_anchor1(Vec3::NEG_Y * COXA * 0.5)
            .local_anchor2(Vec3::Y * CANELA * 0.5)
            .contacts_enabled(false)
            .limits([-2.40, 0.02]),
    ));
    commands.entity(pe).insert(ImpulseJoint::new(
        canela,
        SphericalJointBuilder::new()
            .local_anchor1(Vec3::NEG_Y * CANELA * 0.5)
            .local_anchor2(Vec3::new(-0.10, TAMANHO_PE.y * 0.5, 0.0))
            .contacts_enabled(false)
            .limits(JointAxis::AngX, [-0.70, 0.70])
            .limits(JointAxis::AngY, [-0.70, 0.70])
            .limits(JointAxis::AngZ, [-0.70, 0.70]),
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
    corpos: Query<(&Transform, &Velocity)>,
    mut forcas: Query<&mut ExternalForce>,
) {
    let ids = [rig.coxa, rig.canela, rig.pe];
    let Ok(dados) = corpos.get_many(ids) else {
        return;
    };
    let torques = torques_da_perna(
        &teclas,
        dados.map(|(r, _)| r.rotation),
        dados.map(|(_, w)| w.angular),
    );
    for (id, torque) in ids.into_iter().zip(torques) {
        if let Ok(mut forca) = forcas.get_mut(id) {
            forca.torque = torque;
        }
    }
}
fn reiniciar_corpos(
    mut controle: ResMut<ControleTeste>,
    mut corpos: Query<(&PoseInicial, &mut Transform, &mut Velocity)>,
) {
    if !controle.reiniciar {
        return;
    }
    for (inicial, mut transform, mut velocidade) in &mut corpos {
        *transform = inicial.0;
        *velocidade = Velocity::zero();
    }
    controle.reiniciar = false;
}
fn contato_bola(
    tempo: Res<Time<Fixed>>,
    mut bola: ResMut<SimulacaoBola>,
    mut pes: Query<(&Transform, &mut Velocity), With<PeDireito>>,
) {
    let Ok((pose, mut velocidade)) = pes.single_mut() else {
        return;
    };
    let (impulso, torque) = passo_bola(
        &mut bola,
        *pose,
        velocidade.linear,
        velocidade.angular,
        tempo.delta_secs_f64(),
    );
    velocidade.linear += impulso / MASSA_PE;
    velocidade.angular += variacao_angular_pe(pose.rotation, torque);
}
