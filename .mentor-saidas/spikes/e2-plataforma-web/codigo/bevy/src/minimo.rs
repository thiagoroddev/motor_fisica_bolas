//! Laboratório do E2 · F4 (TASK-SPIKE-009): o perfil mínimo (`?minimo`) no Bevy.
//!
//! As regras são as de `web/comum/minimo.js`, comuns ao Babylon e ao Three:
//! - os materiais perdem verniz, metálico e emissivo;
//! - LEDs e neon ficam sem iluminação, na cor base vezes `led`;
//! - os metais ganham a cor fixa do grupo;
//! - o acrílico sobe a `opacidade_acrilico`.
//!
//! **Os números não ficam aqui:** a página importa o `minimo.js` e os manda em `NumerosMinimo`, para um
//! ajuste lá valer nas três engines. Aqui fica só a lógica dos grupos, portada das expressões regulares
//! do `minimo.js`.

use std::collections::{HashMap, HashSet};

use bevy::prelude::*;
use serde_json::Value;

/// Os números do mínimo, vindos de `web/comum/minimo.js` pela página.
#[derive(serde::Deserialize, Default, Clone, Copy)]
#[serde(default)]
pub struct NumerosMinimo {
    /// Ganho da direcional do key (`?brilho`, padrão `BRILHO_MINIMO`).
    pub brilho: f32,
    /// Ganho da luz ambiente sobre a do tema (`ganhoAmbienteMinimo`).
    pub ganho_ambiente: f32,
    /// Fator da cor base dos LEDs e do neon (`LED_MINIMO`).
    pub led: f32,
    /// Cores sRGB dos grupos (`CORES_MINIMO`).
    pub ferro_fosco: [f32; 3],
    pub aluminio: [f32; 3],
    pub parafuso: [f32; 3],
    /// Teto, em linear, da cor dos metais do grupo "outro" (`LIMITE_METAL_MINIMO`).
    pub limite_metal: f32,
    /// Opacidade mínima dos acrílicos (`OPACIDADE_ACRILICO_MINIMO`).
    pub opacidade_acrilico: f32,
    /// `?cores_metal=0` desliga as cores fixas (diagnóstico).
    pub cores_metal: bool,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
enum Grupo {
    Parafuso,
    Aro,
    FerroFosco,
    Aluminio,
    Outro,
}

/// `PECAS_PARAFUSO` do `minimo.js`: `/^(bolt|nut_|parafuso|eixo_catraca$|porca_de_mao_eixo_catraca$)/i`.
fn eh_parafuso(nome: &str) -> bool {
    let n = nome.to_lowercase();
    ["bolt", "nut_", "parafuso"].iter().any(|p| n.starts_with(p)) || n == "eixo_catraca" || n == "porca_de_mao_eixo_catraca"
}

/// `PECAS_DO_ARO` do `minimo.js`: `/^(estrutura_aro_boca_globo|borda_flange_\d+)$/`.
fn eh_aro(nome: &str) -> bool {
    nome == "estrutura_aro_boca_globo" || nome.strip_prefix("borda_flange_").is_some_and(|r| !r.is_empty() && r.bytes().all(|b| b.is_ascii_digit()))
}

/// `grupoMinimo` do `minimo.js`.
fn grupo(nomes_malha: &[&str], nome_material: &str, metalico_original: f32) -> Option<Grupo> {
    if nomes_malha.iter().any(|n| eh_parafuso(n)) {
        return Some(Grupo::Parafuso);
    }
    if metalico_original <= 0.5 {
        return None;
    }
    if nomes_malha.iter().any(|n| eh_aro(n)) {
        return Some(Grupo::Aro);
    }
    Some(match nome_material {
        "aco" => Grupo::FerroFosco,
        "aluminio" => Grupo::Aluminio,
        _ => Grupo::Outro,
    })
}

/// `ehLed` do `minimo.js`: o tema dá emissivo e cor base.
fn eh_led(def: &Value) -> bool {
    def["emissivo_linear"].is_array() && def["cor_base"]["linear"].is_array()
}

fn srgb(c: [f32; 3]) -> Color {
    Color::srgb(c[0], c[1], c[2])
}

/// O que o mínimo guarda entre os lotes de malhas (os `.glb` chegam em quadros diferentes).
#[derive(Default)]
pub struct EstadoMinimo {
    /// Metálico de cada material depois do tema e antes do mínimo.
    metalico_original: HashMap<AssetId<StandardMaterial>, f32>,
    /// Cópias por material e grupo (`None`: a cópia sem iluminação dos LEDs).
    copias: HashMap<(AssetId<StandardMaterial>, Option<Grupo>), Handle<StandardMaterial>>,
    /// As cópias não passam de novo pelo mínimo.
    sao_copias: HashSet<AssetId<StandardMaterial>>,
    /// Cor do material "estrutura" do globo.glb (o suporte): é a cor do aro da boca.
    cor_estrutura: Option<Color>,
}

impl EstadoMinimo {
    /// Guarda a cor do material "estrutura", antes de o mínimo mexer nele.
    pub fn anotar_estrutura(&mut self, materiais: &Assets<StandardMaterial>, material: &Handle<StandardMaterial>, nome_material: &str) {
        if nome_material == "estrutura"
            && self.cor_estrutura.is_none()
            && let Some(m) = materiais.get(material)
        {
            self.cor_estrutura = Some(m.base_color);
        }
    }

    /// Aplica o mínimo ao material de uma malha (depois do tema). Devolve o material a usar quando ele
    /// é uma cópia (LED ou grupo de metal); `None` quando a malha fica com o material dela, já ajustado.
    pub fn aplicar(
        &mut self,
        materiais: &mut Assets<StandardMaterial>,
        material: &Handle<StandardMaterial>,
        def: &Value,
        nomes_malha: &[&str],
        nome_material: &str,
        n: &NumerosMinimo,
    ) -> Option<Handle<StandardMaterial>> {
        let id = material.id();
        if self.sao_copias.contains(&id) {
            return None;
        }
        let (metalico, base) = {
            let mut m = materiais.get_mut(id)?;
            let metalico = *self.metalico_original.entry(id).or_insert(m.metallic);
            m.clearcoat = 0.0;
            m.metallic = 0.0;
            m.emissive = LinearRgba::BLACK;
            m.emissive_texture = None;
            if nome_material.starts_with("acrilico") {
                let alfa = m.base_color.alpha().max(n.opacidade_acrilico);
                m.base_color.set_alpha(alfa);
            }
            (metalico, m.clone())
        };

        let (chave, copia) = if eh_led(def) {
            let c = &def["cor_base"]["linear"];
            let mut led = base;
            led.unlit = true;
            led.base_color = Color::linear_rgba(c[0].as_f64()? as f32 * n.led, c[1].as_f64()? as f32 * n.led, c[2].as_f64()? as f32 * n.led, led.base_color.alpha());
            ((id, None), led)
        } else {
            if !n.cores_metal {
                return None;
            }
            let g = grupo(nomes_malha, nome_material, metalico)?;
            let mut metal = base;
            let alfa = metal.base_color.alpha();
            metal.base_color = match g {
                Grupo::Aro => self.cor_estrutura.unwrap_or(srgb(n.ferro_fosco)),
                Grupo::FerroFosco => srgb(n.ferro_fosco),
                Grupo::Aluminio => srgb(n.aluminio),
                Grupo::Parafuso => srgb(n.parafuso),
                Grupo::Outro => {
                    let l = metal.base_color.to_linear();
                    let k = (n.limite_metal / l.red.max(l.green).max(l.blue).max(1e-6)).min(1.0);
                    Color::linear_rgb(l.red * k, l.green * k, l.blue * k)
                }
            };
            metal.base_color.set_alpha(alfa);
            ((id, Some(g)), metal)
        };
        if let Some(h) = self.copias.get(&chave) {
            return Some(h.clone());
        }
        let h = materiais.add(copia);
        self.sao_copias.insert(h.id());
        self.copias.insert(chave, h.clone());
        Some(h)
    }

    /// O material é uma cópia criada pelo mínimo.
    pub fn eh_copia(&self, material: &Handle<StandardMaterial>) -> bool {
        self.sao_copias.contains(&material.id())
    }
}
