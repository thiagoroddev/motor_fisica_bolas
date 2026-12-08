//! Fronteiras cinemáticas 3D do passo de cena (TASK-RF-029, DIR-ADR-006-01).
//!
//! Paredes e peças com movimento prescrito: não recebem reação e não cedem ao impacto, como os
//! atuadores do carrinho (DIR-ADR-004-01). A bola encosta nelas pelo mesmo contato contínuo do
//! solver; aqui ficam só a geometria e a velocidade da superfície no ponto de contato.
//! - `CascaEsferica`: o interior de uma esfera, com a zona de trás (atrás da emenda) girando em
//!   torno do eixo.
//! - `JanelaPlana`: plano fixo que fecha a frente.
//! - `Rotor`: corpo que gira em torno de um eixo qualquer, com formas de caixa arredondada (cápsulas
//!   e placas) reaproveitadas do `body_contact`. Com giro zero, serve de estrutura fixa.
//!
//! Da TASK-RF-031 (DIR-ADR-007-01), para a carga pelos tubos e a saída das bolas:
//! - `Tambor`: interior de um tambor (perfil de revolução à frente, meia esfera atrás e a janela da
//!   frente), com furos verticais na faixa.
//! - `TuboVertical`: furo cilíndrico de eixo vertical e altura finita. É dono da beira do furo: a
//!   bola que sai pela ponta encosta na aresta, e a parede vizinha (tambor ou placa) se cala ali.
//! - `Placa`: face horizontal de um lado só, retangular, com um furo opcional e liga-desliga
//!   (travas e comportas).
//! - `Movel`: translação prescrita, que desloca tubos e furos de placas (a gaveta da captura).
//!
//! O tempo `tau` dos métodos conta a partir do começo do subpasso: o rotor está em `angulo` no
//! começo e anda `giro * tau` dentro dele. Assim cada ilha da cena enxerga a mesma pose no mesmo
//! instante, qualquer que seja a ordem em que as ilhas são integradas.

use super::body_contact::{rounded_box_hit, RoundedBox};
use super::math::{det, DQuat, DVec3};
use super::solver::SurfaceMaterial;

/// Toque da bola numa fronteira.
#[derive(Debug, Clone, Copy)]
pub struct Toque {
    /// Normal da superfície, apontando para a bola
    pub normal: DVec3,
    /// Penetração da bola na superfície (m); positiva em contato
    pub profundidade: f64,
    /// Ponto da superfície sob a bola, no mundo
    pub ponto: DVec3,
    /// Velocidade da superfície nesse ponto (m/s)
    pub velocidade: DVec3,
    /// Velocidade angular da superfície (rad/s), para o freio de rolamento relativo
    pub giro: DVec3,
    pub material: SurfaceMaterial,
}

/// Profundidade devolvida quando a forma não vale para a posição da bola (furo, outro lado).
pub const SEM_TOQUE: f64 = -1.0e3;

/// Zonas de uma cena com tambor: a fase larga só confere as formas da zona em que a bola está.
pub const ZONA_CAMARA: u8 = 1;
pub const ZONA_TUBOS: u8 = 2;
pub const ZONA_SAIDA: u8 = 4;
/// Calha frontal, pino-trava e caixa em zigue-zague: estritamente abaixo do fundo da câmara.
pub const ZONA_CALHA: u8 = 8;
pub const ZONA_TODAS: u8 = 15;

fn toque_nulo(material: SurfaceMaterial) -> Toque {
    Toque {
        normal: DVec3::Y,
        profundidade: SEM_TOQUE,
        ponto: DVec3::ZERO,
        velocidade: DVec3::ZERO,
        giro: DVec3::ZERO,
        material,
    }
}

/// Interior de uma esfera. A zona com coordenada axial abaixo de `emenda` gira a `giro_tras`
/// rad/s em torno de `eixo`; o resto é fixo.
#[derive(Debug, Clone, Copy)]
pub struct CascaEsferica {
    pub centro: DVec3,
    pub raio: f64,
    /// Eixo de giro unitário, apontando para a frente
    pub eixo: DVec3,
    /// Coordenada axial da emenda, a partir do centro (m)
    pub emenda: f64,
    /// Velocidade angular da zona de trás, com sinal, em torno de `eixo` (rad/s)
    pub giro_tras: f64,
    pub material: SurfaceMaterial,
}

impl CascaEsferica {
    pub fn toque(&self, bola: DVec3, raio_bola: f64) -> Toque {
        let d = bola - self.centro;
        let dist = d.length();
        let direcao = if dist > 1e-12 { d * (1.0 / dist) } else { -DVec3::Y };
        let ponto = self.centro + direcao * self.raio;
        let (velocidade, giro) = if (ponto - self.centro).dot(self.eixo) < self.emenda {
            let w = self.eixo * self.giro_tras;
            (w.cross(ponto - self.centro), w)
        } else {
            (DVec3::ZERO, DVec3::ZERO)
        };
        Toque {
            normal: -direcao,
            profundidade: dist + raio_bola - self.raio,
            ponto,
            velocidade,
            giro,
            material: self.material,
        }
    }
}

/// Plano fixo; `normal` aponta para o lado onde as bolas ficam.
#[derive(Debug, Clone, Copy)]
pub struct JanelaPlana {
    pub ponto: DVec3,
    pub normal: DVec3,
    pub material: SurfaceMaterial,
}

impl JanelaPlana {
    pub fn toque(&self, bola: DVec3, raio_bola: f64) -> Toque {
        let altura = (bola - self.ponto).dot(self.normal);
        Toque {
            normal: self.normal,
            profundidade: raio_bola - altura,
            ponto: bola - self.normal * altura,
            velocidade: DVec3::ZERO,
            giro: DVec3::ZERO,
            material: self.material,
        }
    }
}

/// Corpo que gira em torno de um eixo pela `origem`, com formas descritas no ângulo zero.
#[derive(Debug, Clone)]
pub struct Rotor {
    pub nome: &'static str,
    pub origem: DVec3,
    /// Eixo de giro unitário
    pub eixo: DVec3,
    /// Ângulo no começo do subpasso (rad)
    pub angulo: f64,
    /// Velocidade angular com sinal, em torno de `eixo` (rad/s)
    pub giro: f64,
    pub formas: Vec<RoundedBox>,
    /// Zonas em que as formas valem (`ZONA_TODAS` fora do globo)
    pub zona: u8,
}

impl Rotor {
    /// Rotação do corpo `tau` segundos depois do começo do subpasso.
    pub fn rotacao(&self, tau: f64) -> DQuat {
        if self.giro == 0.0 && self.angulo == 0.0 {
            return DQuat::IDENTITY;
        }
        DQuat::from_axis_angle(self.eixo, self.angulo + self.giro * tau)
    }

    pub fn toque(&self, forma: usize, bola: DVec3, raio_bola: f64, tau: f64) -> Toque {
        self.toque_com_rotacao(forma, self.rotacao(tau), bola, raio_bola)
    }

    /// Igual a `toque`, usando uma rotação já pré-calculada para este `tau`.
    #[inline]
    pub fn toque_com_rotacao(&self, forma: usize, q: DQuat, bola: DVec3, raio_bola: f64) -> Toque {
        let local = q.conjugate().mul_vec3(bola - self.origem);
        let (normal, profundidade, ponto_local) = rounded_box_hit(&self.formas[forma], local, raio_bola);
        let ponto = self.origem + q.mul_vec3(ponto_local);
        let w = self.eixo * self.giro;
        Toque {
            normal: q.mul_vec3(normal),
            profundidade,
            ponto,
            velocidade: w.cross(ponto - self.origem),
            giro: w,
            material: self.formas[forma].material,
        }
    }

    /// Centro da forma no mundo e o raio da esfera que a envolve, `tau` segundos depois do começo
    /// do subpasso. Serve à fase larga.
    pub fn esfera_envolvente(&self, forma: usize, tau: f64) -> (DVec3, f64) {
        self.esfera_envolvente_com_rotacao(forma, self.rotacao(tau))
    }

    /// Igual a `esfera_envolvente`, usando uma rotação já pré-calculada para este `tau`.
    #[inline]
    pub fn esfera_envolvente_com_rotacao(&self, forma: usize, q: DQuat) -> (DVec3, f64) {
        let f = &self.formas[forma];
        (self.origem + q.mul_vec3(f.center), f.half_extents.length() + f.rounding)
    }

    /// Avança o ângulo ao fim do subpasso.
    pub fn avancar(&mut self, dt: f64) {
        self.angulo = (self.angulo + self.giro * dt).rem_euclid(std::f64::consts::TAU);
    }
}


/// Furo de eixo vertical na parede do tambor.
#[derive(Debug, Clone, Copy)]
pub struct FuroVertical {
    /// Eixo do furo no referencial do tambor (m)
    pub x: f64,
    pub z: f64,
    pub raio: f64,
    /// +1 no alto do tambor (tubos de carga), -1 no fundo (saída)
    pub lado: f64,
}

/// Interior de um tambor de eixo +z: perfil de revolução até a janela em `frente_z` e meia
/// esfera atrás do centro.
#[derive(Debug, Clone)]
pub struct Tambor {
    pub centro: DVec3,
    pub raio: f64,
    pub perfil: PerfilFrontal,
    /// Posição axial da janela plana da frente (m)
    pub frente_z: f64,
    /// Velocidade angular da parede de trás, em torno de +z (rad/s); zero se é fixa
    pub giro_tras: f64,
    pub furos: Vec<FuroVertical>,
    pub material: SurfaceMaterial,
}

/// Meridiana frontal: três pontos (z, raio), com o maior raio junto à saída.
/// Os dois trechos são superfícies de revolução; a normal inclui a inclinação axial.
#[derive(Debug, Clone, Copy, serde::Deserialize)]
pub struct PerfilFrontal {
    pub pontos: [[f64; 2]; 3],
}

impl PerfilFrontal {
    pub fn raio_em(&self, z: f64) -> f64 {
        let ([z0, r0], [zp, rp], [zb, rb]) = (self.pontos[0], self.pontos[1], self.pontos[2]);
        if z <= zp {
            let dz = (zp - z0).max(1e-9);
            let u = ((z - z0) / dz).clamp(0.0, 1.0);
            rp - (rp - r0) * det::powi(1.0 - u, 2)
        } else {
            let dz = (zb - zp).max(1e-9);
            let v = ((z - zp) / dz).clamp(0.0, 1.0);
            rp - (rp - rb) * det::powi(v, 2)
        }
    }

    pub fn inclinacao_em(&self, z: f64) -> f64 {
        let ([z0, r0], [zp, rp], [zb, rb]) = (self.pontos[0], self.pontos[1], self.pontos[2]);
        if z <= zp {
            let dz = (zp - z0).max(1e-9);
            let u = ((z - z0) / dz).clamp(0.0, 1.0);
            2.0 * (rp - r0) * (1.0 - u) / dz
        } else {
            let dz = (zb - zp).max(1e-9);
            let v = ((z - zp) / dz).clamp(0.0, 1.0);
            -2.0 * (rp - rb) * v / dz
        }
    }

    fn curvatura_em(&self, z: f64) -> f64 {
        let ([z0, r0], [zp, rp], [zb, rb]) = (self.pontos[0], self.pontos[1], self.pontos[2]);
        if z <= zp {
            let dz = (zp - z0).max(1e-9);
            -2.0 * (rp - r0) / (dz * dz)
        } else {
            let dz = (zb - zp).max(1e-9);
            -2.0 * (rp - rb) / (dz * dz)
        }
    }

    fn mais_proximo(&self, raio: f64, z: f64) -> (f64, f64) {
        let (z0, zb) = (self.pontos[0][0], self.pontos[2][0]);
        let mut zc = z.clamp(z0, zb);
        for _ in 0..4 {
            let r = self.raio_em(zc);
            let dr = self.inclinacao_em(zc);
            let d2r = self.curvatura_em(zc);
            let grad = (r - raio) * dr + (zc - z);
            let hess = (1.0 + dr * dr + (r - raio) * d2r).max(0.5);
            zc = (zc - grad / hess).clamp(z0, zb);
        }
        (self.raio_em(zc), zc)
    }
}

impl Tambor {
    /// Parede curva (faixa e meia esfera). Cala-se nos furos e para a bola cujo centro já passou
    /// da parede (ela está num tubo ou na saída).
    pub fn toque_parede(&self, bola: DVec3, raio_bola: f64) -> Toque {
        let d = bola - self.centro;
        if d.z >= 0.0 {
            let radial = det::hypot(d.x, d.y);
            if radial > self.perfil.raio_em(d.z) { return toque_nulo(self.material); }
            let direcao = if radial > 1e-12 { DVec3::new(d.x / radial, d.y / radial, 0.0) } else { -DVec3::Y };
            let (r, z) = self.perfil.mais_proximo(radial, d.z);
            let local = direcao * r + DVec3::Z * z;
            for f in &self.furos {
                // Cala a parede do tambor tanto quando a projeção radial cai no furo quanto
                // enquanto o centro da bola atravessa a projeção cilíndrica vertical do furo
                // (nos tubos laterais inclinados, a projeção radial desloca-se para fora do furo
                // antes da bola sair do tubo; o `TuboVertical` é o dono da beira do furo).
                if local.y * f.lado > 0.0
                    && (det::hypot(local.x - f.x, local.z - f.z) < f.raio
                        || det::hypot(d.x - f.x, d.z - f.z) < f.raio)
                {
                    return toque_nulo(self.material);
                }
            }
            let v = d - local;
            let distancia = v.length();
            return Toque {
                normal: if distancia > 1e-12 { v * (1.0 / distancia) } else { -direcao },
                profundidade: raio_bola - distancia,
                ponto: self.centro + local,
                velocidade: DVec3::ZERO, giro: DVec3::ZERO, material: self.material,
            };
        }
        let (base, radial) = if d.z >= 0.0 {
            (DVec3::new(0.0, 0.0, d.z), DVec3::new(d.x, d.y, 0.0))
        } else {
            (DVec3::ZERO, d)
        };
        let dist = radial.length();
        if dist > self.raio {
            return toque_nulo(self.material);
        }
        let direcao = if dist > 1e-12 { radial * (1.0 / dist) } else { -DVec3::Y };
        let local = base + direcao * self.raio;
        if d.z >= 0.0 {
            for f in &self.furos {
                // Cala a parede do tambor tanto quando a projeção radial cai no furo quanto
                // enquanto o centro da bola atravessa a projeção cilíndrica vertical do furo
                // (nos tubos laterais inclinados, a projeção radial desloca-se para fora do furo
                // antes da bola sair do tubo; o `TuboVertical` é o dono da beira do furo).
                if local.y * f.lado > 0.0
                    && (det::hypot(local.x - f.x, local.z - f.z) < f.raio
                        || det::hypot(d.x - f.x, d.z - f.z) < f.raio)
                {
                    return toque_nulo(self.material);
                }
            }
        }
        let ponto = self.centro + local;
        let (velocidade, giro) = if d.z < 0.0 && self.giro_tras != 0.0 {
            let w = DVec3::Z * self.giro_tras;
            (w.cross(local), w)
        } else {
            (DVec3::ZERO, DVec3::ZERO)
        };
        Toque {
            normal: -direcao,
            profundidade: dist + raio_bola - self.raio,
            ponto,
            velocidade,
            giro,
            material: self.material,
        }
    }

    /// Janela plana da frente; só vale para a bola dentro do raio do tambor.
    pub fn toque_frente(&self, bola: DVec3, raio_bola: f64) -> Toque {
        let d = bola - self.centro;
        if det::hypot(d.x, d.y) > self.perfil.raio_em(self.frente_z) {
            return toque_nulo(self.material);
        }
        let altura = self.frente_z - d.z;
        Toque {
            normal: -DVec3::Z,
            profundidade: raio_bola - altura,
            ponto: bola + DVec3::Z * altura,
            velocidade: DVec3::ZERO,
            giro: DVec3::ZERO,
            material: self.material,
        }
    }

    /// Zonas em que a bola está: dentro do tambor, acima dele (tubos), na saída (catraca) ou
    /// abaixo do fundo (calha, pino e zigue-zague). Perto da parede a bola fica em duas zonas,
    /// para enxergar as beiras dos furos.
    pub fn zona(&self, bola: DVec3) -> u8 {
        let d = bola - self.centro;
        let ao_eixo = det::hypot(d.x, d.y);
        let mut zona = 0;
        if ao_eixo <= self.raio + 0.03 {
            zona |= ZONA_CAMARA;
        }
        if ao_eixo >= self.raio - 0.06 {
            zona |= if d.y > 0.0 { ZONA_TUBOS } else { ZONA_SAIDA };
        }
        if d.y < -(self.raio - 0.01) {
            zona |= ZONA_CALHA;
        }
        zona
    }
}

/// Altura da ponta de um tubo: fixa, ou acompanhando a parede de um tambor (o tubo é cortado
/// rente à faixa cilíndrica, por cima ou por baixo).
#[derive(Debug, Clone, Copy)]
pub enum Limite {
    Fixo(f64),
    /// Altura da parede: `centro_y + sinal * raiz(raio² - (x - centro_x)²)`
    Parede { centro_x: f64, centro_y: f64, raio: f64, sinal: f64 },
    Perfil { centro: DVec3, perfil: PerfilFrontal, sinal: f64 },
}

impl Limite {
    fn altura(&self, x: f64, z: f64) -> f64 {
        match *self {
            Limite::Fixo(y) => y,
            Limite::Parede { centro_x, centro_y, raio, sinal } => {
                let dx = x - centro_x;
                centro_y + sinal * (raio * raio - dx * dx).max(0.0).sqrt()
            }
            Limite::Perfil { centro, perfil, sinal } => {
                let r = perfil.raio_em(z - centro.z);
                centro.y + sinal * (r * r - det::powi(x - centro.x, 2)).max(0.0).sqrt()
            }
        }
    }
}

/// Translação prescrita de uma peça (a gaveta da captura). A velocidade vale o subpasso inteiro.
#[derive(Debug, Clone, Copy, Default)]
pub struct Movel {
    pub deslocamento: DVec3,
    pub velocidade: DVec3,
}

impl Movel {
    fn em(&self, tau: f64) -> DVec3 {
        self.deslocamento + self.velocidade * tau
    }
}

/// Furo cilíndrico de eixo vertical, da `base` ao `topo`, no mundo. A bola fica dentro dele; fora
/// do trecho, ela encosta na aresta da ponta mais próxima.
#[derive(Debug, Clone, Copy)]
pub struct TuboVertical {
    pub nome: &'static str,
    /// Eixo do tubo (m), antes do deslocamento do móvel
    pub x: f64,
    pub z: f64,
    pub raio: f64,
    pub base: Limite,
    pub topo: Limite,
    /// Índice do móvel que carrega o tubo
    pub movel: Option<usize>,
    pub zona: u8,
    pub material: SurfaceMaterial,
}

impl TuboVertical {
    fn toque(&self, bola: DVec3, raio_bola: f64, movel: Movel, tau: f64) -> Toque {
        let desloc = movel.em(tau);
        let (ax, az) = (self.x + desloc.x, self.z + desloc.z);
        let (dx, dz) = (bola.x - ax, bola.z - az);
        let d = det::hypot(dx, dz);
        if d < 1e-9 {
            return toque_nulo(self.material);
        }
        let (ux, uz) = (dx / d, dz / d);
        let (px, pz) = (ax + ux * self.raio, az + uz * self.raio);
        let (y_base, y_topo) = (self.base.altura(px, pz) + desloc.y, self.topo.altura(px, pz) + desloc.y);
        if y_topo <= y_base {
            return toque_nulo(self.material);
        }
        let ponto = DVec3::new(px, bola.y.clamp(y_base, y_topo), pz);
        let (normal, profundidade) = if bola.y >= y_base && bola.y <= y_topo {
            if d > self.raio {
                return toque_nulo(self.material);
            }
            (DVec3::new(-ux, 0.0, -uz), d + raio_bola - self.raio)
        } else {
            let v = bola - ponto;
            let dist = v.length();
            if dist < 1e-9 {
                return toque_nulo(self.material);
            }
            (v * (1.0 / dist), raio_bola - dist)
        };
        Toque {
            normal,
            profundidade,
            ponto,
            velocidade: movel.velocidade,
            giro: DVec3::ZERO,
            material: self.material,
        }
    }

    fn ao_alcance(&self, bola: DVec3, raio_bola: f64, deslocamento: f64, movel: Movel, dt: f64) -> bool {
        let folga = raio_bola + deslocamento + movel.velocidade.length() * dt;
        let (ax, az) = (self.x + movel.deslocamento.x, self.z + movel.deslocamento.z);
        let (dx, dz) = (bola.x - ax, bola.z - az);
        let d = det::hypot(dx, dz);
        if d > self.raio + folga {
            return false;
        }
        let px = if d > 1e-9 { ax + dx / d * self.raio } else { ax };
        let y = bola.y - movel.deslocamento.y;
        let pz = if d > 1e-9 { az + dz / d * self.raio } else { az };
        y > self.base.altura(px, pz) - folga && y < self.topo.altura(px, pz) + folga
    }
}

/// Face horizontal de um lado só: `lado = +1` olha para cima (piso, trava, comporta), `-1` para
/// baixo (teto). Retângulo fixo, com um furo opcional que pode andar com um móvel; a bola sobre
/// o furo não encosta (a aresta é do tubo que continua o furo).
#[derive(Debug, Clone, Copy)]
pub struct Placa {
    pub nome: &'static str,
    pub y: f64,
    pub lado: f64,
    pub x_min: f64,
    pub x_max: f64,
    pub z_min: f64,
    pub z_max: f64,
    /// Furo: eixo (x, z) e raio (m)
    pub furo: Option<(f64, f64, f64)>,
    /// Móvel que carrega o furo
    pub movel_do_furo: Option<usize>,
    /// Móvel que dá a velocidade da superfície (a face da gaveta anda sob a bola)
    pub movel_da_face: Option<usize>,
    /// Desligada, a placa some (trava aberta, comporta aberta)
    pub ativa: bool,
    /// A face de trás também barra a bola (a comporta, que tem bola passando por baixo)
    pub dois_lados: bool,
    pub zona: u8,
    pub material: SurfaceMaterial,
}

/// Quanto o centro da bola pode estar atrás da face e ainda contar como penetração (m).
const PLACA_ESPESSURA_DE_CONTATO: f64 = 0.012;

impl Placa {
    fn toque(&self, bola: DVec3, raio_bola: f64, furo: Movel, face: Movel, tau: f64) -> Toque {
        if !self.ativa {
            return toque_nulo(self.material);
        }
        let mut lado = self.lado;
        let mut altura = (bola.y - self.y) * lado;
        if self.dois_lados && altura < 0.0 {
            lado = -lado;
            altura = -altura;
        }
        if altura < -PLACA_ESPESSURA_DE_CONTATO {
            return toque_nulo(self.material);
        }
        if let Some((fx, fz, raio)) = self.furo {
            let d = furo.em(tau);
            if det::hypot(bola.x - fx - d.x, bola.z - fz - d.z) < raio {
                return toque_nulo(self.material);
            }
        }
        let ponto = DVec3::new(bola.x.clamp(self.x_min, self.x_max), self.y, bola.z.clamp(self.z_min, self.z_max));
        let (normal, profundidade) = if ponto.x == bola.x && ponto.z == bola.z {
            (DVec3::Y * lado, raio_bola - altura)
        } else {
            let v = bola - ponto;
            let dist = v.length();
            if dist < 1e-9 {
                return toque_nulo(self.material);
            }
            (v * (1.0 / dist), raio_bola - dist)
        };
        Toque {
            normal,
            profundidade,
            ponto,
            velocidade: face.velocidade,
            giro: DVec3::ZERO,
            material: self.material,
        }
    }

    fn ao_alcance(&self, bola: DVec3, raio_bola: f64, deslocamento: f64) -> bool {
        if !self.ativa {
            return false;
        }
        let folga = raio_bola + deslocamento;
        let mut altura = (bola.y - self.y) * self.lado;
        if self.dois_lados {
            altura = altura.abs();
        }
        altura > -PLACA_ESPESSURA_DE_CONTATO
            && altura < folga
            && bola.x > self.x_min - folga
            && bola.x < self.x_max + folga
            && bola.z > self.z_min - folga
            && bola.z < self.z_max + folga
    }
}

/// Uma forma das fronteiras, identificada por índice estável dentro da cena.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FormaId {
    Casca,
    Janela(usize),
    Rotor(usize, usize),
    /// Parede curva do tambor
    Tambor,
    /// Janela da frente do tambor
    TamborFrente,
    Tubo(usize),
    Placa(usize),
}

/// As fronteiras de uma cena. Ficam fora das ilhas: não têm massa e não se movem pela física.
#[derive(Debug, Clone, Default)]
pub struct Fronteiras {
    pub casca: Option<CascaEsferica>,
    pub janelas: Vec<JanelaPlana>,
    pub rotores: Vec<Rotor>,
    pub tambor: Option<Tambor>,
    pub tubos: Vec<TuboVertical>,
    pub placas: Vec<Placa>,
    pub moveis: Vec<Movel>,
}

impl Fronteiras {
    pub fn vazia(&self) -> bool {
        self.casca.is_none()
            && self.janelas.is_empty()
            && self.rotores.is_empty()
            && self.tambor.is_none()
            && self.tubos.is_empty()
            && self.placas.is_empty()
    }

    /// Todas as formas, em ordem fixa (casca, janelas, formas de cada rotor, tambor, tubos e
    /// placas).
    pub fn formas(&self) -> impl Iterator<Item = FormaId> + '_ {
        self.casca
            .iter()
            .map(|_| FormaId::Casca)
            .chain((0..self.janelas.len()).map(FormaId::Janela))
            .chain(
                self.rotores
                    .iter()
                    .enumerate()
                    .flat_map(|(r, rotor)| (0..rotor.formas.len()).map(move |f| FormaId::Rotor(r, f))),
            )
            .chain(self.tambor.iter().flat_map(|_| [FormaId::Tambor, FormaId::TamborFrente]))
            .chain((0..self.tubos.len()).map(FormaId::Tubo))
            .chain((0..self.placas.len()).map(FormaId::Placa))
    }

    fn movel(&self, indice: Option<usize>) -> Movel {
        indice.map_or(Movel::default(), |i| self.moveis[i])
    }

    /// Zonas em que a bola está (todas, se a cena não tem tambor).
    pub fn zona_da_bola(&self, bola: DVec3) -> u8 {
        self.tambor.as_ref().map_or(ZONA_TODAS, |t| t.zona(bola))
    }

    /// Zonas em que a forma vale.
    pub fn zona_da_forma(&self, id: FormaId) -> u8 {
        match id {
            FormaId::Casca | FormaId::Janela(_) => ZONA_TODAS,
            FormaId::Rotor(r, _) => self.rotores[r].zona,
            FormaId::Tambor | FormaId::TamborFrente => ZONA_CAMARA,
            FormaId::Tubo(t) => self.tubos[t].zona,
            FormaId::Placa(p) => self.placas[p].zona,
        }
    }

    pub fn toque(&self, id: FormaId, bola: DVec3, raio_bola: f64, tau: f64) -> Toque {
        match id {
            FormaId::Casca => self.casca.as_ref().expect("casca registrada").toque(bola, raio_bola),
            FormaId::Janela(j) => self.janelas[j].toque(bola, raio_bola),
            FormaId::Rotor(r, f) => self.rotores[r].toque(f, bola, raio_bola, tau),
            FormaId::Tambor => self.tambor.as_ref().expect("tambor registrado").toque_parede(bola, raio_bola),
            FormaId::TamborFrente => self.tambor.as_ref().expect("tambor registrado").toque_frente(bola, raio_bola),
            FormaId::Tubo(t) => {
                let tubo = &self.tubos[t];
                tubo.toque(bola, raio_bola, self.movel(tubo.movel), tau)
            }
            FormaId::Placa(p) => {
                let placa = &self.placas[p];
                placa.toque(bola, raio_bola, self.movel(placa.movel_do_furo), self.movel(placa.movel_da_face), tau)
            }
        }
    }

    /// Igual a `toque`, mas usa as rotações de rotores já pré-calculadas para `tau`.
    #[inline]
    pub fn toque_com_rotacoes(&self, id: FormaId, rotacoes: &[DQuat], bola: DVec3, raio_bola: f64, tau: f64) -> Toque {
        match id {
            FormaId::Rotor(r, f) => self.rotores[r].toque_com_rotacao(f, rotacoes[r], bola, raio_bola),
            _ => self.toque(id, bola, raio_bola, tau),
        }
    }

    /// A bola pode encostar na forma dentro de `dt`? `deslocamento` é o quanto a bola pode andar no
    /// subpasso; a forma do rotor anda no máximo `|giro|` vezes a distância ao eixo, mais o raio
    /// dela.
    pub fn ao_alcance(&self, id: FormaId, bola: DVec3, raio_bola: f64, deslocamento: f64, dt: f64) -> bool {
        match id {
            FormaId::Casca | FormaId::Janela(_) | FormaId::Tambor | FormaId::TamborFrente => {
                -self.toque(id, bola, raio_bola, 0.0).profundidade < deslocamento
            }
            FormaId::Rotor(r, f) => {
                let rotor = &self.rotores[r];
                let (centro, raio) = rotor.esfera_envolvente(f, 0.0);
                let ao_eixo = {
                    let d = centro - rotor.origem;
                    (d - rotor.eixo * d.dot(rotor.eixo)).length()
                };
                let varrido = rotor.giro.abs() * (ao_eixo + raio) * dt;
                (bola - centro).length() - raio - raio_bola < deslocamento + varrido
            }
            FormaId::Tubo(t) => {
                let tubo = &self.tubos[t];
                tubo.ao_alcance(bola, raio_bola, deslocamento, self.movel(tubo.movel), dt)
            }
            FormaId::Placa(p) => {
                let placa = &self.placas[p];
                let face = self.movel(placa.movel_da_face).velocidade.length() * dt;
                placa.ao_alcance(bola, raio_bola, deslocamento + face)
            }
        }
    }

    /// Avança os rotores e os móveis ao fim do subpasso.
    pub fn avancar(&mut self, dt: f64) {
        for rotor in &mut self.rotores {
            rotor.avancar(dt);
        }
        for movel in &mut self.moveis {
            movel.deslocamento += movel.velocidade * dt;
        }
    }

    /// Maior velocidade de superfície das fronteiras (m/s). A bola atingida por uma peça pode sair
    /// com até cerca do dobro disso, e a fase larga alarga o alcance por esse valor.
    pub fn velocidade_maxima(&self) -> f64 {
        let casca = self.casca.map_or(0.0, |c| c.giro_tras.abs() * c.raio);
        let tambor = self.tambor.as_ref().map_or(0.0, |t| t.giro_tras.abs() * t.raio);
        let moveis = self.moveis.iter().map(|m| m.velocidade.length()).fold(0.0, f64::max);
        self.rotores.iter().fold(casca.max(tambor).max(moveis), |v, rotor| {
            let giro_abs = rotor.giro.abs();
            if giro_abs == 0.0 {
                return v;
            }
            let q = rotor.rotacao(0.0);
            let alcance = (0..rotor.formas.len())
                .map(|f| {
                    let (centro, raio) = rotor.esfera_envolvente_com_rotacao(f, q);
                    let d = centro - rotor.origem;
                    (d - rotor.eixo * d.dot(rotor.eixo)).length() + raio
                })
                .fold(0.0, f64::max);
            v.max(giro_abs * alcance)
        })
    }
}
