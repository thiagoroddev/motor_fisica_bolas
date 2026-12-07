 Parte IV — Motor de Física Unificado (`BallPhysicsEngine`): Arquitetura Bevy ECS, Solvers, Otimizações e Shaders em Rust

> **Status: desenho original (out/2026), anterior ao código.** O código é a fonte: a física em `crates/nucleo_bolas/src/` (ADR-008) e as bolas em `ALL_BALL_PROFILES` (`crates/nucleo_bolas/src/profile.rs`) (ADR-009).

Integrando as diretrizes dos quatro documentos arquiteturais de `1 - Principios Fundamentais e Arquitetura/` (`docs/DOC IMPLEMENTADO - SINTEZE/1 - Principios Fundamentais e Arquitetura/otimizacao_calculos.md`, `docs/DOC IMPLEMENTADO - SINTEZE/1 - Principios Fundamentais e Arquitetura/otimizacao_texturas.md`, `docs/DOC IMPLEMENTADO - SINTEZE/1 - Principios Fundamentais e Arquitetura/mecanicas_impacto_e_ambiente.md` e `docs/DOC IMPLEMENTADO - SINTEZE/1 - Principios Fundamentais e Arquitetura/guia_referencias_algoritmos.md`) com as **11 bolas canônicas** definidas na Parte III, abaixo está o **código Rust completo e unificado do Motor de Física**.

## 1. Síntese das Diretrizes de Otimização e Arquitetura Incorporadas

1. **Precisão Dupla (`f64` / `DVec3` / `DQuat`) na Física vs. Precisão Simples (`f32` / `Vec3` / `Quat`) na GPU (`docs/DOC IMPLEMENTADO - SINTEZE/1 - Principios Fundamentais e Arquitetura/otimizacao_calculos.md`):**
   - Sub-passos de alta frequência ($\Delta t \sim 30\,\mu\text{s}$ a $1\text{ ms}$) acumulam erro numérico severo em `f32`. Toda a cinemática interna (`BallKinematics`) roda em `f64` (`DVec3`, `DQuat`).
   - A física roda exclusivamente no schedule `FixedUpdate` do Bevy, guardando `prev_pos` e `prev_rot`. No schedule visual `Update`, o `Transform` (`f32`) é interpolado suavemente via `time_fixed.overstep_fraction()`, eliminando *micro-stuttering* em monitores de $60\text{ Hz}$, $144\text{ Hz}$ ou $240\text{ Hz}$.
2. **Separação *Hot vs. Cold Components* e Zero Alocação no *Hot Loop* (`docs/DOC IMPLEMENTADO - SINTEZE/1 - Principios Fundamentais e Arquitetura/otimizacao_calculos.md`):**
   - **Hot Component (`BallKinematics`):** Posição, velocidade linear, orientação, velocidade angular e histórico do passo anterior ($112\text{ bytes}$ alinhados para a *cache line* L1/L2 da CPU, permitindo `par_iter_mut()` massivo em voo livre).
   - **Cold Component (`BallProfileHandle` + `BallCondition`):** Referência estática ao `BallProfile` canônico e variáveis de estado lento (pressão interna, temperatura, umidade, amassado plástico e gerador OU de esteira).
   - **Buffers Reutilizáveis (`PhysicsWorkspace`):** `Vec`s pré-alocados no `Resource` com `.clear()` a cada frame (zero chamadas ao alocador do SO durante o jogo).
3. **CCD Analítico (*Time of Impact* Exato $t^*$) + *Spatial Hash Grid* $O(1)$ (`docs/DOC IMPLEMENTADO - SINTEZE/1 - Principios Fundamentais e Arquitetura/otimizacao_calculos.md`):**
   - Bolas em voo livre integram em passo macro ($\Delta t_{\text{base}} = 1\text{ ms}$).
   - Antes de mover a bola, o solver calcula analiticamente o instante exato de impacto $t^* \in [0, \Delta t]$ contra os planos da sala ($3 \times 3 \times 3\text{ m}$) e contra outras bolas na vizinhança de $3 \times 3 \times 3$ células do *Spatial Hash Grid* (tamanho de célula $0,25\text{ m} \ge D_{\max}$ da bola de basquete).
   - Se uma colisão ocorre em $t^*$, a bola avança exatamente até $t^*$, resolve o impulso normal/tangencial/excêntrico e integra o tempo restante $\Delta t - t^*$ sem jamais atravessar paredes ou pisos (*zero tunneling*, mesmo para Golfe a $90\text{ m/s}$ ou Ping-Pong a $35\text{ m/s}$).
4. **Deformação Visual via *Vertex Shader* e Texturas Procedurais Sem Costura UV (`docs/DOC IMPLEMENTADO - SINTEZE/1 - Principios Fundamentais e Arquitetura/otimizacao_texturas.md`):**
   - A malha 3D na CPU **nunca é mutada**. O solver físico calcula a compressão máxima $\delta$ (via `DeformationModel`) e exporta até **4 planos de contato simultâneos** `[Vec4; 4]` por bola no formato `(nx, ny, nz, h = R - delta)` para o *Vertex Shader* (`BallGpuDeformation`), mantendo *instancing* de 100% das bolas com uma única *Icosphere* compartilhada.
   - No *Fragment Shader*, os gomos/costuras/dimples são avaliados a partir do vetor unitário no espaço do objeto (`let p = normalize(in.local_position)`), garantindo que a rotação física (`Transform.rotation`) gire visualmente os gomos da bola com **zero distorção polar de UV**.
5. **Biomecânica de Chute/Golpe Articulado e Torque Excêntrico $\vec{b} \times \vec{F}_n$ (`docs/DOC IMPLEMENTADO - SINTEZE/1 - Principios Fundamentais e Arquitetura/mecanicas_impacto_e_ambiente.md`):**
   - O solver de impacto unifica colisões com superfícies estáticas, colisões bola-bola e golpes de membros articulados (`ArticulatedStriker`: peito do pé, bico, calcanhar, canela, coxa, mão/raquete/taco).
   - Implementa a **massa efetiva reduzida** $m_{\text{eff}} = \frac{M_{\text{striker}} m_{\text{bola}}}{M_{\text{striker}} + m_{\text{bola}}}$, a modulação do COR pela **rigidez do tornozelo** ($k_{\text{ankle}} \in [0, 1]$) e o **braço de alavanca excêntrico** $\vec{b} = \vec{p}_{\text{contato}} - \vec{c}_{\text{bola}}$, gerando tanto o torque tangencial de "escovada" ($\vec{b} \times \vec{J}_t$) quanto o torque normal de batida fora de centro ($\vec{b} \times \vec{J}_n$, essencial para *trivelas* e batidas *off-center*).

---

## 2. Código Rust Completo do Motor de Física Unificado (`engine_solver.rs`)

```rust
use std::f64::consts::PI;
// Em um projeto Bevy real:
// use bevy::prelude::*;
// use bevy::math::{DVec3, DQuat, Vec3, Quat, Vec4};

// ============================================================================
// 1. TIPOS MATEMÁTICOS DE DUPLA PRECISÃO (FÍSICA: f64) E SIMPLES (GPU: f32)
// ============================================================================

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct DVec3 {
    pub x: f64,
    pub y: f64,
    pub z: f64,
}

impl DVec3 {
    pub const ZERO: Self = Self { x: 0.0, y: 0.0, z: 0.0 };
    pub const Y: Self = Self { x: 0.0, y: 1.0, z: 0.0 };

    #[inline]
    pub const fn new(x: f64, y: f64, z: f64) -> Self {
        Self { x, y, z }
    }
    #[inline]
    pub fn dot(self, rhs: Self) -> f64 {
        self.x * rhs.x + self.y * rhs.y + self.z * rhs.z
    }
    #[inline]
    pub fn cross(self, rhs: Self) -> Self {
        Self {
            x: self.y * rhs.z - self.z * rhs.y,
            y: self.z * rhs.x - self.x * rhs.z,
            z: self.x * rhs.y - self.y * rhs.x,
        }
    }
    #[inline]
    pub fn length_squared(self) -> f64 {
        self.dot(self)
    }
    #[inline]
    pub fn length(self) -> f64 {
        self.length_squared().sqrt()
    }
    #[inline]
    pub fn normalize_or_zero(self) -> Self {
        let len = self.length();
        if len > 1e-12 {
            self * (1.0 / len)
        } else {
            Self::ZERO
        }
    }
    #[inline]
    pub fn lerp(self, rhs: Self, s: f64) -> Self {
        self + (rhs - self) * s
    }
}

impl std::ops::Add for DVec3 {
    type Output = Self;
    #[inline]
    fn add(self, rhs: Self) -> Self {
        Self::new(self.x + rhs.x, self.y + rhs.y, self.z + rhs.z)
    }
}
impl std::ops::AddAssign for DVec3 {
    #[inline]
    fn add_assign(&mut self, rhs: Self) {
        self.x += rhs.x;
        self.y += rhs.y;
        self.z += rhs.z;
    }
}
impl std::ops::Sub for DVec3 {
    type Output = Self;
    #[inline]
    fn sub(self, rhs: Self) -> Self {
        Self::new(self.x - rhs.x, self.y - rhs.y, self.z - rhs.z)
    }
}
impl std::ops::SubAssign for DVec3 {
    #[inline]
    fn sub_assign(&mut self, rhs: Self) {
        self.x -= rhs.x;
        self.y -= rhs.y;
        self.z -= rhs.z;
    }
}
impl std::ops::Mul<f64> for DVec3 {
    type Output = Self;
    #[inline]
    fn mul(self, rhs: f64) -> Self {
        Self::new(self.x * rhs, self.y * rhs, self.z * rhs)
    }
}
impl std::ops::Neg for DVec3 {
    type Output = Self;
    #[inline]
    fn neg(self) -> Self {
        Self::new(-self.x, -self.y, -self.z)
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DQuat {
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub w: f64,
}

impl Default for DQuat {
    fn default() -> Self {
        Self::IDENTITY
    }
}

impl DQuat {
    pub const IDENTITY: Self = Self { x: 0.0, y: 0.0, z: 0.0, w: 1.0 };

    #[inline]
    pub fn from_axis_angle(axis: DVec3, angle: f64) -> Self {
        let half = angle * 0.5;
        let (s, c) = half.sin_cos();
        let a = axis.normalize_or_zero();
        Self { x: a.x * s, y: a.y * s, z: a.z * s, w: c }
    }

    #[inline]
    pub fn mul_quat(self, rhs: Self) -> Self {
        Self {
            w: self.w * rhs.w - self.x * rhs.x - self.y * rhs.y - self.z * rhs.z,
            x: self.w * rhs.x + self.x * rhs.w + self.y * rhs.z - self.z * rhs.y,
            y: self.w * rhs.y - self.x * rhs.z + self.y * rhs.w + self.z * rhs.x,
            z: self.w * rhs.z + self.x * rhs.y - self.y * rhs.x + self.z * rhs.w,
        }
    }

    #[inline]
    pub fn normalize(self) -> Self {
        let mag = (self.x * self.x + self.y * self.y + self.z * self.z + self.w * self.w).sqrt();
        if mag > 1e-12 {
            Self {
                x: self.x / mag,
                y: self.y / mag,
                z: self.z / mag,
                w: self.w / mag,
            }
        } else {
            Self::IDENTITY
        }
    }

    /// Rotaciona um vetor 3D pelo quatérnion unitário: q * v * q^-1
    #[inline]
    pub fn mul_vec3(self, v: DVec3) -> DVec3 {
        let u = DVec3::new(self.x, self.y, self.z);
        let s = self.w;
        u * (2.0 * u.dot(v)) + v * (s * s - u.dot(u)) + u.cross(v) * (2.0 * s)
    }

    /// Integra velocidade angular 3D no passo dt
    #[inline]
    pub fn integrate_angular_velocity(self, omega: DVec3, dt: f64) -> Self {
        let w_mag = omega.length();
        if w_mag < 1e-12 {
            return self;
        }
        let dq = Self::from_axis_angle(omega * (1.0 / w_mag), w_mag * dt);
        dq.mul_quat(self).normalize()
    }
}

// ============================================================================
// 2. COMPONENTES BEVY ECS: SEPARAÇÃO HOT vs. COLD + BUFFER GPU DE DEFORMAÇÃO
// ============================================================================

/// HOT COMPONENT (f64): Acessado a cada sub-passo da física.
/// Alinhado e enxuto para caber na cache L1/L2 durante `par_iter_mut()`.
#[derive(Debug, Clone, Copy)]
pub struct BallKinematics {
    pub pos: DVec3,
    pub vel: DVec3,
    pub rot: DQuat,
    pub omega: DVec3,
    /// Estado no início do FixedUpdate para interpolação visual suave no Update
    pub prev_pos: DVec3,
    pub prev_rot: DQuat,
    /// Eixo de simetria/costura principal no espaço local da bola (padrão: Y)
    pub local_seam_axis: DVec3,
    pub is_sleeping: bool,
    pub is_grounded: bool,
    pub ground_normal: DVec3,
}

impl BallKinematics {
    pub fn new(pos: DVec3, vel: DVec3, omega: DVec3) -> Self {
        Self {
            pos,
            vel,
            rot: DQuat::IDENTITY,
            omega,
            prev_pos: pos,
            prev_rot: DQuat::IDENTITY,
            local_seam_axis: DVec3::Y,
            is_sleeping: false,
            is_grounded: false,
            ground_normal: DVec3::Y,
        }
    }

    #[inline]
    pub fn save_previous_step(&mut self) {
        self.prev_pos = self.pos;
        self.prev_rot = self.rot;
    }

    /// Eixo principal de costura no espaço do mundo (para drag anisotrópico e wake determinístico)
    #[inline]
    pub fn world_seam_axis(&self) -> DVec3 {
        self.rot.mul_vec3(self.local_seam_axis).normalize_or_zero()
    }
}

/// COLD COMPONENT: Estado físico de variação lenta, termodinâmica e ruído de esteira.
#[derive(Debug, Clone, Copy)]
pub struct BallCondition {
    /// Índice no catálogo `ALL_CANONICAL_BALLS` (0..11)
    pub profile_index: usize,
    /// Pressão manométrica atual (bar)
    pub gauge_pressure_bar: f64,
    /// Temperatura interna/material (°C)
    pub temperature_c: f64,
    /// Umidade absorvida na capa (0.0 = seca, 1.0 = encharcada)
    pub moisture_ratio: f64,
    /// Estado de amassado plástico (exclusivo para casca fina como Ping-Pong)
    pub is_dented: bool,
    /// Estado vetorial do processo Ornstein-Uhlenbeck para knuckleball (vôlei/beisebol)
    pub ou_wake_state: DVec3,
    /// Semente pseudo-aleatória determinística por bola (Xorshift64*)
    pub rng_state: u64,
}

impl BallCondition {
    pub fn from_profile(profile_index: usize, seed: u64) -> Self {
        let profile = &ALL_CANONICAL_BALLS[profile_index];
        let gauge_pressure_bar = match profile.pneumatic {
            PneumaticModel::Pressurized { p_nominal_bar, .. } => p_nominal_bar,
            PneumaticModel::NonPressurized => 0.0,
        };
        Self {
            profile_index,
            gauge_pressure_bar,
            temperature_c: 20.0,
            moisture_ratio: 0.0,
            is_dented: false,
            ou_wake_state: DVec3::ZERO,
            rng_state: seed.max(1),
        }
    }

    /// Gerador Gaussiano determinístico rápido (Box-Muller via Xorshift64*) sem alocação
    #[inline]
    pub fn next_gaussian(&mut self) -> f64 {
        fn next_u64(state: &mut u64) -> u64 {
            let mut x = *state;
            x ^= x >> 12;
            x ^= x << 25;
            x ^= x >> 27;
            *state = x;
            x.wrapping_mul(0x2545F4914F6CDD1D)
        }
        let u1 = ((next_u64(&mut self.rng_state) >> 11) as f64 + 0.5) * (1.0 / 9007199254740992.0);
        let u2 = ((next_u64(&mut self.rng_state) >> 11) as f64 + 0.5) * (1.0 / 9007199254740992.0);
        (-2.0 * u1.ln()).sqrt() * (2.0 * PI * u2).cos()
    }
}

/// GPU COMPONENT (f32): Enviado ao Vertex Shader via Uniform/Storage Buffer para amassamento visual.
/// Conforme `docs/DOC IMPLEMENTADO - SINTEZE/1 - Principios Fundamentais e Arquitetura/otimizacao_texturas.md`, suporta até 4 planos simultâneos:
/// Cada plano é `[nx, ny, nz, h]`, onde `h = R - delta_atual`.
#[derive(Debug, Clone, Copy, Default)]
pub struct BallGpuDeformation {
    pub contact_planes: [[f32; 4]; 4],
    pub active_count: usize,
    /// Tempo restante de relaxação visual elástica (para impactos de 0.45ms serem visíveis em 60Hz)
    pub visual_hold_timer: [f32; 4],
}

impl BallGpuDeformation {
    pub fn register_contact(&mut self, normal_world: DVec3, radius: f64, delta: f64) {
        if delta <= 1e-5 {
            return;
        }
        let h = (radius - delta).max(radius * 0.55) as f32;
        let plane = [
            normal_world.x as f32,
            normal_world.y as f32,
            normal_world.z as f32,
            h,
        ];
        let idx = if self.active_count < 4 {
            let i = self.active_count;
            self.active_count += 1;
            i
        } else {
            0
        };
        self.contact_planes[idx] = plane;
        // Mantém a deformação visível por pelo menos 1 frame de 120Hz (~8.3ms) com decaimento suave
        self.visual_hold_timer[idx] = 0.012;
    }

    pub fn decay(&mut self, radius: f32, dt: f32) {
        let mut write = 0;
        for i in 0..self.active_count {
            self.visual_hold_timer[i] -= dt;
            if self.visual_hold_timer[i] > 0.0 {
                // Relaxa h suavemente de volta para R
                let h = self.contact_planes[i][3];
                self.contact_planes[i][3] = h + (radius - h) * (dt * 120.0).min(1.0);
                self.contact_planes[write] = self.contact_planes[i];
                self.visual_hold_timer[write] = self.visual_hold_timer[i];
                write += 1;
            }
        }
        for i in write..4 {
            self.contact_planes[i] = [0.0, 1.0, 0.0, radius];
            self.visual_hold_timer[i] = 0.0;
        }
        self.active_count = write;
    }
}

// ============================================================================
// 3. AMBIENTE ATMOSFÉRICO, VENTO E CATÁLOGO DE SUPERFÍCIES
// ============================================================================

/// Recurso global de atmosfera e vento (`docs/DOC IMPLEMENTADO - SINTEZE/1 - Principios Fundamentais e Arquitetura/mecanicas_impacto_e_ambiente.md`)
#[derive(Debug, Clone, Copy)]
pub struct FluidEnvironment {
    /// Densidade do ar (kg/m³) - padrão nível do mar 20°C = 1.204 kg/m³
    pub air_density: f64,
    /// Viscosidade dinâmica do ar (Pa·s) - padrão 20°C = 1.81e-5 Pa·s
    pub dynamic_viscosity: f64,
    /// Aceleração gravitacional (m/s²)
    pub gravity: DVec3,
    /// Velocidade do vento no topo da camada de referência (m/s)
    pub wind_top_velocity: DVec3,
    /// Altura de referência para gradiente de vento (m) - ex: 10.0m (campo) ou 0.0 (sala fechada)
    pub wind_ref_height: f64,
    /// Expoente da camada limite atmosférica (padrão: 0.20)
    pub wind_gradient_exponent: f64,
}

impl Default for FluidEnvironment {
    fn default() -> Self {
        Self {
            air_density: 1.204,
            dynamic_viscosity: 1.81e-5,
            gravity: DVec3::new(0.0, -9.80665, 0.0),
            wind_top_velocity: DVec3::ZERO,
            wind_ref_height: 10.0,
            wind_gradient_exponent: 0.20,
        }
    }
}

impl FluidEnvironment {
    /// Calcula a velocidade do vento na altura `y` da bola:
    /// v_vento(y) = v_topo * min(1.0, max(0.0, y / h_ref))^alpha
    #[inline]
    pub fn wind_at_height(&self, y: f64) -> DVec3 {
        if self.wind_top_velocity.length_squared() < 1e-12 || self.wind_ref_height <= 1e-6 {
            return self.wind_top_velocity;
        }
        let ratio = (y / self.wind_ref_height).clamp(0.05, 1.0);
        self.wind_top_velocity * ratio.powf(self.wind_gradient_exponent)
    }
}

/// Propriedades físicas de uma superfície estática (piso, parede, grama, saibro, madeira, concreto)
#[derive(Debug, Clone, Copy)]
pub struct SurfaceMaterial {
    pub name: &'static str,
    /// Fator multiplicador sobre o COR normal da bola (1.0 = aço/concreto rígido; 0.58 = grama macia; 0.30 = areia)
    pub cor_retention: f64,
    /// Coeficiente de atrito estático de referência da superfície
    pub mu_static: f64,
    /// Coeficiente de atrito cinético de referência da superfície
    pub mu_kinetic: f64,
    /// Multiplicador da restituição tangencial (1.0 = superfície dura; 0.3 = areia/grama solta)
    pub tangential_retention: f64,
    /// Multiplicador da resistência ao rolamento (1.0 = quadra lisa; 5.0 = grama alta; 12.0 = areia)
    pub rolling_resistance_mult: f64,
}

pub const SURFACE_RIGID_CONCRETE: SurfaceMaterial = SurfaceMaterial {
    name: "Concreto Polido / Aço Rígido (Sala 3x3x3m)",
    cor_retention: 1.00,
    mu_static: 0.75,
    mu_kinetic: 0.58,
    tangential_retention: 1.00,
    rolling_resistance_mult: 1.00,
};

pub const SURFACE_HARDWOOD_COURT: SurfaceMaterial = SurfaceMaterial {
    name: "Tacão de Madeira / Quadra Indoor (Futsal/Basquete/Vôlei)",
    cor_retention: 0.98,
    mu_static: 0.65,
    mu_kinetic: 0.50,
    tangential_retention: 0.95,
    rolling_resistance_mult: 1.05,
};

pub const SURFACE_ACRILIC_HARDCOURT: SurfaceMaterial = SurfaceMaterial {
    name: "Quadra Rápida Acrílica (Tênis Hard Court)",
    cor_retention: 0.99,
    mu_static: 0.72,
    mu_kinetic: 0.56,
    tangential_retention: 0.98,
    rolling_resistance_mult: 1.10,
};

pub const SURFACE_CLAY_COURT: SurfaceMaterial = SurfaceMaterial {
    name: "Saibro (Tênis Clay Court)",
    cor_retention: 0.94,
    mu_static: 0.85,
    mu_kinetic: 0.68,
    tangential_retention: 0.70,
    rolling_resistance_mult: 2.20,
};

pub const SURFACE_NATURAL_TURF: SurfaceMaterial = SurfaceMaterial {
    name: "Gramado Natural (Futebol/Golfe Fairway)",
    cor_retention: 0.72,
    mu_static: 0.68,
    mu_kinetic: 0.52,
    tangential_retention: 0.65,
    rolling_resistance_mult: 4.50,
};

pub const SURFACE_BEACH_SAND: SurfaceMaterial = SurfaceMaterial {
    name: "Areia Fofa (Vôlei de Praia / Bunker de Golfe)",
    cor_retention: 0.28,
    mu_static: 0.90,
    mu_kinetic: 0.75,
    tangential_retention: 0.15,
    rolling_resistance_mult: 18.0,
};

pub const SURFACE_PINGPONG_TABLE: SurfaceMaterial = SurfaceMaterial {
    name: "Mesa Oficial MDF ITTF (Ping-Pong)",
    cor_retention: 0.99,
    mu_static: 0.28,
    mu_kinetic: 0.21,
    tangential_retention: 0.85,
    rolling_resistance_mult: 0.90,
};

/// Plano geométrico infinito ou parede da sala 3x3x3m: `normal.dot(x) = offset`
#[derive(Debug, Clone, Copy)]
pub struct CollisionPlane {
    pub normal: DVec3,
    pub offset: f64,
    pub material: SurfaceMaterial,
}

impl CollisionPlane {
    /// Cria as 6 paredes de uma sala cúbica centrada em X/Z `[-half_w, half_w]` e piso em `y = 0..height`
    pub fn room_box(width: f64, height: f64, depth: f64, material: SurfaceMaterial) -> [Self; 6] {
        let hw = width * 0.5;
        let hd = depth * 0.5;
        [
            // Piso (y = 0, normal +Y)
            Self { normal: DVec3::new(0.0, 1.0, 0.0), offset: 0.0, material },
            // Teto (y = height, normal -Y)
            Self { normal: DVec3::new(0.0, -1.0, 0.0), offset: -height, material },
            // Parede Esquerda (x = -hw, normal +X)
            Self { normal: DVec3::new(1.0, 0.0, 0.0), offset: -hw, material },
            // Parede Direita (x = +hw, normal -X)
            Self { normal: DVec3::new(-1.0, 0.0, 0.0), offset: -hw, material },
            // Parede Traseira (z = -hd, normal +Z)
            Self { normal: DVec3::new(0.0, 0.0, 1.0), offset: -hd, material },
            // Parede Frontal (z = +hd, normal -Z)
            Self { normal: DVec3::new(0.0, 0.0, -1.0), offset: -hd, material },
        ]
    }
}

// ============================================================================
// 4. INTERPOLAÇÃO LINEAR POR PARTES (LUT SOLVER)
// ============================================================================

/// Avalia qualquer tabela `(x, y)` linear por partes com *clamping* nas bordas.
#[inline]
pub fn sample_lut(lut: &[(f64, f64)], x: f64) -> f64 {
    if lut.is_empty() {
        return 0.0;
    }
    if x <= lut[0].0 {
        return lut[0].1;
    }
    let last = lut.len() - 1;
    if x >= lut[last].0 {
        return lut[last].1;
    }
    for window in lut.windows(2) {
        let (x0, y0) = window[0];
        let (x1, y1) = window[1];
        if x >= x0 && x <= x1 {
            let t = if (x1 - x0).abs() > 1e-12 {
                (x - x0) / (x1 - x0)
            } else {
                0.0
            };
            return y0 + t * (y1 - y0);
        }
    }
    lut[last].1
}

// ============================================================================
// 5. SOLVER AERODINÂMICO UNIFICADO (DRAG, MAGNUS, WAKE/KNUCKLE & SPIN DECAY)
// ============================================================================

/// Saída instantânea do solver aerodinâmico para uma bola
#[derive(Debug, Clone, Copy)]
pub struct AeroForces {
    pub drag_force: DVec3,
    pub magnus_force: DVec3,
    pub wake_force: DVec3,
    pub spin_decay_torque: DVec3,
    pub reynolds: f64,
    pub spin_ratio: f64,
    pub cd: f64,
    pub cl: f64,
}

/// Calcula o coeficiente de arrasto `Cd` unificado para qualquer `DragModel`
pub fn compute_drag_coefficient(
    profile: &BallProfile,
    condition: &BallCondition,
    v_rel_mag: f64,
    reynolds: f64,
    spin_ratio: f64,
    v_rel_dir: DVec3,
    seam_axis_world: DVec3,
) -> f64 {
    let base_cd = match profile.drag {
        DragModel::SpeedLUT { lut, spin_drag_slope } => {
            sample_lut(lut, v_rel_mag) + spin_drag_slope * spin_ratio
        }
        DragModel::ReynoldsLUT {
            lut,
            spin_drag_slope,
            seam_anisotropy_delta_cd,
        } => {
            let cd_re = sample_lut(lut, reynolds);
            // Anisotropia de costura (ex: Beisebol 2-seam vs 4-seam ou orientação dos gomos)
            // cos^2(theta) entre o eixo de costura e a direção do fluxo
            let cos_seam = v_rel_dir.dot(seam_axis_world).abs();
            let seam_mod = seam_anisotropy_delta_cd * (0.5 - cos_seam * cos_seam);
            cd_re + spin_drag_slope * spin_ratio + seam_mod
        }
    };

    // Penalidade se a bola de casca fina (Ping-Pong) estiver amassada ou se o feltro estiver úmido
    let dent_mult = if condition.is_dented { 1.28 } else { 1.0 };
    let moisture_mult = 1.0 + 0.04 * condition.moisture_ratio;

    (base_cd * dent_mult * moisture_mult).max(0.05)
}

/// Calcula o coeficiente de sustentação Magnus `Cl` unificado para todos os 6 `MagnusModel`.
/// Nota física importante: `spin_ratio_perp` usa APENAS a componente de rotação perpendicular
/// à velocidade relativa (`omega_perp`), pois o giro paralelo (`gyrospin`) não gera Magnus!
pub fn compute_magnus_coefficient(
    profile: &BallProfile,
    reynolds: f64,
    spin_ratio_perp: f64,
) -> f64 {
    if spin_ratio_perp <= 1e-8 {
        return 0.0;
    }
    match profile.magnus {
        MagnusModel::LinearClamped { slope, cl_max } => {
            (slope * spin_ratio_perp).min(cl_max)
        }
        MagnusModel::ExponentialSaturation { cl_max, s_char } => {
            cl_max * (1.0 - (-spin_ratio_perp / s_char.max(1e-6)).exp())
        }
        MagnusModel::PowerLaw { coeff, exponent, cl_max } => {
            (coeff * spin_ratio_perp.powf(exponent)).min(cl_max)
        }
        MagnusModel::RationalSaturation { gain_a, damping_b } => {
            (gain_a * spin_ratio_perp) / (1.0 + damping_b * spin_ratio_perp)
        }
        MagnusModel::BiLinear {
            s_split,
            cl_at_split,
            slope_high,
            cl_max,
        } => {
            if spin_ratio_perp <= s_split {
                (cl_at_split / s_split.max(1e-6)) * spin_ratio_perp
            } else {
                (cl_at_split + slope_high * (spin_ratio_perp - s_split)).min(cl_max)
            }
        }
        MagnusModel::ReverseAndMain {
            re_reverse_min,
            re_reverse_max,
            s_reverse_max,
            cl_reverse_peak,
            slope,
            cl_max,
        } => {
            // Efeito Reverse Magnus quando Re está na janela crítica e o giro é baixo/moderado:
            // o lado que gira a favor do fluxo transiciona para turbulento antes, invertendo a força!
            if reynolds >= re_reverse_min
                && reynolds <= re_reverse_max
                && spin_ratio_perp < s_reverse_max
            {
                let phase = PI * (spin_ratio_perp / s_reverse_max);
                return cl_reverse_peak * phase.sin(); // Valor negativo!
            }
            (slope * spin_ratio_perp).min(cl_max)
        }
    }
}

/// Calcula a força transversal de esteira instável (*Knuckleball / Float*) para todos os 5 modelos.
pub fn compute_low_spin_wake_force(
    profile: &BallProfile,
    kin: &BallKinematics,
    condition: &mut BallCondition,
    env: &FluidEnvironment,
    v_rel: DVec3,
    v_rel_mag: f64,
    reynolds: f64,
    spin_ratio: f64,
    dt: f64,
) -> DVec3 {
    if v_rel_mag < 2.0 {
        return DVec3::ZERO;
    }

    // Constrói base ortonormal transversal (u1, u2) perpendicular a v_rel
    let v_hat = v_rel * (1.0 / v_rel_mag);
    let up_ref = if v_hat.y.abs() < 0.9 {
        DVec3::Y
    } else {
        DVec3::new(1.0, 0.0, 0.0)
    };
    let u1 = v_hat.cross(up_ref).normalize_or_zero();
    let u2 = v_hat.cross(u1).normalize_or_zero();

    let q_dyn_area = 0.5 * env.air_density * v_rel_mag * v_rel_mag * profile.area;

    match profile.low_spin_wake {
        LowSpinWakeModel::None => DVec3::ZERO,

        LowSpinWakeModel::BandpassCoefficient {
            cf_max,
            v_min,
            v_max,
            s_cutoff,
            strouhal,
        } => {
            if v_rel_mag < v_min || v_rel_mag > v_max || spin_ratio > s_cutoff {
                return DVec3::ZERO;
            }
            // Janela suave de velocidade + supressão por giro
            let v_mid = 0.5 * (v_min + v_max);
            let v_half = 0.5 * (v_max - v_min);
            let v_window = (1.0 - ((v_rel_mag - v_mid) / v_half).powi(2)).max(0.0);
            let s_window = (1.0 - (spin_ratio / s_cutoff).powi(2)).max(0.0);
            let cf = cf_max * v_window * s_window;

            // Frequência de desprendimento de vórtices: f = St * V / D
            let freq = strouhal * v_rel_mag / (2.0 * profile.radius);
            // Evolui estado Ornstein-Uhlenbeck suave acoplado à frequência de Strouhal
            let tau = (1.0 / freq.max(0.5)).max(0.05);
            let decay = (-dt / tau).exp();
            let sigma = (1.0 - decay * decay).sqrt();
            condition.ou_wake_state.x = condition.ou_wake_state.x * decay + sigma * condition.next_gaussian();
            condition.ou_wake_state.y = condition.ou_wake_state.y * decay + sigma * condition.next_gaussian();

            let f_mag = q_dyn_area * cf;
            u1 * (f_mag * condition.ou_wake_state.x) + u2 * (f_mag * condition.ou_wake_state.y)
        }

        LowSpinWakeModel::OrnsteinUhlenbeckForceRMS {
            f_rms_newtons,
            tau_corr_sec,
            v_min,
            v_max,
            omega_cutoff_rad_s,
        } => {
            let omega_mag = kin.omega.length();
            if v_rel_mag < v_min || v_rel_mag > v_max || omega_mag > omega_cutoff_rad_s {
                return DVec3::ZERO;
            }
            let spin_suppression = (1.0 - (omega_mag / omega_cutoff_rad_s).powi(2)).max(0.0);
            let decay = (-dt / tau_corr_sec.max(0.01)).exp();
            let sigma = (1.0 - decay * decay).sqrt();
            condition.ou_wake_state.x = condition.ou_wake_state.x * decay + sigma * condition.next_gaussian();
            condition.ou_wake_state.y = condition.ou_wake_state.y * decay + sigma * condition.next_gaussian();

            let f_amp = f_rms_newtons * spin_suppression;
            u1 * (f_amp * condition.ou_wake_state.x) + u2 * (f_amp * condition.ou_wake_state.y)
        }

        LowSpinWakeModel::GaussianReynoldsFloat {
            cf_peak,
            re_center,
            re_width,
            s_char,
            strouhal,
        } => {
            let re_factor = (-((reynolds - re_center) / re_width.max(1.0)).powi(2)).exp();
            let spin_factor = (-(spin_ratio / s_char.max(1e-4)).powi(2)).exp();
            let cf = cf_peak * re_factor * spin_factor;
            if cf < 1e-4 {
                return DVec3::ZERO;
            }
            let freq = strouhal * v_rel_mag / (2.0 * profile.radius);
            let tau = (1.0 / freq.max(0.5)).max(0.05);
            let decay = (-dt / tau).exp();
            let sigma = (1.0 - decay * decay).sqrt();
            condition.ou_wake_state.x = condition.ou_wake_state.x * decay + sigma * condition.next_gaussian();
            condition.ou_wake_state.y = condition.ou_wake_state.y * decay + sigma * condition.next_gaussian();

            let f_mag = q_dyn_area * cf;
            u1 * (f_mag * condition.ou_wake_state.x) + u2 * (f_mag * condition.ou_wake_state.y)
        }

        LowSpinWakeModel::DeterministicSeamWake {
            cl_seam_amp,
            lobe_Order,
            omega_cutoff_rad_s,
        } => {
            let omega_mag = kin.omega.length();
            if omega_mag > omega_cutoff_rad_s {
                return DVec3::ZERO;
            }
            let spin_suppression = (1.0 - (omega_mag / omega_cutoff_rad_s).powi(2)).max(0.0);
            // Ângulo instantâneo da costura em relação ao fluxo
            let seam_world = kin.world_seam_axis();
            let angle_1 = seam_world.dot(u1).atan2(seam_world.dot(v_hat));
            let angle_2 = seam_world.dot(u2).atan2(seam_world.dot(v_hat));
            let n = lobe_Order as f64;
            let cl_y = cl_seam_amp * spin_suppression * (n * angle_1).sin();
            let cl_z = cl_seam_amp * spin_suppression * (n * angle_2).cos();
            u1 * (q_dyn_area * cl_y) + u2 * (q_dyn_area * cl_z)
        }
    }
}

/// Calcula a taxa de decaimento de spin no ar `d(omega)/dt` para os 4 modelos de `SpinDecayModel`
pub fn compute_air_spin_decay_rate(
    profile: &BallProfile,
    env: &FluidEnvironment,
    v_rel_mag: f64,
    omega: DVec3,
) -> DVec3 {
    let omega_mag = omega.length();
    if omega_mag < 1e-8 {
        return DVec3::ZERO;
    }
    match profile.spin_decay_air {
        SpinDecayModel::ExponentialTimeConstant { tau_sec } => {
            omega * (-1.0 / tau_sec.max(0.1))
        }
        SpinDecayModel::QuadraticDrag { c_omega } => {
            omega * (-c_omega * omega_mag)
        }
        SpinDecayModel::VelocityCoupled { c_spin } => {
            // d(omega)/dt = -(c_spin * rho * A * R^2 / I) * |v_rel| * omega
            let coeff = (c_spin * env.air_density * profile.area * profile.radius * profile.radius)
                / profile.inertia.max(1e-12);
            omega * (-coeff * v_rel_mag)
        }
        SpinDecayModel::LinearPlusQuadratic {
            alpha_lin,
            beta_quad,
        } => {
            omega * (-(alpha_lin + beta_quad * omega_mag))
        }
    }
}

/// Avalia todas as forças e torques aerodinâmicos de uma bola no passo `dt`
pub fn evaluate_aerodynamics(
    profile: &BallProfile,
    kin: &BallKinematics,
    condition: &mut BallCondition,
    env: &FluidEnvironment,
    dt: f64,
) -> AeroForces {
    let wind = env.wind_at_height(kin.pos.y);
    let v_rel = kin.vel - wind;
    let v_rel_mag = v_rel.length();

    if v_rel_mag < 1e-5 {
        return AeroForces {
            drag_force: DVec3::ZERO,
            magnus_force: DVec3::ZERO,
            wake_force: DVec3::ZERO,
            spin_decay_torque: compute_air_spin_decay_rate(profile, env, 0.0, kin.omega) * profile.inertia,
            reynolds: 0.0,
            spin_ratio: 0.0,
            cd: 0.0,
            cl: 0.0,
        };
    }

    let v_rel_dir = v_rel * (1.0 / v_rel_mag);
    let diameter = 2.0 * profile.radius;
    let reynolds = (env.air_density * v_rel_mag * diameter) / env.dynamic_viscosity;

    // Decomposição crucial do spin:
    // omega_parallel = (omega . v_hat) * v_hat (Gyrospin / rifle spin -> NÃO gera Magnus)
    // omega_perp = omega - omega_parallel      (Sidespin / Topspin / Backspin -> GERA Magnus)
    let omega_parallel = v_rel_dir * kin.omega.dot(v_rel_dir);
    let omega_perp = kin.omega - omega_parallel;

    let omega_mag = kin.omega.length();
    let omega_perp_mag = omega_perp.length();

    let spin_ratio_total = (omega_mag * profile.radius) / v_rel_mag;
    let spin_ratio_perp = (omega_perp_mag * profile.radius) / v_rel_mag;

    let seam_world = kin.world_seam_axis();

    // 1. Arrasto (Drag)
    let cd = compute_drag_coefficient(
        profile,
        condition,
        v_rel_mag,
        reynolds,
        spin_ratio_total,
        v_rel_dir,
        seam_world,
    );
    let q_dyn_area = 0.5 * env.air_density * v_rel_mag * v_rel_mag * profile.area;
    let drag_force = -v_rel_dir * (q_dyn_area * cd);

    // 2. Sustentação Magnus (F_M na direção de omega_perp x v_rel)
    let cl = compute_magnus_coefficient(profile, reynolds, spin_ratio_perp);
    let magnus_dir = omega_perp.cross(v_rel).normalize_or_zero();
    let magnus_force = magnus_dir * (q_dyn_area * cl);

    // 3. Esteira Instável de Baixo Giro (Knuckleball / Float)
    let wake_force = compute_low_spin_wake_force(
        profile,
        kin,
        condition,
        env,
        v_rel,
        v_rel_mag,
        reynolds,
        spin_ratio_total,
        dt,
    );

    // 4. Decaimento de Spin no Ar
    let d_omega_dt = compute_air_spin_decay_rate(profile, env, v_rel_mag, kin.omega);
    let spin_decay_torque = d_omega_dt * profile.inertia;

    AeroForces {
        drag_force,
        magnus_force,
        wake_force,
        spin_decay_torque,
        reynolds,
        spin_ratio: spin_ratio_total,
        cd,
        cl,
    }
}

// ============================================================================
// 6. MODELO ESTRUTURAL DE COMPRESSÃO MÁXIMA E COR EFETIVO (TERMO-PNEUMÁTICO)
// ============================================================================

/// Calcula o COR normal efetivo `e_n` combinando:
/// 1. LUT `cor_vs_speed` da bola na velocidade de impacto normal `v_n_impact`
/// 2. Correção barométrica e térmica (`PneumaticModel`)
/// 3. Umidade e integridade estrutural (`is_dented`)
/// 4. Retenção energética da superfície (`SurfaceMaterial::cor_retention`)
pub fn compute_effective_cor(
    profile: &BallProfile,
    condition: &BallCondition,
    surface: &SurfaceMaterial,
    v_n_impact: f64,
) -> f64 {
    if condition.is_dented {
        // Bola de celuloide/ABS com flambagem plástica perde quase toda a restituição
        return 0.18;
    }

    let base_cor = sample_lut(profile.cor_vs_speed, v_n_impact);

    let (pressure_delta, temp_delta) = match profile.pneumatic {
        PneumaticModel::Pressurized {
            p_nominal_bar,
            cor_pressure_slope,
            temp_cor_slope,
            ..
        } => {
            let dp = (condition.gauge_pressure_bar - p_nominal_bar) * cor_pressure_slope;
            let dt = (condition.temperature_c - 20.0) * temp_cor_slope;
            (dp, dt)
        }
        PneumaticModel::NonPressurized => (0.0, 0.0),
    };

    let moisture_penalty = -0.03 * condition.moisture_ratio;
    let ball_cor = (base_cor + pressure_delta + temp_delta + moisture_penalty).clamp(0.10, 0.96);

    (ball_cor * surface.cor_retention).clamp(0.05, 0.96)
}

/// Estima a deformação estrutural máxima `delta_max` (m) e o pico de força normal `f_peak` (N)
/// durante um impacto normal com energia cinética efetiva `e_kin_normal = 0.5 * m_eff * v_n^2`.
/// Além de fornecer dados físicos exatos (ex: checagem de flambagem da bola de Ping-Pong),
/// alimenta diretamente o Vertex Shader (`BallGpuDeformation`) com `(n, h = R - delta_max)`!
pub fn evaluate_structural_deformation(
    profile: &BallProfile,
    condition: &mut BallCondition,
    m_eff_normal: f64,
    v_n_impact: f64,
) -> (f64, f64) {
    let e_kin = 0.5 * m_eff_normal * v_n_impact * v_n_impact;
    if e_kin <= 1e-9 {
        return (0.0, 0.0);
    }

    match profile.deformation {
        DeformationModel::PneumaticMembrane {
            k_membrane,
            alpha_p,
            exponent,
            ..
        } => {
            // Rigidez efetiva combinando carcaça + pressão manométrica
            let p_ratio = match profile.pneumatic {
                PneumaticModel::Pressurized { p_nominal_bar, .. } if p_nominal_bar > 1e-4 => {
                    (condition.gauge_pressure_bar / p_nominal_bar).max(0.2)
                }
                _ => 1.0,
            };
            let k_eff = k_membrane * (1.0 + alpha_p * (p_ratio - 1.0)).max(0.3);
            // Integral de F = k_eff * delta^n -> E = k_eff * delta^(n+1) / (n+1)
            let n_plus_1 = exponent + 1.0;
            let delta = ((n_plus_1 * e_kin) / k_eff).powf(1.0 / n_plus_1);
            let f_peak = k_eff * delta.powf(exponent);
            (delta.min(profile.max_visual_compression), f_peak)
        }

        DeformationModel::SolidViscoelasticCore {
            k_hertz,
            exponent,
            ..
        } => {
            let n_plus_1 = exponent + 1.0;
            let delta = ((n_plus_1 * e_kin) / k_hertz).powf(1.0 / n_plus_1);
            let f_peak = k_hertz * delta.powf(exponent);
            (delta.min(profile.max_visual_compression), f_peak)
        }

        DeformationModel::ThinShellBuckling {
            k_linear,
            k_cubic,
            buckling_threshold_m,
            ..
        } => {
            // Aproximação analítica de E = 0.5 * k1 * delta^2 + 0.25 * k3 * delta^4
            let delta_lin = (2.0 * e_kin / k_linear).sqrt();
            let f_peak = k_linear * delta_lin + k_cubic * delta_lin.powi(3);
            if delta_lin > buckling_threshold_m {
                // Amassado plástico permanente na casca fina (Ping-Pong)!
                condition.is_dented = true;
            }
            (delta_lin.min(profile.max_visual_compression), f_peak)
        }

        DeformationModel::ElastomerPowerLaw {
            k_ref,
            delta_ref,
            exponent,
            hard_limit_m,
            ..
        } => {
            let k_power = k_ref / delta_ref.powf(exponent - 1.0);
            let n_plus_1 = exponent + 1.0;
            let delta = ((n_plus_1 * e_kin) / k_power)
                .powf(1.0 / n_plus_1)
                .min(hard_limit_m);
            let f_peak = k_power * delta.powf(exponent);
            (delta.min(profile.max_visual_compression), f_peak)
        }
    }
}

// ============================================================================
// 7. SOLVER UNIFICADO DE IMPACTO OBLÍQUO, BIOMECÂNICA DE CHUTE E TORQUE EXCÊNTRICO
// ============================================================================

/// Representa um golpeador articulado (pé, canela, coxa, mão, raquete ou taco)
/// conforme `docs/DOC IMPLEMENTADO - SINTEZE/1 - Principios Fundamentais e Arquitetura/mecanicas_impacto_e_ambiente.md`.
#[derive(Debug, Clone, Copy)]
pub struct ArticulatedStriker {
    /// Ponto exato de impacto na superfície da bola no espaço do mundo (`p`)
    pub contact_point_world: DVec3,
    /// Normal da face do golpeador (`n_pe`). IMPORTANTE: Em chutes de efeito/trivela,
    /// `n_pe` NÃO precisa ser colinear com `(c_bola - p)`, gerando torque normal `b x J_n`!
    pub striker_normal_world: DVec3,
    /// Velocidade linear instantânea do ponto de impacto do membro/raquete (m/s)
    pub striker_velocity: DVec3,
    /// Massa efetiva do membro no golpe (`M_ef`, ex: 0.6 kg criança, 1.8 kg perna solta, 3.2 kg perna travada)
    pub effective_mass_kg: f64,
    /// Rigidez articular do tornozelo/punho (`0.0` = frouxo/amortecido, `1.0` = totalmente travado)
    pub joint_stiffness: f64,
    /// Fator anatômico da zona de contato (ex: Peito do pé = 1.0, Dedão = 0.85, Canela = 0.55)
    pub anatomical_cor_factor: f64,
    /// Coeficiente de atrito da chuteira/borracha de raquete
    pub surface_friction: f64,
    /// Restituição tangencial da cobertura do golpeador (ex: borracha de raquete ITTF = 0.65)
    pub tangential_restitution: f64,
}

/// Resolve um impacto oblíquo geral com:
/// - Superfície estática (`m_other = Infinity`, braço radial `b = -R * n`)
/// - Outra bola (`m_other = m2`, braço radial `b = -R * n`)
/// - Membro/Golpeador articulado (`m_other = M_ef`, braço excêntrico arbitrário `b = p - c`)
///
/// Retorna `(J_normal_vec, J_tangential_vec, delta_max)`.
pub fn resolve_oblique_impact(
    profile: &BallProfile,
    kin: &mut BallKinematics,
    condition: &mut BallCondition,
    gpu_deform: &mut BallGpuDeformation,
    contact_normal: DVec3,        // Unitário apontando PARA DENTRO da bola (empurrando a bola)
    lever_arm_b: DVec3,           // Vetor do centro da bola até o ponto de contato: b = p - c
    collider_point_vel: DVec3,    // Velocidade do ponto de contato no obstáculo/golpeador
    other_inv_mass: f64,          // 0.0 para parede/piso infinito, 1/M_ef para pé/outra bola
    effective_cor_n: f64,         // COR normal já combinado
    mu_s: f64,                    // Atrito estático combinado
    mu_k: f64,                    // Atrito cinético combinado
    e_tangential: f64,            // Restituição elástica tangencial combinada (e_x)
) -> (DVec3, DVec3, f64) {
    let n = contact_normal.normalize_or_zero();

    // Velocidade do ponto periférico da bola: v_p = v_cm + omega x b
    let v_ball_contact = kin.vel + kin.omega.cross(lever_arm_b);
    // Velocidade relativa de impacto no ponto de contato
    let v_rel = v_ball_contact - collider_point_vel;

    // Componente normal de aproximação (negativa quando se aproximam contra a normal `n`)
    let v_rel_n = v_rel.dot(n);
    if v_rel_n >= -1e-6 {
        return (DVec3::ZERO, DVec3::ZERO, 0.0);
    }
    let v_n_approach = -v_rel_n;

    let inv_m_ball = 1.0 / profile.mass;
    let inv_i_ball = 1.0 / profile.inertia;

    // Termo de acoplamento rotacional normal para impacto excêntrico:
    // [(b x n) . (b x n)] / I
    let b_cross_n = lever_arm_b.cross(n);
    let rot_coupling_n = b_cross_n.length_squared() * inv_i_ball;
    let inv_m_eff_n = inv_m_ball + other_inv_mass + rot_coupling_n;
    let m_eff_n = 1.0 / inv_m_eff_n;

    // 1. Impulso Normal (J_n): inclui o braço de alavanca excêntrico!
    let j_n_mag = (1.0 + effective_cor_n) * v_n_approach * m_eff_n;
    let j_n_vec = n * j_n_mag;

    // 2. Deformação estrutural e registro no buffer do Vertex Shader
    let (delta_max, _f_peak) =
        evaluate_structural_deformation(profile, condition, m_eff_n, v_n_approach);
    let radial_dir = (-lever_arm_b).normalize_or_zero();
    let deform_normal = if radial_dir.length_squared() > 0.5 { radial_dir } else { n };
    gpu_deform.register_contact(deform_normal, profile.radius, delta_max);

    // 3. Velocidade relativa tangencial no plano de contato
    let v_rel_t = v_rel - n * v_rel_n;
    let v_t_mag = v_rel_t.length();

    let j_t_vec = if v_t_mag > 1e-7 {
        let t_hat = v_rel_t * (1.0 / v_t_mag);

        // Massa efetiva tangencial: 1 / (1/m_ball + 1/m_other + |(b x t)|^2 / I)
        // Para esfera homogênea com |b| = R perpendicular a t:
        // 1/m + R^2 / (alpha * m * R^2) = (1 + 1/alpha) / m
        // (ex: esfera sólida alpha = 0.4 -> 3.5/m -> m_eff_t = 2/7 m; casca fina alpha = 2/3 -> 2.5/m)
        let b_cross_t = lever_arm_b.cross(t_hat);
        let inv_m_eff_t = inv_m_ball + other_inv_mass + b_cross_t.length_squared() * inv_i_ball;
        let m_eff_t = 1.0 / inv_m_eff_t;

        // Impulso necessário para aderência completa + restituição elástica tangencial (Grip / Reversão de Spin)
        let j_t_stick = (1.0 + e_tangential) * v_t_mag * m_eff_t;
        let j_t_coulomb_max = mu_s * j_n_mag;

        let j_t_mag = if j_t_stick <= j_t_coulomb_max {
            // Regime de ADERÊNCIA / GRIP (bite elástico tangencial: essencial para Superball, Basquete e Tênis)
            j_t_stick
        } else {
            // Regime de DESLIZAMENTO BRUTO (Coulomb cinético limitado para nunca inverter além do físico)
            (mu_k * j_n_mag).min(j_t_stick)
        };

        -t_hat * j_t_mag
    } else {
        DVec3::ZERO
    };

    // 4. Aplicação dos Impulsos Linear e Angular (incluindo Torque Normal Excêntrico b x J_n!)
    let total_impulse = j_n_vec + j_t_vec;
    kin.vel += total_impulse * inv_m_ball;

    // tau * dt = b x (J_n + J_t)
    let angular_impulse = lever_arm_b.cross(total_impulse);
    kin.omega += angular_impulse * inv_i_ball;

    kin.is_sleeping = false;
    (j_n_vec, j_t_vec, delta_max)
}

/// Função especializada de alto nível para aplicar um chute/golpe biomecânico (`ArticulatedStriker`)
pub fn apply_articulated_strike(
    profile: &BallProfile,
    kin: &mut BallKinematics,
    condition: &mut BallCondition,
    gpu_deform: &mut BallGpuDeformation,
    striker: &ArticulatedStriker,
) -> (DVec3, DVec3, f64) {
    let lever_arm_b = striker.contact_point_world - kin.pos;
    let n = striker.striker_normal_world.normalize_or_zero();
    let v_ball_contact = kin.vel + kin.omega.cross(lever_arm_b);
    let v_n_impact = -(v_ball_contact - striker.striker_velocity).dot(n);
    if v_n_impact <= 0.0 {
        return (DVec3::ZERO, DVec3::ZERO, 0.0);
    }

    // Rigidez do tornozelo/articulação modula a retenção elástica entre 0.35 (frouxo) e 0.96 (travado)
    let stiffness_retention = 0.35 + 0.61 * striker.joint_stiffness.clamp(0.0, 1.0);
    let temp_surface = SurfaceMaterial {
        name: "ArticulatedStriker",
        cor_retention: stiffness_retention * striker.anatomical_cor_factor,
        mu_static: striker.surface_friction,
        mu_kinetic: striker.surface_friction * 0.82,
        tangential_retention: 1.0,
        rolling_resistance_mult: 1.0,
    };

    let e_n = compute_effective_cor(profile, condition, &temp_surface, v_n_impact);
    let mu_s = 0.5 * (profile.static_friction_base + striker.surface_friction);
    let mu_k = 0.5 * (profile.kinetic_friction_base + striker.surface_friction * 0.82);
    let e_t = 0.5 * (profile.tangential_restitution + striker.tangential_restitution);
    let other_inv_mass = if striker.effective_mass_kg > 1e-4 {
        1.0 / striker.effective_mass_kg
    } else {
        0.0
    };

    resolve_oblique_impact(
        profile,
        kin,
        condition,
        gpu_deform,
        n,
        lever_arm_b,
        striker.striker_velocity,
        other_inv_mass,
        e_n,
        mu_s,
        mu_k,
        e_t,
    )
}

// ============================================================================
// 8. CCD ANALÍTICO (TIME OF IMPACT EXATO) E SPATIAL HASH GRID O(1)
// ============================================================================

/// Calcula o Time of Impact (TOI) analítico `t* in [0, dt]` entre uma esfera em movimento e um plano.
/// Equação exata de `docs/DOC IMPLEMENTADO - SINTEZE/1 - Principios Fundamentais e Arquitetura/otimizacao_calculos.md`:
/// `t* = (R - (n . x - d)) / (n . v)`
#[inline]
pub fn analytical_toi_sphere_plane(
    pos: DVec3,
    vel: DVec3,
    radius: f64,
    plane: &CollisionPlane,
    dt: f64,
) -> Option<f64> {
    let v_n = plane.normal.dot(vel);
    // Só colide se estiver se movendo contra a normal do plano
    if v_n >= -1e-9 {
        return None;
    }
    let dist_center = plane.normal.dot(pos) - plane.offset;
    let gap = dist_center - radius;

    if gap <= 0.0 {
        // Já está em contato/penetração no início do passo
        return Some(0.0);
    }

    let t_star = -gap / v_n;
    if t_star >= 0.0 && t_star <= dt {
        Some(t_star)
    } else {
        None
    }
}

/// Calcula o Time of Impact (TOI) analítico `t* in [0, dt]` entre duas esferas em movimento:
/// `|(x1 - x2) + (v1 - v2) * t|^2 = (R1 + R2)^2`
#[inline]
pub fn analytical_toi_sphere_sphere(
    p1: DVec3,
    v1: DVec3,
    r1: f64,
    p2: DVec3,
    v2: DVec3,
    r2: f64,
    dt: f64,
) -> Option<f64> {
    let dp = p1 - p2;
    let dv = v1 - v2;
    let r_sum = r1 + r2;

    let b = dp.dot(dv);
    // Se b >= 0, as esferas estão se afastando
    if b >= -1e-9 {
        return None;
    }

    let c = dp.length_squared() - r_sum * r_sum;
    if c <= 0.0 {
        return Some(0.0);
    }

    let a = dv.length_squared();
    if a < 1e-12 {
        return None;
    }

    let disc = b * b - a * c;
    if disc < 0.0 {
        return None;
    }

    let t_star = (-b - disc.sqrt()) / a;
    if t_star >= 0.0 && t_star <= dt {
        Some(t_star)
    } else {
        None
    }
}

/// Spatial Hash Grid 3D uniforme com zero alocação por frame (`docs/DOC IMPLEMENTADO - SINTEZE/1 - Principios Fundamentais e Arquitetura/otimizacao_calculos.md`).
/// Tamanho de célula padrão `0.25m >= D_max` (Basquete = 0.2426m).
pub struct SpatialHashGrid {
    pub inv_cell_size: f64,
    pub buckets: Vec<Vec<usize>>,
    pub num_buckets: usize,
}

impl SpatialHashGrid {
    pub fn new(cell_size: f64, num_buckets: usize) -> Self {
        let mut buckets = Vec::with_capacity(num_buckets);
        for _ in 0..num_buckets {
            buckets.push(Vec::with_capacity(8));
        }
        Self {
            inv_cell_size: 1.0 / cell_size.max(0.05),
            buckets,
            num_buckets,
        }
    }

    #[inline]
    fn hash_coords(&self, ix: i32, iy: i32, iz: i32) -> usize {
        // Primos clássicos de spatial hashing (Teschner et al.)
        let h = (ix as usize).wrapping_mul(73856093)
            ^ (iy as usize).wrapping_mul(19349663)
            ^ (iz as usize).wrapping_mul(83492791);
        h % self.num_buckets
    }

    #[inline]
    pub fn clear(&mut self) {
        for b in &mut self.buckets {
            b.clear();
        }
    }

    #[inline]
    pub fn insert(&mut self, index: usize, pos: DVec3) {
        let ix = (pos.x * self.inv_cell_size).floor() as i32;
        let iy = (pos.y * self.inv_cell_size).floor() as i32;
        let iz = (pos.z * self.inv_cell_size).floor() as i32;
        let bucket = self.hash_coords(ix, iy, iz);
        self.buckets[bucket].push(index);
    }

    /// Coleta candidatos na vizinhança de 3x3x3 células sem alocar memória na heap
    pub fn query_neighbors(&self, pos: DVec3, out_candidates: &mut Vec<usize>) {
        out_candidates.clear();
        let cx = (pos.x * self.inv_cell_size).floor() as i32;
        let cy = (pos.y * self.inv_cell_size).floor() as i32;
        let cz = (pos.z * self.inv_cell_size).floor() as i32;

        for dx in -1..=1 {
            for dy in -1..=1 {
                for dz in -1..=1 {
                    let bucket = self.hash_coords(cx + dx, cy + dy, cz + dz);
                    for &cand in &self.buckets[bucket] {
                        if !out_candidates.contains(&cand) {
                            out_candidates.push(cand);
                        }
                    }
                }
            }
        }
    }
}

// ============================================================================
// 9. TRANSIÇÃO SLIP-TO-ROLL, ROLAMENTO CONTÍNUO E SLEEPING
// ============================================================================

/// Atualiza a dinâmica de contato contínuo no solo (Slip -> Roll, resistência ao rolamento C_rr,
/// decaimento de spin axial "pião" e repouso/sleeping).
pub fn step_ground_rolling_and_sleep(
    profile: &BallProfile,
    kin: &mut BallKinematics,
    condition: &BallCondition,
    surface: &SurfaceMaterial,
    env: &FluidEnvironment,
    dt: f64,
) {
    if !kin.is_grounded {
        return;
    }

    let n = kin.ground_normal;
    // Remove qualquer resíduo de velocidade normal contra o solo
    let v_n = kin.vel.dot(n);
    if v_n < 0.0 {
        kin.vel -= n * v_n;
    }

    let v_tangent = kin.vel - n * kin.vel.dot(n);
    let r_vec = -n * profile.radius;
    // Velocidade de escorregamento no ponto de contato: v_slip = v_t + omega x (-R n)
    let v_slip = v_tangent + kin.omega.cross(r_vec);
    let v_slip_mag = v_slip.length();

    let g_normal = (-env.gravity.dot(n)).max(0.0);
    let normal_load = profile.mass * g_normal;

    let mut in_pure_roll = v_slip_mag <= 1e-5;

    // 1. Sincronização de Escorregamento para Rolamento Puro (Slip -> Roll)
    if v_slip_mag > 1e-5 {
        let slip_dir = v_slip * (1.0 / v_slip_mag);
        let mu_k = 0.5 * (profile.kinetic_friction_base + surface.mu_kinetic);
        // Aceleração no ponto de contato causada pelo atrito cinético: (1 + 1/alpha) * mu_k * g
        let slip_decel = (1.0 + 1.0 / profile.inertia_factor) * mu_k * g_normal;
        let max_dv_slip = slip_decel * dt;

        if v_slip_mag <= max_dv_slip {
            // Atingiu rolamento puro dentro deste passo dt!
            // Fração de perda translacional para uma esfera: 1 / (1 + 1/alpha) = alpha / (1 + alpha)
            // (ex: esfera sólida alpha=0.4 -> perde 0.4/1.4 = 2/7 da velocidade inicial ao entrar em rolamento)
            let linear_correction = v_slip * (1.0 / (1.0 + 1.0 / profile.inertia_factor));
            kin.vel -= linear_correction;
            let v_t_new = kin.vel - n * kin.vel.dot(n);
            // Preserva o spin axial em torno da normal e trava o spin transversal em omega_roll = (n x v) / R
            let omega_axial = n * kin.omega.dot(n);
            let omega_roll = n.cross(v_t_new) * (1.0 / profile.radius);
            kin.omega = omega_roll + omega_axial;
            in_pure_roll = true;
        } else {
            // Ainda escorregando rumo ao rolamento puro
            let f_friction = -slip_dir * (mu_k * normal_load);
            kin.vel += f_friction * (dt / profile.mass);
            let torque = r_vec.cross(f_friction);
            kin.omega += torque * (dt / profile.inertia);
        }
    }

    // 2. Resistência ao Rolamento Contínua (F_rr = C_rr_eff * N)
    let v_t_curr = kin.vel - n * kin.vel.dot(n);
    let speed_t = v_t_curr.length();
    if speed_t > 1e-6 {
        // Bolas pressurizadas com menor pressão têm maior histerese de rolamento
        let pressure_rr_mult = match profile.pneumatic {
            PneumaticModel::Pressurized { p_nominal_bar, .. } if p_nominal_bar > 1e-4 => {
                (p_nominal_bar / condition.gauge_pressure_bar.max(0.15)).powf(0.35)
            }
            _ => 1.0,
        };
        let c_rr = profile.rolling_resistance_base * surface.rolling_resistance_mult * pressure_rr_mult;
        let decel_rr = c_rr * g_normal;
        let aero_drag_decel =
            (0.5 * env.air_density * speed_t * speed_t * profile.area * 0.35) / profile.mass;
        let new_speed = (speed_t - (decel_rr + aero_drag_decel) * dt).max(0.0);
        kin.vel = v_t_curr * (new_speed / speed_t);

        // Se já estava em rolamento puro, mantém omega sincronizado com a desaceleração
        if in_pure_roll {
            let omega_axial = n * kin.omega.dot(n);
            let omega_roll = n.cross(kin.vel) * (1.0 / profile.radius);
            kin.omega = omega_roll + omega_axial;
        }
    }

    // 3. Decaimento de Spin Axial ("Pião" no solo: omega_z)
    let omega_axial_val = kin.omega.dot(n);
    if omega_axial_val.abs() > 1e-5 {
        let sign = omega_axial_val.signum();
        let decayed = (omega_axial_val.abs()
            - profile.axial_spin_decay_ground * surface.mu_kinetic * dt)
            .max(0.0);
        let omega_perp = kin.omega - n * omega_axial_val;
        kin.omega = omega_perp + n * (sign * decayed);
    }

    // 4. Integra posição e rotação no plano de rolamento
    kin.pos += kin.vel * dt;
    kin.rot = kin.rot.integrate_angular_velocity(kin.omega, dt);

    // 5. Critério de Repouso (Sleep Threshold)
    let v_sq = kin.vel.length_squared();
    let w_tangential_sq = (kin.omega.length() * profile.radius).powi(2);
    let thresh_sq = profile.sleep_velocity_threshold * profile.sleep_velocity_threshold * 0.04;
    if v_sq < thresh_sq && w_tangential_sq < thresh_sq {
        kin.vel = DVec3::ZERO;
        kin.omega = DVec3::ZERO;
        kin.is_sleeping = true;
    }
}

// ============================================================================
// 10. LOOP PRINCIPAL DO MOTOR (FIXEDUPDATE + CCD + INTERPOLAÇÃO UPDATE)
// ============================================================================

/// Integra uma única bola em `dt` com CCD analítico contra os planos da sala
pub fn step_single_ball(
    profile: &BallProfile,
    kin: &mut BallKinematics,
    condition: &mut BallCondition,
    gpu_deform: &mut BallGpuDeformation,
    planes: &[CollisionPlane],
    env: &FluidEnvironment,
    dt: f64,
) {
    gpu_deform.decay(profile.radius as f32, dt as f32);

    if kin.is_sleeping {
        return;
    }

    let mut remaining_dt = dt;
    let mut sub_iterations = 0;

    while remaining_dt > 1e-7 && sub_iterations < 6 {
        sub_iterations += 1;

        // 1. Avalia aceleração total (Gravidade + Aerodinâmica completa)
        let aero = evaluate_aerodynamics(profile, kin, condition, env, remaining_dt);
        let total_force = env.gravity * profile.mass
            + aero.drag_force
            + aero.magnus_force
            + aero.wake_force;
        let accel = total_force * (1.0 / profile.mass);
        let alpha = aero.spin_decay_torque * (1.0 / profile.inertia);

        // Previsão de velocidade semi-implícita (Symplectic Euler)
        let vel_pred = kin.vel + accel * remaining_dt;

        // 2. Busca o menor Time of Impact (TOI) analítico contra todos os planos
        let mut earliest_toi = remaining_dt;
        let mut hit_plane_idx: Option<usize> = None;

        for (idx, plane) in planes.iter().enumerate() {
            if let Some(toi) =
                analytical_toi_sphere_plane(kin.pos, vel_pred, profile.radius, plane, remaining_dt)
            {
                if toi < earliest_toi {
                    earliest_toi = toi;
                    hit_plane_idx = Some(idx);
                }
            }
        }

        // 3. Avança a bola até o instante do impacto `earliest_toi` (ou fim do passo)
        kin.vel += accel * earliest_toi;
        kin.omega += alpha * earliest_toi;
        kin.pos += kin.vel * earliest_toi;
        kin.rot = kin.rot.integrate_angular_velocity(kin.omega, earliest_toi);

        // 4. Se houve impacto com parede/piso, resolve colisão oblíqua
        if let Some(p_idx) = hit_plane_idx {
            let plane = &planes[p_idx];
            let n = plane.normal;

            // Corrige penetração numérica residual mantendo centro a >= R do plano
            let dist = n.dot(kin.pos) - plane.offset;
            if dist < profile.radius {
                kin.pos += n * (profile.radius - dist + 1e-6);
            }

            let v_n_approach = (-kin.vel.dot(n)).max(0.0);

            // Transição para contato contínuo no solo quando a velocidade normal é inferior ao limiar de repouso
            if v_n_approach <= profile.sleep_velocity_threshold && n.y > 0.5 {
                kin.vel -= n * kin.vel.dot(n);
                kin.is_grounded = true;
                kin.ground_normal = n;
                step_ground_rolling_and_sleep(
                    profile,
                    kin,
                    condition,
                    &plane.material,
                    env,
                    remaining_dt - earliest_toi,
                );
                break;
            } else {
                kin.is_grounded = false;
                let e_n = compute_effective_cor(profile, condition, &plane.material, v_n_approach);
                let mu_s = 0.5 * (profile.static_friction_base + plane.material.mu_static);
                let mu_k = 0.5 * (profile.kinetic_friction_base + plane.material.mu_kinetic);
                let e_t = profile.tangential_restitution * plane.material.tangential_retention;
                let lever_arm_b = -n * profile.radius;

                resolve_oblique_impact(
                    profile,
                    kin,
                    condition,
                    gpu_deform,
                    n,
                    lever_arm_b,
                    DVec3::ZERO,
                    0.0,
                    e_n,
                    mu_s,
                    mu_k,
                    e_t,
                );
            }
        } else if kin.is_grounded {
            // Se já estava no solo, verifica se permanece apoiada e integra rolamento
            let floor_mat = planes.first().map(|p| &p.material).unwrap_or(&SURFACE_RIGID_CONCRETE);
            step_ground_rolling_and_sleep(profile, kin, condition, floor_mat, env, earliest_toi);
        }

        remaining_dt -= earliest_toi;
    }
}

/// Resolve colisão elástica/oblíqua entre duas bolas `i` e `j` no mundo
pub fn resolve_ball_ball_collision(
    prof_a: &BallProfile,
    kin_a: &mut BallKinematics,
    cond_a: &mut BallCondition,
    gpu_a: &mut BallGpuDeformation,
    prof_b: &BallProfile,
    kin_b: &mut BallKinematics,
    cond_b: &mut BallCondition,
    gpu_b: &mut BallGpuDeformation,
) {
    let dp = kin_a.pos - kin_b.pos;
    let dist = dp.length();
    let r_sum = prof_a.radius + prof_b.radius;
    if dist > r_sum || dist < 1e-9 {
        return;
    }

    let n = dp * (1.0 / dist); // Aponta de B para A
    let overlap = r_sum - dist;

    // Separação posicional proporcional ao inverso da massa
    let inv_ma = 1.0 / prof_a.mass;
    let inv_mb = 1.0 / prof_b.mass;
    let inv_m_sum = inv_ma + inv_mb;
    kin_a.pos += n * (overlap * (inv_ma / inv_m_sum));
    kin_b.pos -= n * (overlap * (inv_mb / inv_m_sum));

    let b_a = -n * prof_a.radius;
    let b_b = n * prof_b.radius;
    let vp_a = kin_a.vel + kin_a.omega.cross(b_a);
    let vp_b = kin_b.vel + kin_b.omega.cross(b_b);
    let v_rel = vp_a - vp_b;
    let v_rel_n = v_rel.dot(n);
    if v_rel_n >= 0.0 {
        return;
    }

    let v_n_impact = -v_rel_n;
    let dummy_surface = SURFACE_RIGID_CONCRETE;
    let ea = compute_effective_cor(prof_a, cond_a, &dummy_surface, v_n_impact);
    let eb = compute_effective_cor(prof_b, cond_b, &dummy_surface, v_n_impact);
    let e_comb = 0.5 * (ea + eb);

    let mu_k = 0.5 * (prof_a.kinetic_friction_base + prof_b.kinetic_friction_base);
    let m_eff_n = 1.0 / inv_m_sum;
    let j_n_mag = (1.0 + e_comb) * v_n_impact * m_eff_n;
    let j_n_vec = n * j_n_mag;

    let v_rel_t = v_rel - n * v_rel_n;
    let j_t_vec = if v_rel_t.length() > 1e-6 {
        -v_rel_t.normalize_or_zero() * (mu_k * j_n_mag)
    } else {
        DVec3::ZERO
    };

    let j_total = j_n_vec + j_t_vec;
    kin_a.vel += j_total * inv_ma;
    kin_b.vel -= j_total * inv_mb;
    kin_a.omega += b_a.cross(j_total) * (1.0 / prof_a.inertia);
    kin_b.omega -= b_b.cross(j_total) * (1.0 / prof_b.inertia);
    kin_a.is_sleeping = false;
    kin_b.is_sleeping = false;

    let (da, _) = evaluate_structural_deformation(prof_a, cond_a, m_eff_n, v_n_impact);
    let (db, _) = evaluate_structural_deformation(prof_b, cond_b, m_eff_n, v_n_impact);
    gpu_a.register_contact(n, prof_a.radius, da);
    gpu_b.register_contact(-n, prof_b.radius, db);
}

/// Interpola a posição e orientação de `f64` (`FixedUpdate`) para `f32` (`Update` / Render)
/// usando `overstep_fraction` (`alpha in [0.0, 1.0]`), conforme `docs/DOC IMPLEMENTADO - SINTEZE/1 - Principios Fundamentais e Arquitetura/otimizacao_calculos.md`.
#[inline]
pub fn interpolate_render_transform(
    kin: &BallKinematics,
    overstep_alpha: f64,
) -> ([f32; 3], [f32; 4]) {
    let p = kin.prev_pos.lerp(kin.pos, overstep_alpha);
    // Interpolação linear normalizada de quatérnions (NLERP: exata para pequenos ângulos entre ticks)
    let dot = kin.prev_rot.x * kin.rot.x
        + kin.prev_rot.y * kin.rot.y
        + kin.prev_rot.z * kin.rot.z
        + kin.prev_rot.w * kin.rot.w;
    let sign = if dot < 0.0 { -1.0 } else { 1.0 };
    let q = DQuat {
        x: kin.prev_rot.x + (kin.rot.x * sign - kin.prev_rot.x) * overstep_alpha,
        y: kin.prev_rot.y + (kin.rot.y * sign - kin.prev_rot.y) * overstep_alpha,
        z: kin.prev_rot.z + (kin.rot.z * sign - kin.prev_rot.z) * overstep_alpha,
        w: kin.prev_rot.w + (kin.rot.w * sign - kin.prev_rot.w) * overstep_alpha,
    }
    .normalize();

    (
        [p.x as f32, p.y as f32, p.z as f32],
        [q.x as f32, q.y as f32, q.z as f32, q.w as f32],
    )
}
```

---

## 3. Shader WGSL Unificado de Deformação nos Vértices e Texturas Procedurais Sem UV (`ball_shader.wgsl`)

Seguindo exatamente `docs/DOC IMPLEMENTADO - SINTEZE/1 - Principios Fundamentais e Arquitetura/otimizacao_texturas.md`, o shader abaixo consome os `contact_planes` gerados por `BallGpuDeformation` para achatar a bola em até 4 direções simultâneas no **Vertex Shader** (mantendo 100% de *GPU Instancing*) e desenha os padrões no **Fragment Shader** usando apenas o vetor unitário local $\hat{p} = \text{normalize}(P_{\text{local}})$:

```wgsl
// ============================================================================
// UNIFORMS POR INSTÂNCIA / BOLA (Alinhado com BallGpuDeformation)
// ============================================================================
struct BallShaderUniforms {
    // Até 4 planos de contato no espaço do mundo: xyz = normal, w = h = R - delta
    contact_planes: array<vec4<f32>, 4>,
    // x = radius (R), y = category_id (0..10), z = bulge_factor (nu ~ 0.35), w = is_dented
    ball_params: vec4<f32>,
    base_color: vec4<f32>,
    seam_color: vec4<f32>,
};

@group(2) @binding(0)
var<uniform> ball: BallShaderUniforms;

struct VertexInput {
    @location(0) position: vec3<f32>,
    @location(1) normal: vec3<f32>,
};

struct VertexOutput {
    @builtin(position) clip_position: vec4<f32>,
    @location(0) local_unit_pos: vec3<f32>,
    @location(1) world_normal: vec3<f32>,
};

// ============================================================================
// 1. VERTEX SHADER: DEFORMAÇÃO MULTIDIRECIONAL (SQUASH + BULGE POISSON)
// ============================================================================
fn deform_ball_vertex(world_offset_from_center: vec3<f32>) -> vec3<f32> {
    var v = world_offset_from_center;
    let r = ball.ball_params.x;
    let bulge_nu = ball.ball_params.z;

    for (var i = 0u; i < 4u; i = i + 1u) {
        let plane = ball.contact_planes[i];
        let n = plane.xyz;
        let h = plane.w; // h = R - delta

        if (h < r - 0.0001) {
            // Distância projetada na direção da superfície de contato (-n)
            let d = dot(v, -n);
            if (d > h) {
                let penet = d - h;
                // Achata o vértice exatamente no plano de contato
                v = v + n * penet;
                // Expansão lateral (efeito Poisson / Bulge) preservando volume aparente
                let tangent_vec = v - (-n) * dot(v, -n);
                let t_len = length(tangent_vec);
                if (t_len > 0.0001) {
                    v = v + (tangent_vec / t_len) * (penet * bulge_nu);
                }
            }
        }
    }
    return v;
}

// ============================================================================
// 2. FRAGMENT SHADER: TEXTURAS PROCEDURAIS 3D SEM COSTURA UV
// ============================================================================
fn basketball_8_panels_sdf(p: vec3<f32>) -> f32 {
    // 2 planos meridianos ortogonais + curva oval característica do basquete
    let d_equator = abs(p.y);
    let d_meridian = abs(p.x);
    let oval = abs(abs(p.z) - 0.42 - 0.35 * p.x * p.x);
    let d_seam = min(min(d_equator, d_meridian), oval);
    return smoothstep(0.012, 0.020, d_seam);
}

fn tennis_baseball_seam_sdf(p: vec3<f32>, width: f32) -> f32 {
    // Curva paramétrica de esfera em sela (equação implícita: x^2 - y^2 = k * z)
    let curve = abs(p.x * p.x - p.y * p.y - 0.85 * p.z);
    return smoothstep(width, width + 0.015, curve);
}

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    // Vetor unitário cravado na superfície da esfera no espaço do objeto (Gira com Transform.rotation!)
    let p = normalize(in.local_unit_pos);
    let category_id = u32(ball.ball_params.y + 0.5);

    var mask = 1.0;
    if (category_id == 2u) {
        // Basquete: 8 gomos + canais pretos
        mask = basketball_8_panels_sdf(p);
    } else if (category_id == 5u || category_id == 8u || category_id == 9u) {
        // Tênis, Beisebol ou Softbol: costura em sela
        mask = tennis_baseball_seam_sdf(p, 0.035);
    }

    let color = mix(ball.seam_color.rgb, ball.base_color.rgb, mask);
    return vec4<f32>(color, 1.0);
}
```

---

## 4. Suíte de Testes de Validação e Calibração Física (`#[cfg(test)]`)

Abaixo estão os testes automatizados prontos para rodar com `cargo test`, validando os 4 benchmarks obrigatórios (Queda Vertical / COR, Impacto Oblíquo com Reversão de Spin da Superball, Voo Aerodinâmico Magnus/Reverse-Magnus/Flambagem de Ping-Pong e Chute Excêntrico com Braço de Alavanca $\vec{b}$) sobre as **11 bolas canônicas**:

```rust
#[cfg(test)]
mod tests {
    use super::*;

    /// TESTE 1: Queda livre vertical de 2.54m (100 polegadas) ou 1.80m para todas as 11 bolas canônicas
    #[test]
    fn test_all_11_balls_vertical_drop_rebound() {
        let env = FluidEnvironment {
            air_density: 0.0, // Vácuo para isolar puramente o COR mecânico de impacto
            ..Default::default()
        };
        let drop_height = 1.80; // 1.80 m
        let impact_speed = (2.0 * 9.80665 * drop_height).sqrt(); // ~5.94 m/s

        for (idx, profile) in ALL_CANONICAL_BALLS.iter().enumerate() {
            let mut kin = BallKinematics::new(
                DVec3::new(0.0, profile.radius, 0.0),
                DVec3::new(0.0, -impact_speed, 0.0),
                DVec3::ZERO,
            );
            let mut cond = BallCondition::from_profile(idx, 42);
            let mut gpu = BallGpuDeformation::default();

            let e_n = compute_effective_cor(profile, &cond, &SURFACE_RIGID_CONCRETE, impact_speed);
            resolve_oblique_impact(
                profile,
                &mut kin,
                &mut cond,
                &mut gpu,
                DVec3::Y,
                DVec3::new(0.0, -profile.radius, 0.0),
                DVec3::ZERO,
                0.0,
                e_n,
                profile.static_friction_base,
                profile.kinetic_friction_base,
                profile.tangential_restitution,
            );

            let rebound_height = (kin.vel.y * kin.vel.y) / (2.0 * env.gravity.y.abs());
            let expected_height = drop_height * e_n * e_n;
            assert!(
                (rebound_height - expected_height).abs() < 1e-4,
                "Falha na bola {}: altura obtida = {:.4}m, esperada = {:.4}m",
                profile.name,
                rebound_height,
                expected_height
            );
            // Verifica que o Futsal (espuma PU) quica substancialmente menos que o Futebol de Campo e a Superball
            if profile.category == BallCategory::Futsal {
                assert!(rebound_height >= 0.50 && rebound_height <= 0.72);
            }
            if profile.category == BallCategory::SuperBall {
                assert!(rebound_height >= 1.35);
            }
        }
    }

    /// TESTE 2: Impacto oblíquo da Superball (Reversão de Spin por alta restituição tangencial e_x = 0.60)
    #[test]
    fn test_superball_tangential_grip_and_spin_reversal() {
        let profile = &CANONICAL_SUPERBALL;
        let mut kin = BallKinematics::new(
            DVec3::new(0.0, profile.radius, 0.0),
            DVec3::new(4.0, -6.0, 0.0),
            DVec3::new(0.0, 0.0, 120.0), // Backspin forte entrando no piso
        );
        let mut cond = BallCondition::from_profile(10, 7);
        let mut gpu = BallGpuDeformation::default();

        let e_n = compute_effective_cor(profile, &cond, &SURFACE_RIGID_CONCRETE, 6.0);
        resolve_oblique_impact(
            profile,
            &mut kin,
            &mut cond,
            &mut gpu,
            DVec3::Y,
            DVec3::new(0.0, -profile.radius, 0.0),
            DVec3::ZERO,
            0.0,
            e_n,
            profile.static_friction_base,
            profile.kinetic_friction_base,
            profile.tangential_restitution,
        );

        // O sinal de omega.z deve inverter após o quique devido ao bite elástico tangencial!
        assert!(
            kin.omega.z < 0.0,
            "Superball deveria inverter o sentido do spin no quique, mas omega.z = {}",
            kin.omega.z
        );
    }

    /// TESTE 3: Chute Excêntrico (Trivela) - Força Normal fora de centro gera Spin lateral mesmo sem atrito!
    #[test]
    fn test_eccentric_kick_lever_arm_normal_torque() {
        let profile = &CANONICAL_FOOTBALL;
        let mut kin = BallKinematics::new(DVec3::new(0.0, 0.11, 0.0), DVec3::ZERO, DVec3::ZERO);
        let mut cond = BallCondition::from_profile(0, 99);
        let mut gpu = BallGpuDeformation::default();

        // Ponto de contato deslocado 5 cm para a direita (+X), mas o pé bate para a frente (+Z)
        // com uma normal inclinada que NÃO passa pelo centro da bola!
        let striker = ArticulatedStriker {
            contact_point_world: DVec3::new(0.05, 0.11, -0.098),
            striker_normal_world: DVec3::new(0.0, 0.15, 0.988).normalize_or_zero(),
            striker_velocity: DVec3::new(0.0, 3.0, 26.0),
            effective_mass_kg: 2.4, // Perna adulta firme
            joint_stiffness: 0.90,  // Tornozelo travado
            anatomical_cor_factor: 1.0,
            surface_friction: 0.0,  // Zero atrito para provar que b x J_n sozinho gera spin!
            tangential_restitution: 0.0,
        };

        apply_articulated_strike(profile, &mut kin, &mut cond, &mut gpu, &striker);

        assert!(kin.vel.z > 20.0, "Velocidade de lançamento insuficiente: {}", kin.vel.z);
        assert!(
            kin.omega.y.abs() > 15.0,
            "Torque normal excêntrico (b x J_n) deveria gerar forte sidespin mesmo com mu = 0, mas omega.y = {}",
            kin.omega.y
        );
    }

    /// TESTE 4: Flambagem Plástica (Amassado) da Bola de Ping-Pong em Impacto Violento
    #[test]
    fn test_pingpong_shell_buckling_dent() {
        let profile = &CANONICAL_PINGPONG;
        let mut kin = BallKinematics::new(
            DVec3::new(0.0, profile.radius, 0.0),
            DVec3::new(0.0, -28.0, 0.0), // Smash violento direto contra parede rígida
            DVec3::ZERO,
        );
        let mut cond = BallCondition::from_profile(6, 123);
        let mut gpu = BallGpuDeformation::default();

        let e_n = compute_effective_cor(profile, &cond, &SURFACE_RIGID_CONCRETE, 28.0);
        resolve_oblique_impact(
            profile,
            &mut kin,
            &mut cond,
            &mut gpu,
            DVec3::Y,
            DVec3::new(0.0, -profile.radius, 0.0),
            DVec3::ZERO,
            0.0,
            e_n,
            profile.static_friction_base,
            profile.kinetic_friction_base,
            profile.tangential_restitution,
        );

        assert!(
            cond.is_dented,
            "Bola de Ping-Pong deveria sofrer flambagem (is_dented = true) após impacto de 28 m/s contra concreto!"
        );
    }
}
```



