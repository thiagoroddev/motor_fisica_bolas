//! SPIKE headless de física ambiental na bola de sorteio (`TASK-SPIKE-002`).
//!
//! Compilado apenas em `#[cfg(test)]` (zero bytes no binário de produção).
//! Objetivo: responder com números reais se aplicar gravidade `g(φ, h)`, densidade/viscosidade do ar
//! úmido `ρ(T, P, RH)` / `μ_ar(T)`, variação térmica viscoelástica de restituição `e(T)` e variação
//! limitada de atrito `μ(RH, poeira)` em cidades extremas preserva 100% da calibração do globo Stresa
//! (10 tubos, mistura, retenção no `pino_trava` e chegada na bandeja) e gera divergência
//! caótica reproduzível para a mesma semente.

use super::ambiente::{
    calcular_parametros_ambientais, densidade_ar_umido, gravidade_wgs84, viscosidade_sutherland, AmbienteLocal,
    ModoFisicaAmbiental, ParametrosFisicosAmbientais,
};
use super::globe::{carregar_config, Globe, ROTOR_PINO};
use super::sorteio::EstadoSorteio;

#[derive(Debug, Clone, Copy)]
struct PerfilCidade {
    nome: &'static str,
    lat_deg: f64,
    alt_m: f64,
    temp_c: f64,
    pressao_sup_hpa: f64,
    umidade_pct: f64,
    /// Carga de partículas do ensaio; entra como poeira e como PM10 (a produção usa o maior).
    particulado_ug_m3: f64,
}

impl PerfilCidade {
    fn ambiente(self) -> AmbienteLocal {
        AmbienteLocal {
            latitude_deg: self.lat_deg,
            longitude_deg: 0.0,
            altitude_m: self.alt_m,
            temperatura_c: self.temp_c,
            pressao_sup_hpa: self.pressao_sup_hpa,
            umidade_pct: self.umidade_pct,
            pm2_5_ug_m3: self.particulado_ug_m3,
            pm10_ug_m3: self.particulado_ug_m3,
            poeira_ug_m3: self.particulado_ug_m3,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ModoAmbiental {
    /// Linha de base atual do motor (`FluidEnvironment::default()`, `COR × 1,0`, `μ × 1,0`)
    PadraoIsa,
    /// Modo A (Estúdio Climatizado): `g(φ, h)` + `ρ(21 °C, P_sup, 50% RH)` + `μ_ar(21 °C)` — só leis exatas
    EstudioClimatizado,
    /// Modo B1 (Isolado térmico): `g + ρ(clima)` + `e(T)` na borracha natural, atrito intacto
    IsoladoCorTermico,
    /// Modo B2 (Isolado tribológico): `g + ρ(clima)` + `μ(RH, poeira)` (`±5%`), COR intacto
    IsoladoAtritoUmidadePoeira,
    /// Modo B (Ambiente Aberto Completo): o modo padrão do jogo, `AmbienteRealCompleto`
    AmbienteAberto,
    /// Teste de estresse exagerado (`e(T)` até `0,85..1,12` e `μ` até `±15%`) para achar limiar de quebra
    EstresseExagerado,
}

impl ModoAmbiental {
    fn rotulo(self) -> &'static str {
        match self {
            Self::PadraoIsa => "ISA Padrão",
            Self::EstudioClimatizado => "Modo A · Estúdio Climatizado (g + ρ_indoor)",
            Self::IsoladoCorTermico => "Modo B1 · Só COR Térmico (g + ρ + e(T))",
            Self::IsoladoAtritoUmidadePoeira => "Modo B2 · Só Atrito RH/Poeira (g + ρ + μ)",
            Self::AmbienteAberto => "Modo B · Ambiente Aberto (g + ρ + e(T) + μ)",
            Self::EstresseExagerado => "Estresse Exagerado (e(T) amplo + μ ±15%)",
        }
    }
}

/// Fatores exagerados do ensaio de estresse: só existem no laboratório, para achar o limiar de quebra.
fn fator_cor_estresse(temp_c: f64) -> f64 {
    (1.0 + 0.0065 * (temp_c - 20.0)).clamp(0.85, 1.12)
}

fn fator_atrito_estresse(umidade_pct: f64, particulado_ug_m3: f64) -> f64 {
    let delta_rh = ((50.0 - umidade_pct.clamp(0.0, 100.0)) / 50.0) * 0.12;
    let delta_poeira = -(((particulado_ug_m3 - 20.0).max(0.0) / 150.0).min(1.0)) * 0.12;
    (1.0 + delta_rh + delta_poeira).clamp(0.85, 1.15)
}

/// Parâmetros de cada modo do ensaio, derivados das fórmulas de produção (`ambiente.rs`).
fn calcular_parametros(cidade: PerfilCidade, modo: ModoAmbiental) -> ParametrosFisicosAmbientais {
    let amb = cidade.ambiente();
    let real = calcular_parametros_ambientais(&amb, ModoFisicaAmbiental::AmbienteRealCompleto);
    match modo {
        ModoAmbiental::PadraoIsa => calcular_parametros_ambientais(&amb, ModoFisicaAmbiental::PadraoIsa),
        ModoAmbiental::EstudioClimatizado => calcular_parametros_ambientais(&amb, ModoFisicaAmbiental::EstudioClimatizado),
        ModoAmbiental::AmbienteAberto => real,
        ModoAmbiental::IsoladoCorTermico => ParametrosFisicosAmbientais { mu_scale: 1.0, ..real },
        ModoAmbiental::IsoladoAtritoUmidadePoeira => ParametrosFisicosAmbientais { cor_scale: 1.0, ..real },
        ModoAmbiental::EstresseExagerado => ParametrosFisicosAmbientais {
            cor_scale: fator_cor_estresse(cidade.temp_c),
            mu_scale: fator_atrito_estresse(cidade.umidade_pct, cidade.particulado_ug_m3),
            ..real
        },
    }
}

fn montar_globo_com_ambiente(semente: u64, params: ParametrosFisicosAmbientais) -> Globe {
    let mut config = carregar_config();
    config.bolas.semente = semente;
    Globe::novo_sorteio_com_parametros(config, true, params)
}

#[derive(Debug, Clone)]
struct ResultadoEnsaio {
    semente: u64,
    concluido: bool,
    tempo_simulado_s: f64,
    tempo_tubos_s: Option<f64>,
    numeros: Vec<usize>,
    repetidas: usize,
    bolas_fora_max: usize,
    capturas_duplas: usize,
    capturas_vazias: usize,
    pulou_pino: usize,
    bolas_na_bandeja: usize,
    ke_media_mistura_j: f64,
    acima_media_mistura: f64,
    penetracao_max_mm: f64,
}

fn rodar_ensaio(semente: u64, params: ParametrosFisicosAmbientais, limite_s: f64) -> ResultadoEnsaio {
    let mut globo = montar_globo_com_ambiente(semente, params);
    let dt = globo.config.passo_s();
    let amostra = (0.05 / dt).round() as usize;

    let mut t_abertura_travas: Option<f64> = None;
    let mut tempo_tubos_s: Option<f64> = None;
    let mut fora_max = 0usize;
    let mut pen_max_mm = 0.0_f64;
    let (mut soma_ke, mut soma_acima, mut n_mistura) = (0.0, 0.0, 0usize);
    let mut pulou_pino = 0usize;
    let mut z_anterior: Vec<f64> = globo.scene.balls.iter().map(|b| b.kin.pos.z).collect();
    let z_pino = globo.config.captura.calha.z_pino_m;
    let y_mesa = globo.config.medidas().y_mesa;

    let mut passo = 0usize;
    while globo.tempo < limite_s && !globo.ciclo.as_ref().is_some_and(|c| c.concluido()) {
        globo.passo(dt);

        if t_abertura_travas.is_none() && globo.estado() == Some(EstadoSorteio::ReleasingBalls) {
            t_abertura_travas = Some(globo.tempo);
        }

        // Detector exato a cada subpasso: bola na altura da calha cruza z_pino enquanto o pino está levantado.
        let pino_levantado = globo.scene.fronteiras.rotores[ROTOR_PINO].origem.y > -0.002;
        for (i, b) in globo.scene.balls.iter().enumerate() {
            let z_atual = b.kin.pos.z;
            if pino_levantado
                && b.kin.pos.y >= y_mesa - 0.01
                && b.kin.pos.y <= y_mesa + 0.12
                && z_anterior[i] <= z_pino
                && z_atual > z_pino
            {
                pulou_pino += 1;
            }
            z_anterior[i] = z_atual;
        }

        if passo.is_multiple_of(amostra) {
            let tel = globo.telemetria();
            if tempo_tubos_s.is_none() && tel.no_reservatorio == 0 {
                if let Some(t0) = t_abertura_travas {
                    tempo_tubos_s = Some(globo.tempo - t0);
                }
            }
            fora_max = fora_max.max(tel.bolas_fora_da_camara);
            pen_max_mm = pen_max_mm.max(tel.maior_penetracao_na_parede_mm);
            if globo.estado() == Some(EstadoSorteio::Mixing) {
                soma_ke += tel.energia_cinetica_j;
                soma_acima += tel.fracao_acima_do_centro;
                n_mistura += 1;
            }
        }
        passo += 1;
    }

    let ciclo = globo.ciclo.as_ref().expect("ciclo");
    let numeros = globo.numeros_sorteados();
    let mut unicos = numeros.clone();
    unicos.sort_unstable();
    unicos.dedup();
    let tel = globo.telemetria();

    ResultadoEnsaio {
        semente,
        concluido: ciclo.concluido(),
        tempo_simulado_s: globo.tempo,
        tempo_tubos_s,
        repetidas: numeros.len() - unicos.len(),
        numeros,
        bolas_fora_max: fora_max,
        capturas_duplas: ciclo.capturas_com_mais_de_uma_bola,
        capturas_vazias: ciclo.capturas_vazias,
        pulou_pino,
        bolas_na_bandeja: tel.na_bandeja,
        ke_media_mistura_j: soma_ke / n_mistura.max(1) as f64,
        acima_media_mistura: soma_acima / n_mistura.max(1) as f64,
        penetracao_max_mm: pen_max_mm,
    }
}

const CIDADES_SPIKE: &[PerfilCidade] = &[
    PerfilCidade {
        nome: "São Paulo/SP",
        lat_deg: -23.55,
        alt_m: 760.0,
        temp_c: 21.0,
        pressao_sup_hpa: 928.0,
        umidade_pct: 68.0,
        particulado_ug_m3: 15.0,
    },
    PerfilCidade {
        nome: "Manaus/AM",
        lat_deg: -3.12,
        alt_m: 92.0,
        temp_c: 33.0,
        pressao_sup_hpa: 1001.0,
        umidade_pct: 85.0,
        particulado_ug_m3: 10.0,
    },
    PerfilCidade {
        nome: "La Paz (BO)",
        lat_deg: -16.50,
        alt_m: 3640.0,
        temp_c: 10.0,
        pressao_sup_hpa: 652.0,
        umidade_pct: 45.0,
        particulado_ug_m3: 25.0,
    },
    PerfilCidade {
        nome: "Oslo (NO)",
        lat_deg: 59.91,
        alt_m: 23.0,
        temp_c: 2.0,
        pressao_sup_hpa: 1015.0,
        umidade_pct: 70.0,
        particulado_ug_m3: 8.0,
    },
    PerfilCidade {
        nome: "Cairo (EG)",
        lat_deg: 30.04,
        alt_m: 23.0,
        temp_c: 38.0,
        pressao_sup_hpa: 1008.0,
        umidade_pct: 20.0,
        particulado_ug_m3: 150.0,
    },
];

fn rodar_lote_paralelo(sementes: &[u64], params: ParametrosFisicosAmbientais, limite_s: f64) -> Vec<ResultadoEnsaio> {
    std::thread::scope(|s| {
        let handles: Vec<_> = sementes
            .iter()
            .map(|&sem| s.spawn(move || rodar_ensaio(sem, params, limite_s)))
            .collect();
        handles.into_iter().map(|h| h.join().expect("thread spike")).collect()
    })
}

fn imprimir_resumo_linha(
    rotulo: &str,
    params: ParametrosFisicosAmbientais,
    resultados: &[ResultadoEnsaio],
    referencia_isa: Option<&[ResultadoEnsaio]>,
) {
    let n = resultados.len();
    let concluidos = resultados
        .iter()
        .filter(|r| r.concluido && r.bolas_na_bandeja == 6 && r.numeros.len() == 6 && r.repetidas == 0)
        .count();
    let tubos_max = resultados
        .iter()
        .map(|r| r.tempo_tubos_s.unwrap_or(99.0))
        .fold(0.0_f64, f64::max);
    let ke_med = resultados.iter().map(|r| r.ke_media_mistura_j).sum::<f64>() / n as f64;
    let acima_med = resultados.iter().map(|r| r.acima_media_mistura).sum::<f64>() / n as f64 * 100.0;
    let fora_tot: usize = resultados.iter().map(|r| r.bolas_fora_max).sum();
    let duplas_tot: usize = resultados.iter().map(|r| r.capturas_duplas).sum();
    let vazias_tot: usize = resultados.iter().map(|r| r.capturas_vazias).sum();
    let pulos_tot: usize = resultados.iter().map(|r| r.pulou_pino).sum();
    let pen_max = resultados
        .iter()
        .map(|r| r.penetracao_max_mm)
        .fold(0.0_f64, f64::max);
    let divergencias = match referencia_isa {
        Some(base) => resultados
            .iter()
            .zip(base.iter())
            .filter(|(a, b)| a.numeros != b.numeros)
            .count(),
        None => 0,
    };

    println!(
        "| {:<15} | {:7.4} | {:5.3} | {:5.3} | {:5.3} | {:>2}/{:<2} | {:5.2}s | {:5.2} J | {:4.1}% | {:>2} | {:>2} | {:>2} | {:>2} | {:4.1}mm | {:>2}/{:<2} |",
        rotulo,
        -params.env.gravity.y,
        params.env.air_density,
        params.cor_scale,
        params.mu_scale,
        concluidos,
        n,
        tubos_max,
        ke_med,
        acima_med,
        fora_tot,
        duplas_tot,
        vazias_tot,
        pulos_tot,
        pen_max,
        divergencias,
        n,
    );

    for r in resultados {
        if !r.concluido
            || r.bolas_na_bandeja != 6
            || r.repetidas > 0
            || r.bolas_fora_max > 0
            || r.pulou_pino > 0
            || r.tempo_tubos_s.unwrap_or(99.0) > 1.0
        {
            println!(
                "  [ALERTA] {rotulo} sem={}: concluido={} t={:.1}s tubos={:?}s sorteadas={} rep={} bandeja={} fora={} duplas={} vazias={} pulou_pino={} nums={:?}",
                r.semente,
                r.concluido,
                r.tempo_simulado_s,
                r.tempo_tubos_s,
                r.numeros.len(),
                r.repetidas,
                r.bolas_na_bandeja,
                r.bolas_fora_max,
                r.capturas_duplas,
                r.capturas_vazias,
                r.pulou_pino,
                r.numeros
            );
        }
    }
}

/// Testes unitários rápidos (rodam no `cargo test` normal) validando equações exatas e determinismo.
#[test]
fn spike_equacoes_ambientais_e_determinismo() {
    let g_sp = gravidade_wgs84(-23.55, 760.0);
    let g_lapaz = gravidade_wgs84(-16.50, 3640.0);
    let g_oslo = gravidade_wgs84(59.91, 23.0);
    assert!((g_sp - 9.78623).abs() < 1e-4, "g_sp={g_sp}");
    assert!((g_lapaz - 9.77326).abs() < 1e-4, "g_lapaz={g_lapaz}");
    assert!((g_oslo - 9.81904).abs() < 1e-4, "g_oslo={g_oslo}");
    assert!(g_lapaz < g_sp && g_sp < g_oslo);

    let rho_isa = densidade_ar_umido(20.0, 1013.25, 0.0);
    let rho_lapaz = densidade_ar_umido(10.0, 652.0, 45.0);
    let rho_oslo = densidade_ar_umido(2.0, 1015.0, 70.0);
    assert!((rho_isa - 1.204).abs() < 0.002, "rho_isa={rho_isa}");
    assert!((rho_lapaz - 0.800).abs() < 0.005, "rho_lapaz={rho_lapaz}");
    assert!((rho_oslo - 1.283).abs() < 0.005, "rho_oslo={rho_oslo}");

    let mu_20 = viscosidade_sutherland(20.0);
    assert!((mu_20 - 1.82e-5).abs() < 0.03e-5, "mu_20={mu_20}");

    // Determinismo bit-a-bit com ambiente alterado (4 s simulados) + divergência vs ISA.
    let p_isa = calcular_parametros(CIDADES_SPIKE[2], ModoAmbiental::PadraoIsa);
    let p_lapaz = calcular_parametros(CIDADES_SPIKE[2], ModoAmbiental::EstudioClimatizado);
    let mut g1 = montar_globo_com_ambiente(2026, p_lapaz);
    let mut g2 = montar_globo_com_ambiente(2026, p_lapaz);
    let mut g_isa = montar_globo_com_ambiente(2026, p_isa);
    let dt = g1.config.passo_s();
    for _ in 0..((4.0 / dt).round() as usize) {
        g1.passo(dt);
        g2.passo(dt);
        g_isa.passo(dt);
    }
    let bits = |g: &Globe| -> Vec<[u64; 6]> {
        g.scene
            .balls
            .iter()
            .map(|b| [
                b.kin.pos.x.to_bits(),
                b.kin.pos.y.to_bits(),
                b.kin.pos.z.to_bits(),
                b.kin.vel.x.to_bits(),
                b.kin.vel.y.to_bits(),
                b.kin.vel.z.to_bits(),
            ])
            .collect()
    };
    assert_eq!(bits(&g1), bits(&g2), "mesma semente + mesma cidade deve ser bit-a-bit idêntica");
    assert_ne!(bits(&g1), bits(&g_isa), "La Paz (g + ρ) deve divergir do padrão ISA");
}

/// Um sorteio completo no modo padrão do jogo (`AmbienteRealCompleto`), pela montagem de produção,
/// no Cairo: a cidade mais desfavorável ao pino (quique mais alto pelo calor, atrito mais baixo pela
/// poeira). Roda no `cargo test` normal (RG-001-A02).
#[test]
fn sorteio_completo_no_ambiente_real_segura_o_pino() {
    let cairo = CIDADES_SPIKE[4];
    let params = calcular_parametros(cairo, ModoAmbiental::AmbienteAberto);
    assert!(params.cor_scale > 1.0 && params.mu_scale < 1.0, "o caso tem que ser o desfavorável: {params:?}");
    let r = rodar_ensaio(2026, params, 135.0);
    assert!(r.concluido, "o sorteio não terminou: {r:?}");
    assert_eq!((r.numeros.len(), r.repetidas, r.bolas_na_bandeja), (6, 0, 6), "{r:?}");
    assert_eq!((r.pulou_pino, r.capturas_vazias, r.bolas_fora_max), (0, 0, 0), "{r:?}");
}

/// Bateria completa do SPIKE (rodar com: `cargo test --release spike_bateria_completa -- --ignored --nocapture`).
#[test]
#[ignore = "Bateria pesada do SPIKE (150+ sorteios completos); rodar em --release com --ignored --nocapture"]
fn spike_bateria_completa_fisica_ambiental() {
    let sementes: Vec<u64> = (2026..=2035).collect();
    let limite_s = 135.0;
    let inicio_total = std::time::Instant::now();

    let cabecalho = "| Cidade          | g(m/s²) | ρ_ar  | e_mul | μ_mul | 6/6   | Tubos  | KE_mix  | Acima | Fo | Du | Vz | Pl | PenM   | Div   |";
    let divisor   = "|-----------------|---------|-------|-------|-------|-------|--------|---------|-------|----|----|----|----|--------|-------|";

    println!("\n=== SPIKE TASK-SPIKE-002 · LINHA DE BASE (PADRÃO ISA, 10 SEMENTES 2026..=2035) ===");
    println!("{cabecalho}\n{divisor}");
    let params_isa = calcular_parametros(CIDADES_SPIKE[0], ModoAmbiental::PadraoIsa);
    let base_isa = rodar_lote_paralelo(&sementes, params_isa, limite_s);
    imprimir_resumo_linha("Padrão ISA", params_isa, &base_isa, None);

    for &modo in &[
        ModoAmbiental::EstudioClimatizado,
        ModoAmbiental::AmbienteAberto,
    ] {
        println!("\n=== {} ===", modo.rotulo());
        println!("{cabecalho}\n{divisor}");
        for &cidade in CIDADES_SPIKE {
            let params = calcular_parametros(cidade, modo);
            let res = rodar_lote_paralelo(&sementes, params, limite_s);
            imprimir_resumo_linha(cidade.nome, params, &res, Some(&base_isa));
        }
    }

    // Isolamento de causa nos 2 extremos térmicos/tribológicos (Oslo 2°C e Cairo 38°C/poeira) + La Paz
    let extremos = [CIDADES_SPIKE[2], CIDADES_SPIKE[3], CIDADES_SPIKE[4]];
    for &modo in &[
        ModoAmbiental::IsoladoCorTermico,
        ModoAmbiental::IsoladoAtritoUmidadePoeira,
        ModoAmbiental::EstresseExagerado,
    ] {
        println!("\n=== {} (Extremos: La Paz, Oslo, Cairo) ===", modo.rotulo());
        println!("{cabecalho}\n{divisor}");
        for &cidade in &extremos {
            let params = calcular_parametros(cidade, modo);
            let res = rodar_lote_paralelo(&sementes, params, limite_s);
            imprimir_resumo_linha(cidade.nome, params, &res, Some(&base_isa));
        }
    }

    println!(
        "\nTempo total da bateria SPIKE: {:.1} s",
        inicio_total.elapsed().as_secs_f64()
    );
}

/// Re-simulação completa (110 sorteios em --release) de TODOS os cenários com variação de atrito/COR
/// onde antes houve pulo de pino (Modo B 5 cidades, Modo B2 3 extremos e Estresse Exagerado 3 extremos).
#[test]
#[ignore = "Re-teste completo de 110 sorteios (--release) para comprovar 0/110 pulos de pino após ajuste de rampa e pino"]
fn spike_reteste_pino_completo() {
    let sementes: Vec<u64> = (2026..=2035).collect();
    let limite_s = 135.0;
    let inicio_total = std::time::Instant::now();
    let cabecalho = "| Cidade          | g(m/s²) | ρ_ar  | e_mul | μ_mul | 6/6   | Tubos  | KE_mix  | Acima | Fo | Du | Vz | Pl | PenM   | Div   |";
    let divisor   = "|-----------------|---------|-------|-------|-------|-------|--------|---------|-------|----|----|----|----|--------|-------|";

    let mut falhas: Vec<String> = Vec::new();
    let mut conferir = |rotulo: &str, res: &[ResultadoEnsaio]| {
        for r in res {
            if !r.concluido
                || r.bolas_na_bandeja != 6
                || r.repetidas > 0
                || r.pulou_pino > 0
                || r.capturas_vazias > 0
                || r.bolas_fora_max > 0
            {
                falhas.push(format!("{rotulo} semente {}", r.semente));
            }
        }
    };

    println!("\n=== RE-TESTE TASK-BG-004 · Modo B · Ambiente Aberto (5 cidades × 10 sementes = 50 sorteios) ===");
    println!("{cabecalho}\n{divisor}");
    for &cidade in CIDADES_SPIKE {
        let params = calcular_parametros(cidade, ModoAmbiental::AmbienteAberto);
        let res = rodar_lote_paralelo(&sementes, params, limite_s);
        imprimir_resumo_linha(cidade.nome, params, &res, None);
        conferir(cidade.nome, &res);
    }

    let extremos = [CIDADES_SPIKE[2], CIDADES_SPIKE[3], CIDADES_SPIKE[4]];
    for &modo in &[
        ModoAmbiental::IsoladoAtritoUmidadePoeira,
        ModoAmbiental::EstresseExagerado,
    ] {
        println!("\n=== RE-TESTE TASK-BG-004 · {} (3 extremos × 10 sementes = 30 sorteios) ===", modo.rotulo());
        println!("{cabecalho}\n{divisor}");
        for &cidade in &extremos {
            let params = calcular_parametros(cidade, modo);
            let res = rodar_lote_paralelo(&sementes, params, limite_s);
            imprimir_resumo_linha(cidade.nome, params, &res, None);
            conferir(cidade.nome, &res);
        }
    }

    println!(
        "\nTempo total do re-teste (110 sorteios): {:.1} s",
        inicio_total.elapsed().as_secs_f64()
    );
    assert!(falhas.is_empty(), "sorteios com falha: {falhas:?}");
}
