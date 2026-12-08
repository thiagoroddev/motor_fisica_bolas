//! Carrinho RC no plano do piso: corpo rígido com modelo de bicicleta, em f64 e sem Bevy.
//!
//! Convenções (as mesmas do Bevy, Y para cima): `yaw = 0` aponta o carrinho para +X; yaw positivo
//! gira de +X para -Z, ou seja, para a esquerda do carrinho. Velocidades no referencial do corpo:
//! `forward_speed` ao longo do carrinho e `lateral_speed` para a esquerda. Direção positiva vira à
//! esquerda.
//!
//! Os parâmetros de `RC_CAR_1_10` são hipóteses iniciais para um carrinho de turismo 1:10 de
//! plástico, a calibrar pela sensação do mantenedor (TASK-RF-002).

use super::math::det;

const GRAVITY_M_S2: f64 = 9.81;
/// Abaixo desta velocidade longitudinal, o ângulo de deriva usa este piso no denominador para
/// não divergir com o carrinho parado (transição para o comportamento cinemático).
const LOW_SPEED_SLIP_FLOOR_M_S: f64 = 0.5;
/// Acima de |forward_speed| = este valor, `S` freia em vez de engatar a ré (e `W` na ré).
const DIRECTION_CHANGE_SPEED_M_S: f64 = 0.3;

#[derive(Debug, Clone, Copy)]
pub struct RcCarParams {
    pub name: &'static str,
    pub mass_kg: f64,
    pub length_m: f64,
    pub width_m: f64,
    pub height_m: f64,
    pub wheelbase_m: f64,
    pub track_m: f64,
    pub wheel_radius_m: f64,
    pub max_speed_m_s: f64,
    pub max_reverse_speed_m_s: f64,
    pub drive_force_n: f64,
    pub brake_force_n: f64,
    pub max_steer_rad: f64,
    pub steer_rate_rad_s: f64,
    /// Velocidade em que a direção máxima cai pela metade (direção sensível à velocidade).
    pub steer_speed_reference_m_s: f64,
    pub tire_mu: f64,
    /// Rigidez de deriva por eixo (N/rad), saturada em `tire_mu * carga do eixo`.
    pub cornering_stiffness_n_rad: f64,
    pub rolling_resistance_coeff: f64,
    /// Arrasto aerodinâmico: força = coef * v².
    pub aero_drag_coeff: f64,
    /// Fração da velocidade normal devolvida ao bater na parede.
    pub wall_restitution: f64,
    /// Fração da aderência traseira que sobra com o freio de mão.
    pub handbrake_rear_grip: f64,
    /// Quanto a peça montada à frente passa da carroceria (m); conta no choque com paredes e traves.
    pub front_overhang_m: f64,
}

pub const RC_CAR_1_10: RcCarParams = RcCarParams {
    name: "Carrinho RC 1:10 de plástico ABS",
    mass_kg: 1.5,
    length_m: 0.45,
    width_m: 0.20,
    height_m: 0.12,
    wheelbase_m: 0.26,
    track_m: 0.17,
    wheel_radius_m: 0.033,
    max_speed_m_s: 10.0,
    max_reverse_speed_m_s: 4.0,
    drive_force_n: 9.0,
    brake_force_n: 12.0,
    max_steer_rad: 0.45,
    steer_rate_rad_s: 3.0,
    steer_speed_reference_m_s: 8.0,
    tire_mu: 0.9,
    cornering_stiffness_n_rad: 55.0,
    rolling_resistance_coeff: 0.02,
    aero_drag_coeff: 0.0075,
    wall_restitution: 0.3,
    handbrake_rear_grip: 0.4,
    front_overhang_m: 0.0,
};

impl RcCarParams {
    /// Momento de inércia em torno do eixo vertical, como caixa uniforme.
    pub fn yaw_inertia(&self) -> f64 {
        self.mass_kg * (self.length_m * self.length_m + self.width_m * self.width_m) / 12.0
    }

    fn axle_load_n(&self) -> f64 {
        // Centro de massa no meio do entre-eixos: metade do peso em cada eixo.
        0.5 * self.mass_kg * GRAVITY_M_S2
    }

    /// Direção máxima efetiva na velocidade atual.
    pub fn steer_limit_at(&self, forward_speed: f64) -> f64 {
        let s = forward_speed / self.steer_speed_reference_m_s;
        self.max_steer_rad / (1.0 + s * s)
    }
}

/// Entrada do motorista: `throttle` e `steer` em [-1, 1]; steer positivo vira à esquerda.
#[derive(Debug, Clone, Copy, Default)]
pub struct RcCarInput {
    pub throttle: f64,
    pub steer: f64,
    pub handbrake: bool,
}

#[derive(Debug, Clone, Copy)]
pub struct RcCarState {
    pub x: f64,
    pub z: f64,
    pub yaw: f64,
    pub forward_speed: f64,
    pub lateral_speed: f64,
    pub yaw_rate: f64,
    pub steer_angle: f64,
    /// Ângulo acumulado de rotação das rodas, só para o visual.
    pub wheel_angle: f64,
    /// Estado no início do passo fixo, para interpolação visual.
    pub prev_x: f64,
    pub prev_z: f64,
    pub prev_yaw: f64,
}

impl RcCarState {
    pub fn at(x: f64, z: f64, yaw: f64) -> Self {
        Self {
            x,
            z,
            yaw,
            forward_speed: 0.0,
            lateral_speed: 0.0,
            yaw_rate: 0.0,
            steer_angle: 0.0,
            wheel_angle: 0.0,
            prev_x: x,
            prev_z: z,
            prev_yaw: yaw,
        }
    }

    pub fn save_previous_step(&mut self) {
        self.prev_x = self.x;
        self.prev_z = self.z;
        self.prev_yaw = self.yaw;
    }

    /// Vetor para a frente do carrinho no plano (x, z).
    pub fn forward(&self) -> (f64, f64) {
        (det::cos(self.yaw), -det::sin(self.yaw))
    }

    /// Vetor para a esquerda do carrinho no plano (x, z).
    pub fn left(&self) -> (f64, f64) {
        (-det::sin(self.yaw), -det::cos(self.yaw))
    }

    pub fn world_velocity(&self) -> (f64, f64) {
        let (fx, fz) = self.forward();
        let (lx, lz) = self.left();
        (
            fx * self.forward_speed + lx * self.lateral_speed,
            fz * self.forward_speed + lz * self.lateral_speed,
        )
    }

    pub fn speed(&self) -> f64 {
        det::hypot(self.forward_speed, self.lateral_speed)
    }

    pub fn set_world_velocity(&mut self, vx: f64, vz: f64) {
        let (fx, fz) = self.forward();
        let (lx, lz) = self.left();
        self.forward_speed = vx * fx + vz * fz;
        self.lateral_speed = vx * lx + vz * lz;
    }

    /// Cantos da carroceria no plano (x, z).
    pub fn corners(&self, params: &RcCarParams) -> [(f64, f64); 4] {
        let (fx, fz) = self.forward();
        let (lx, lz) = self.left();
        let (hl, hw) = (params.length_m * 0.5, params.width_m * 0.5);
        let front = hl + params.front_overhang_m;
        [(front, hw), (front, -hw), (-hl, hw), (-hl, -hw)]
            .map(|(a, b)| (self.x + fx * a + lx * b, self.z + fz * a + lz * b))
    }
}

/// Obstáculo redondo fixo no piso, como a trave vista de cima.
#[derive(Debug, Clone, Copy)]
pub struct RoundObstacle {
    pub x: f64,
    pub z: f64,
    pub radius: f64,
}

/// Paredes da arena: retângulo centrado na origem.
#[derive(Debug, Clone, Copy)]
pub struct ArenaBounds {
    pub half_x: f64,
    pub half_z: f64,
}

/// Força lateral de um pneu linear saturado, dada a velocidade no referencial da roda.
fn tire_lateral_force(wheel_longitudinal: f64, wheel_lateral: f64, stiffness: f64, limit: f64) -> f64 {
    let slip = det::atan2(wheel_lateral, wheel_longitudinal.abs().max(LOW_SPEED_SLIP_FLOOR_M_S));
    (-stiffness * slip).clamp(-limit, limit)
}

/// Força longitudinal do motor (positiva para a frente), sem as resistências.
fn drive_force(params: &RcCarParams, throttle: f64, forward_speed: f64) -> f64 {
    if throttle > 0.0 && forward_speed > -DIRECTION_CHANGE_SPEED_M_S {
        throttle * params.drive_force_n * (1.0 - forward_speed / params.max_speed_m_s).max(0.0)
    } else if throttle < 0.0 && forward_speed < DIRECTION_CHANGE_SPEED_M_S {
        let reverse_speed = -forward_speed;
        throttle * params.drive_force_n * 0.6 * (1.0 - reverse_speed / params.max_reverse_speed_m_s).max(0.0)
    } else {
        0.0
    }
}

/// Módulo das forças que só freiam (freio, rolamento e ar); aplicadas sem inverter o movimento.
fn resistive_force_magnitude(params: &RcCarParams, input: &RcCarInput, forward_speed: f64) -> f64 {
    let opposing_throttle = (input.throttle > 0.0 && forward_speed < -DIRECTION_CHANGE_SPEED_M_S)
        || (input.throttle < 0.0 && forward_speed > DIRECTION_CHANGE_SPEED_M_S);
    let brake = if input.handbrake {
        params.brake_force_n
    } else if opposing_throttle {
        params.brake_force_n * input.throttle.abs()
    } else {
        0.0
    };
    let rolling = params.rolling_resistance_coeff * params.mass_kg * GRAVITY_M_S2;
    brake + rolling + params.aero_drag_coeff * forward_speed * forward_speed
}

/// Avança o carrinho um passo `dt` e resolve o choque com as paredes da arena.
pub fn step_rc_car(
    params: &RcCarParams,
    state: &mut RcCarState,
    input: &RcCarInput,
    bounds: &ArenaBounds,
    dt: f64,
) {
    if !(dt.is_finite() && dt > 0.0) {
        return;
    }
    let throttle = input.throttle.clamp(-1.0, 1.0);
    let steer_input = input.steer.clamp(-1.0, 1.0);

    // Direção com velocidade limitada de giro, como um servo.
    let steer_target = steer_input * params.steer_limit_at(state.forward_speed);
    let max_step = params.steer_rate_rad_s * dt;
    state.steer_angle += (steer_target - state.steer_angle).clamp(-max_step, max_step);

    // Pneus: velocidade de cada eixo no referencial da própria roda.
    let half_wheelbase = params.wheelbase_m * 0.5;
    let (u, v, r, delta) = (state.forward_speed, state.lateral_speed, state.yaw_rate, state.steer_angle);
    let axle_limit = params.tire_mu * params.axle_load_n();
    let front_lateral_velocity = v + half_wheelbase * r;
    let front_wheel_long = u * det::cos(delta) + front_lateral_velocity * det::sin(delta);
    let front_wheel_lat = -u * det::sin(delta) + front_lateral_velocity * det::cos(delta);
    let front_force = tire_lateral_force(
        front_wheel_long,
        front_wheel_lat,
        params.cornering_stiffness_n_rad,
        axle_limit,
    );
    let rear_grip = if input.handbrake { params.handbrake_rear_grip } else { 1.0 };
    let rear_force = tire_lateral_force(
        u,
        v - half_wheelbase * r,
        params.cornering_stiffness_n_rad * rear_grip,
        axle_limit * rear_grip,
    );

    // Forças no referencial do corpo (a força lateral da dianteira gira com a direção).
    let drive = drive_force(params, throttle, u).clamp(-axle_limit * 2.0, axle_limit * 2.0);
    let force_forward = drive - front_force * det::sin(delta);
    let force_left = front_force * det::cos(delta) + rear_force;
    let yaw_moment = half_wheelbase * front_force * det::cos(delta) - half_wheelbase * rear_force;

    // Equações no referencial girante do corpo, integração semi-implícita.
    let mass = params.mass_kg;
    state.yaw_rate += yaw_moment / params.yaw_inertia() * dt;
    state.forward_speed += (force_forward / mass + v * r) * dt;
    state.lateral_speed += (force_left / mass - u * r) * dt;

    // Resistências não invertem o sentido: no máximo param o carrinho.
    let resist = resistive_force_magnitude(params, input, state.forward_speed) / mass * dt;
    state.forward_speed = if state.forward_speed.abs() <= resist {
        0.0
    } else {
        state.forward_speed - resist * state.forward_speed.signum()
    };
    if state.speed() < 1e-4 && throttle == 0.0 {
        state.lateral_speed = 0.0;
        state.yaw_rate = 0.0;
    }

    let (vx, vz) = state.world_velocity();
    state.x += vx * dt;
    state.z += vz * dt;
    state.yaw += state.yaw_rate * dt;
    state.wheel_angle += state.forward_speed / params.wheel_radius_m * dt;

    resolve_walls(params, state, bounds);
}

/// Tira a carroceria de dentro dos obstáculos redondos, com a mesma regra das paredes.
pub fn resolve_round_obstacles(params: &RcCarParams, state: &mut RcCarState, obstacles: &[RoundObstacle]) {
    let (back, front, hw) = (
        -params.length_m * 0.5,
        params.length_m * 0.5 + params.front_overhang_m,
        params.width_m * 0.5,
    );
    for obstacle in obstacles {
        let (fx, fz) = state.forward();
        let (lx, lz) = state.left();
        // Centro do obstáculo no referencial do carrinho (u para a frente, w para a esquerda).
        let (dx, dz) = (obstacle.x - state.x, obstacle.z - state.z);
        let (u, w) = (dx * fx + dz * fz, dx * lx + dz * lz);
        let (gu, gw) = (u - u.clamp(back, front), w - w.clamp(-hw, hw));
        let gap = det::hypot(gu, gw);
        if gap >= obstacle.radius {
            continue;
        }
        // Normal do obstáculo para a carroceria e quanto empurrar o carrinho.
        let (nu, nw, push) = if gap > 1e-9 {
            (-gu / gap, -gw / gap, obstacle.radius - gap)
        } else {
            // Centro do obstáculo dentro da carroceria: sai pela face mais próxima.
            [(front - u, -1.0, 0.0), (u - back, 1.0, 0.0), (hw - w, 0.0, -1.0), (w + hw, 0.0, 1.0)]
                .into_iter()
                .min_by(|a, b| a.0.total_cmp(&b.0))
                .map(|(depth, nu, nw)| (nu, nw, depth + obstacle.radius))
                .unwrap_or((0.0, 0.0, 0.0))
        };
        let (nx, nz) = (nu * fx + nw * lx, nu * fz + nw * lz);
        state.x += nx * push;
        state.z += nz * push;
        let (vx, vz) = state.world_velocity();
        let normal_speed = vx * nx + vz * nz;
        if normal_speed < 0.0 {
            let (tx, tz) = (vx - nx * normal_speed, vz - nz * normal_speed);
            let rebound = -params.wall_restitution * normal_speed;
            state.set_world_velocity(tx * 0.8 + nx * rebound, tz * 0.8 + nz * rebound);
            state.yaw_rate *= 0.5;
        }
    }
}

/// Empurra a carroceria de volta para dentro da arena e devolve parte da velocidade normal.
fn resolve_walls(params: &RcCarParams, state: &mut RcCarState, bounds: &ArenaBounds) {
    for axis in 0..2 {
        let limit = if axis == 0 { bounds.half_x } else { bounds.half_z };
        let coordinate = |c: &(f64, f64)| if axis == 0 { c.0 } else { c.1 };
        let corners = state.corners(params);
        let over = corners.iter().map(coordinate).fold(f64::NEG_INFINITY, f64::max) - limit;
        let under = -limit - corners.iter().map(coordinate).fold(f64::INFINITY, f64::min);
        let (penetration, outward) = if over > 0.0 {
            (over, 1.0)
        } else if under > 0.0 {
            (under, -1.0)
        } else {
            continue;
        };
        if axis == 0 {
            state.x -= outward * penetration;
        } else {
            state.z -= outward * penetration;
        }
        let (mut vx, mut vz) = state.world_velocity();
        let normal_speed = if axis == 0 { vx } else { vz };
        if normal_speed * outward > 0.0 {
            let rebound = -params.wall_restitution * normal_speed;
            if axis == 0 {
                vx = rebound;
                vz *= 0.8;
            } else {
                vz = rebound;
                vx *= 0.8;
            }
            state.set_world_velocity(vx, vz);
            state.yaw_rate *= 0.5;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{ArenaBounds, RC_CAR_1_10, RcCarInput, RcCarState, RoundObstacle, resolve_round_obstacles, step_rc_car};

    const DT: f64 = 1.0 / 240.0;
    const ARENA: ArenaBounds = ArenaBounds { half_x: 22.0, half_z: 12.0 };

    fn rodar(estado: &mut RcCarState, entrada: RcCarInput, segundos: f64) {
        for _ in 0..(segundos / DT) as usize {
            step_rc_car(&RC_CAR_1_10, estado, &entrada, &ARENA, DT);
        }
    }

    fn acelerar() -> RcCarInput {
        RcCarInput { throttle: 1.0, ..Default::default() }
    }

    #[test]
    fn acelera_ate_a_velocidade_maxima_sem_ultrapassar() {
        let mut carro = RcCarState::at(-20.0, 0.0, 0.0);
        let mut maxima = 0.0_f64;
        for _ in 0..(4.0 / DT) as usize {
            step_rc_car(&RC_CAR_1_10, &mut carro, &acelerar(), &ARENA, DT);
            maxima = maxima.max(carro.forward_speed);
        }
        assert!(maxima <= RC_CAR_1_10.max_speed_m_s, "passou da máxima: {maxima}");
        assert!(carro.forward_speed > 0.8 * RC_CAR_1_10.max_speed_m_s, "lento demais: {}", carro.forward_speed);
    }

    #[test]
    fn freio_de_mao_para_sem_dar_re() {
        let mut carro = RcCarState::at(-20.0, 0.0, 0.0);
        rodar(&mut carro, acelerar(), 1.5);
        assert!(carro.forward_speed > 5.0);
        let freio = RcCarInput { handbrake: true, ..Default::default() };
        rodar(&mut carro, freio, 2.0);
        assert_eq!(carro.forward_speed, 0.0);
        rodar(&mut carro, freio, 1.0);
        assert_eq!(carro.forward_speed, 0.0);
    }

    #[test]
    fn re_com_s_so_depois_de_parar() {
        // Começa no centro para a ré de 4 s não chegar à parede de trás.
        let mut carro = RcCarState::at(0.0, 0.0, 0.0);
        rodar(&mut carro, acelerar(), 1.0);
        let re = RcCarInput { throttle: -1.0, ..Default::default() };
        let mut menor = carro.forward_speed;
        for _ in 0..(0.3 / DT) as usize {
            step_rc_car(&RC_CAR_1_10, &mut carro, &re, &ARENA, DT);
            menor = menor.min(carro.forward_speed);
        }
        assert!(menor > 0.0, "deu ré antes de parar");
        rodar(&mut carro, re, 4.0);
        assert!(carro.forward_speed < -1.0, "não engatou a ré: {}", carro.forward_speed);
        assert!(-carro.forward_speed <= RC_CAR_1_10.max_reverse_speed_m_s);
    }

    #[test]
    fn para_sozinho_sem_entrada() {
        let mut carro = RcCarState::at(-20.0, 0.0, 0.0);
        rodar(&mut carro, acelerar(), 0.8);
        rodar(&mut carro, RcCarInput::default(), 25.0);
        assert!(carro.speed() < 1e-3, "ainda andando: {}", carro.speed());
    }

    #[test]
    fn reta_sem_direcao_nao_desvia() {
        let mut carro = RcCarState::at(-20.0, 3.0, 0.0);
        rodar(&mut carro, acelerar(), 3.0);
        assert!((carro.z - 3.0).abs() < 1e-9);
        assert!(carro.yaw.abs() < 1e-9);
    }

    #[test]
    fn raio_de_curva_em_baixa_velocidade_bate_com_o_geometrico() {
        let mut carro = RcCarState::at(0.0, 0.0, 0.0);
        for _ in 0..(6.0 / DT) as usize {
            let throttle = ((1.5 - carro.forward_speed) * 2.0).clamp(0.0, 1.0);
            let entrada = RcCarInput { throttle, steer: 1.0, handbrake: false };
            step_rc_car(&RC_CAR_1_10, &mut carro, &entrada, &ARENA, DT);
        }
        let raio = carro.speed() / carro.yaw_rate.abs();
        let esperado = RC_CAR_1_10.wheelbase_m / carro.steer_angle.tan();
        assert!(carro.yaw_rate > 0.0, "direção positiva deve virar à esquerda");
        assert!(((raio - esperado) / esperado).abs() < 0.10, "raio {raio:.3} m contra {esperado:.3} m");
    }

    #[test]
    fn nao_sai_da_arena_e_volta_com_amortecimento() {
        let mut carro = RcCarState::at(15.0, 0.0, 0.0);
        let mut bateu = false;
        for _ in 0..(6.0 / DT) as usize {
            let antes = carro.world_velocity().0;
            step_rc_car(&RC_CAR_1_10, &mut carro, &acelerar(), &ARENA, DT);
            for (x, z) in carro.corners(&RC_CAR_1_10) {
                assert!(x.abs() <= ARENA.half_x + 1e-9 && z.abs() <= ARENA.half_z + 1e-9);
            }
            let depois = carro.world_velocity().0;
            if antes > 1.0 && depois < 0.0 {
                bateu = true;
                // O motor ainda acelera no passo do choque: margem de um passo de aceleração.
                let maxima_no_choque = antes + RC_CAR_1_10.drive_force_n / RC_CAR_1_10.mass_kg * DT;
                assert!(-depois <= RC_CAR_1_10.wall_restitution * maxima_no_choque + 1e-9);
            }
        }
        assert!(bateu, "não chegou a bater na parede");
    }

    #[test]
    fn nao_atravessa_a_trave() {
        let trave = RoundObstacle { x: 5.0, z: 0.05, radius: 0.04 };
        let params = super::RcCarParams { front_overhang_m: 0.035, ..RC_CAR_1_10 };
        let mut carro = RcCarState::at(0.0, 0.0, 0.0);
        let mut bateu = false;
        for _ in 0..(3.0 / DT) as usize {
            step_rc_car(&params, &mut carro, &acelerar(), &ARENA, DT);
            resolve_round_obstacles(&params, &mut carro, &[trave]);
            // Distância do centro da trave à carroceria, no referencial do carrinho.
            let (fx, fz) = carro.forward();
            let (lx, lz) = carro.left();
            let (dx, dz) = (trave.x - carro.x, trave.z - carro.z);
            let (u, w) = (dx * fx + dz * fz, dx * lx + dz * lz);
            let hl = params.length_m * 0.5;
            let hw = params.width_m * 0.5;
            let fora = (u - u.clamp(-hl, hl + params.front_overhang_m)).hypot(w - w.clamp(-hw, hw));
            assert!(fora >= trave.radius - 1e-9, "a trave entrou na carroceria: {fora:.4} m");
            bateu |= carro.forward_speed < 0.0 || carro.lateral_speed.abs() > 0.1;
        }
        assert!(bateu && carro.x < 5.0, "o carrinho não bateu na trave: x = {:.3}", carro.x);
    }

    #[test]
    fn sem_nan_em_camera_lenta_de_um_dezesseis_avos() {
        let mut carro = RcCarState::at(0.0, 0.0, 0.3);
        let dt = DT / 16.0;
        for i in 0..40_000 {
            let fase = i as f64 * 0.0007;
            let entrada = RcCarInput {
                throttle: fase.sin(),
                steer: (fase * 2.3).cos(),
                handbrake: i % 5000 < 300,
            };
            step_rc_car(&RC_CAR_1_10, &mut carro, &entrada, &ARENA, dt);
            assert!(
                [carro.x, carro.z, carro.yaw, carro.forward_speed, carro.lateral_speed, carro.yaw_rate]
                    .iter()
                    .all(|v| v.is_finite())
            );
        }
    }
}
