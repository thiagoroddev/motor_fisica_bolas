//! Ciclo do sorteio (TASK-RF-031, DIR-ADR-007-01).
//!
//! Máquina de estados determinística, fora da física: lê sensores lógicos do globo (ângulo das
//! hastes, bolas em cada lugar) e devolve comandos (travas, rotação, gaveta e comporta). Não tem
//! aleatoriedade; o sorteio varia só pela condição inicial das bolas (a semente).
//!
//! Sequência da ficha do mantenedor
//! (`docs/Pesquisas/pesquisas-estruturadas/pesquisa-modos/Sorteio/03 - Ficha do globo para o modelo 3D funcional.md`),
//! com os tempos lidos no vídeo da Mega da Virada 2025:
//! 1. `Loading`: bolas paradas nos tubos.
//! 2. `ReleasingBalls`: as travas abrem e as bolas caem na câmara; os rotores partem depois.
//! 3. `Mixing`: mistura na rotação normal, contando as voltas da haste de referência.
//! 4. `WaitingForAlignment`: espera uma haste cruzar a vertical inferior.
//! 5. `SlowingForCapture`: a gaveta abre e os dois rotores desaceleram juntos.
//! 6. `Capturing`: rotação lenta; a primeira bola que cai no bolso é a sorteada e a gaveta fecha.
//! 7. `ReturningToNormalSpeed`: quando a haste seguinte chega à vertical, os rotores retomam.
//! 8. `Finishing`: depois da última captura, os rotores param e a última bola desce à bandeja.
//! 9. `Finished`.
//!
//! A comporta do pé do canal corre à parte, como o "sistema da canaleta" da ficha: a bola fica
//! exposta por um tempo e desce às rampas, mesmo com a mistura seguinte já em andamento.

use serde::Deserialize;

use std::f64::consts::TAU;

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
pub enum EstadoSorteio {
    Loading,
    ReleasingBalls,
    Mixing,
    WaitingForAlignment,
    SlowingForCapture,
    Capturing,
    ReturningToNormalSpeed,
    Finishing,
    Finished,
}

impl EstadoSorteio {
    /// Nome do estado em português, para o HUD.
    pub fn rotulo(self) -> &'static str {
        match self {
            EstadoSorteio::Loading => "bolas nos tubos",
            EstadoSorteio::ReleasingBalls => "soltando as bolas",
            EstadoSorteio::Mixing => "misturando",
            EstadoSorteio::WaitingForAlignment => "esperando o alinhamento da haste",
            EstadoSorteio::SlowingForCapture => "desacelerando para a captura",
            EstadoSorteio::Capturing => "capturando",
            EstadoSorteio::ReturningToNormalSpeed => "retomando a rotação",
            EstadoSorteio::Finishing => "encerrando",
            EstadoSorteio::Finished => "sorteio concluído",
        }
    }
}

/// Parâmetros do ciclo, em `assets/sorteio/globo_stresa.json` (`ciclo`).
#[derive(Debug, Clone, Deserialize)]
pub struct CicloConfig {
    pub quantidade_sorteada: usize,
    pub espera_inicial_s: f64,
    pub atraso_dos_rotores_s: f64,
    pub voltas_antes_da_primeira: f64,
    pub voltas_entre_capturas: f64,
    pub angulo_de_alinhamento_graus: f64,
    pub angulo_fase_lenta_graus: f64,
    pub duracao_desaceleracao_s: f64,
    pub duracao_aceleracao_s: f64,
    pub tempo_de_exibicao_s: f64,
    pub espera_maxima_de_captura_s: f64,
    pub duracao_da_parada_s: f64,
    /// Tempo de espera da catraca na posição de recepção (com a bola assentada) antes de fechar e liberar para o corredor (3 segundos).
    #[serde(default = "espera_catraca_padrao")]
    pub espera_da_catraca_s: f64,
    /// Ligado: depois da espera inicial, o globo fica parado nos tubos até o comando de início, e
    /// a largada é bit a bit a automática, em qualquer instante (TASK-BG-008). Desligado: as bolas
    /// seguem se mexendo nos tubos, e o resultado depende do subpasso em que o início chega.
    #[serde(default = "congelar_carga_padrao")]
    pub congelar_carga_ate_o_inicio: bool,
}

fn espera_catraca_padrao() -> f64 {
    3.0
}

fn congelar_carga_padrao() -> bool {
    true
}

/// O que o ciclo lê do globo a cada subpasso.
#[derive(Debug, Clone, Copy, Default)]
pub struct Entradas {
    /// Ângulo do agitador (rad); a haste `k` fica em `angulo + k * 2π / hastes`
    pub angulo_agitador: f64,
    /// +1 ou -1: sentido de giro do agitador em torno de +z
    pub sentido_agitador: f64,
    pub hastes: usize,
    pub bolas_no_reservatorio: usize,
    /// Bola inteira dentro do bolso da gaveta
    pub bola_no_bolso: Option<usize>,
    /// Bolas abaixo da parede, no caminho da captura (bolso e canal)
    pub bolas_na_passagem: usize,
    /// Bola apoiada na comporta, no pé do canal
    pub bola_no_suporte: Option<usize>,
    /// Nenhuma bola atravessando a comporta
    pub comporta_livre: bool,
    /// A gaveta chegou à posição fechada
    pub gaveta_fechada: bool,
    /// Bolas paradas na bandeja
    pub bolas_paradas_na_bandeja: usize,
}

/// O que o ciclo manda o globo fazer.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Comandos {
    pub travas_abertas: bool,
    /// 0 = rotores parados, 1 = girando
    pub ligado: f64,
    /// 0 = rotação lenta, 1 = rotação normal; os dois rotores usam o mesmo valor
    pub mistura: f64,
    pub gaveta_aberta: bool,
    pub comporta_aberta: bool,
}

/// A haste que estava em `anterior` e chegou a `atual`, girando no `sentido`, passou por `alvo`?
/// Ângulos em radianos, em qualquer volta. Vale para a passagem de 2π para 0 e para os dois
/// sentidos; o passo precisa ser menor que meia volta.
pub fn cruzou_o_angulo(anterior: f64, atual: f64, alvo: f64, sentido: f64) -> bool {
    let avanco = ((atual - anterior) * sentido).rem_euclid(TAU);
    let falta = ((alvo - anterior) * sentido).rem_euclid(TAU);
    avanco > 0.0 && avanco < TAU / 2.0 && falta > 0.0 && falta <= avanco
}

/// Quanto o agitador girou entre dois subpassos, no sentido de giro (rad, sem sinal).
pub fn avanco_angular(anterior: f64, atual: f64, sentido: f64) -> f64 {
    let avanco = ((atual - anterior) * sentido).rem_euclid(TAU);
    if avanco < TAU / 2.0 {
        avanco
    } else {
        0.0
    }
}

/// Comporta do pé do canal: fechada, segura a bola exposta; abre e só volta a fechar com o
/// caminho livre.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Comporta {
    Fechada,
    /// Bola apoiada desde o instante guardado
    Expondo(f64),
    Aberta,
}

#[derive(Debug, Clone)]
pub struct CicloSorteio {
    pub config: CicloConfig,
    pub estado: EstadoSorteio,
    pub tempo: f64,
    /// Índices das bolas sorteadas, na ordem
    pub sorteadas: Vec<usize>,
    /// Capturas em que mais de uma bola passou pela gaveta (deve ficar em zero)
    pub capturas_com_mais_de_uma_bola: usize,
    /// Capturas que esgotaram a espera sem bola no bolso
    pub capturas_vazias: usize,
    /// Instante de cada captura (s)
    pub instantes_das_capturas: Vec<f64>,
    /// Haste que cruzou o alinhamento na última abertura
    pub haste_de_referencia: usize,
    iniciar: bool,
    inicio_do_estado: f64,
    voltas: f64,
    voltas_alvo: f64,
    giro_na_fase_lenta: f64,
    proxima_pa_no_buraco: bool,
    angulo_anterior: Option<f64>,
    capturou_neste_ciclo: bool,
    momento_da_captura: Option<f64>,
    ligado: f64,
    mistura: f64,
    comporta: Comporta,
}

impl CicloSorteio {
    /// `automatico`: parte sozinho depois da espera inicial; senão, espera `iniciar()`.
    pub fn novo(config: CicloConfig, automatico: bool) -> Self {
        Self {
            config,
            estado: EstadoSorteio::Loading,
            tempo: 0.0,
            sorteadas: Vec::new(),
            capturas_com_mais_de_uma_bola: 0,
            capturas_vazias: 0,
            instantes_das_capturas: Vec::new(),
            haste_de_referencia: 0,
            iniciar: automatico,
            inicio_do_estado: 0.0,
            voltas: 0.0,
            voltas_alvo: 0.0,
            giro_na_fase_lenta: 0.0,
            proxima_pa_no_buraco: false,
            angulo_anterior: None,
            capturou_neste_ciclo: false,
            momento_da_captura: None,
            ligado: 0.0,
            mistura: 1.0,
            comporta: Comporta::Fechada,
        }
    }

    /// Manda soltar as bolas (tecla do modo).
    pub fn iniciar(&mut self) {
        self.iniciar = true;
    }

    /// A última bola sorteada que já está na catraca há pelo menos `segundos` (TASK-RF-054: a TV da mesa
    /// mostra o número em 2D quando a câmera está desligada).
    pub fn sorteada_ha_pelo_menos(&self, segundos: f64) -> Option<usize> {
        self.sorteadas
            .iter()
            .zip(&self.instantes_das_capturas)
            .rev()
            .find(|(_, instante)| self.tempo - **instante >= segundos)
            .map(|(bola, _)| *bola)
    }

    /// O início já foi pedido (tecla ou modo automático), mesmo que a espera inicial ainda corra.
    pub fn iniciado(&self) -> bool {
        self.iniciar
    }

    /// Com `congelar_carga_ate_o_inicio`, o globo espera parado aqui: bolas nos tubos, início ainda
    /// não pedido, e o próximo subpasso já passaria da espera inicial. O subpasso que vem depois do
    /// comando é então o mesmo da largada automática, chegue o comando quando chegar (TASK-BG-008).
    /// A conta repete a de `passo` (`tempo += dt`, depois `no_estado()`), operação por operação,
    /// para o limite cair no mesmo subpasso.
    pub fn aguardando_inicio_na_carga(&self, dt: f64) -> bool {
        self.config.congelar_carga_ate_o_inicio
            && self.estado == EstadoSorteio::Loading
            && !self.iniciar
            && (self.tempo + dt) - self.inicio_do_estado >= self.config.espera_inicial_s
    }

    pub fn concluido(&self) -> bool {
        self.estado == EstadoSorteio::Finished
    }

    fn mudar(&mut self, estado: EstadoSorteio) {
        self.estado = estado;
        self.inicio_do_estado = self.tempo;
    }

    fn no_estado(&self) -> f64 {
        self.tempo - self.inicio_do_estado
    }

    /// Avança o ciclo um subpasso e devolve os comandos que valem nele.
    pub fn passo(&mut self, e: &Entradas, dt: f64) -> Comandos {
        self.tempo += dt;
        let c = self.config.clone();
        let avanco = self.angulo_anterior.map_or(0.0, |a| avanco_angular(a, e.angulo_agitador, e.sentido_agitador));
        let rampa = |valor: f64, alvo: f64, duracao: f64| -> f64 {
            let passo = if duracao > 0.0 { dt / duracao } else { 1.0 };
            if valor < alvo {
                (valor + passo).min(alvo)
            } else {
                (valor - passo).max(alvo)
            }
        };
        let mut gaveta_aberta = false;
        match self.estado {
            EstadoSorteio::Loading => {
                if self.iniciar && self.no_estado() >= c.espera_inicial_s {
                    self.mudar(EstadoSorteio::ReleasingBalls);
                }
            }
            EstadoSorteio::ReleasingBalls => {
                // A partida tem atraso próprio: uma bola pode apoiar na pá parada sob um
                // tubo. Esperar esvaziar antes de girar prolonga justamente essa obstrução.
                if self.no_estado() >= c.atraso_dos_rotores_s {
                    self.voltas = 0.0;
                    self.voltas_alvo = c.voltas_antes_da_primeira;
                    self.mudar(EstadoSorteio::Mixing);
                }
            }
            EstadoSorteio::Mixing => {
                self.ligado = rampa(self.ligado, 1.0, c.duracao_aceleracao_s);
                self.mistura = rampa(self.mistura, 1.0, c.duracao_aceleracao_s);
                self.voltas += avanco / TAU;
                if self.voltas >= self.voltas_alvo {
                    self.mudar(EstadoSorteio::WaitingForAlignment);
                }
            }
            EstadoSorteio::WaitingForAlignment => {
                self.ligado = rampa(self.ligado, 1.0, c.duracao_aceleracao_s);
                self.mistura = rampa(self.mistura, 1.0, c.duracao_aceleracao_s);
                let alvo = c.angulo_de_alinhamento_graus.to_radians();
                let hastes = e.hastes.max(1);
                if let Some(anterior) = self.angulo_anterior {
                    for k in 0..hastes {
                        let fase = k as f64 * TAU / hastes as f64;
                        if cruzou_o_angulo(anterior + fase, e.angulo_agitador + fase, alvo, e.sentido_agitador) {
                            self.haste_de_referencia = k;
                            self.giro_na_fase_lenta = 0.0;
                            self.proxima_pa_no_buraco = false;
                            self.capturou_neste_ciclo = false;
                            self.momento_da_captura = None;
                            self.mudar(EstadoSorteio::SlowingForCapture);
                            break;
                        }
                    }
                }
            }
            EstadoSorteio::SlowingForCapture => {
                self.mistura = rampa(self.mistura, 0.0, c.duracao_desaceleracao_s);
                let quase_lento = self.mistura <= 0.30;
                if quase_lento {
                    self.giro_na_fase_lenta += avanco;
                    self.verificar_proxima_pa_no_buraco(e);
                    self.registrar_captura(e);
                    if let Some(momento) = self.momento_da_captura
                        && self.tempo - momento >= c.espera_da_catraca_s
                    {
                        self.capturou_neste_ciclo = true;
                    }
                    gaveta_aberta = !self.capturou_neste_ciclo;
                }
                if self.mistura <= 0.0 {
                    self.mudar(EstadoSorteio::Capturing);
                }
            }
            EstadoSorteio::Capturing => {
                self.giro_na_fase_lenta += avanco;
                self.verificar_proxima_pa_no_buraco(e);
                self.registrar_captura(e);
                if let Some(momento) = self.momento_da_captura
                    && self.tempo - momento >= c.espera_da_catraca_s
                {
                    self.capturou_neste_ciclo = true;
                }
                gaveta_aberta = !self.capturou_neste_ciclo;
                let fase_cumprida = self.proxima_pa_no_buraco
                    || self.giro_na_fase_lenta >= (c.angulo_fase_lenta_graus + 15.0).to_radians();
                let esgotou = self.no_estado() >= c.espera_maxima_de_captura_s;
                if !self.capturou_neste_ciclo && self.momento_da_captura.is_none() && esgotou {
                    // Nenhuma bola caiu: fecha a gaveta e mistura de novo antes de tentar outra vez.
                    self.capturas_vazias += 1;
                    self.capturou_neste_ciclo = true;
                }
                if self.capturou_neste_ciclo && e.gaveta_fechada && (fase_cumprida || esgotou) {
                    if self.sorteadas.len() >= c.quantidade_sorteada {
                        self.mudar(EstadoSorteio::Finishing);
                    } else {
                        self.mudar(EstadoSorteio::ReturningToNormalSpeed);
                    }
                }
            }
            EstadoSorteio::ReturningToNormalSpeed => {
                self.mistura = rampa(self.mistura, 1.0, c.duracao_aceleracao_s);
                if self.mistura >= 1.0 {
                    self.voltas = 0.0;
                    self.voltas_alvo = c.voltas_entre_capturas;
                    self.mudar(EstadoSorteio::Mixing);
                }
            }
            EstadoSorteio::Finishing => {
                self.ligado = rampa(self.ligado, 0.0, c.duracao_da_parada_s);
                let todas = e.bolas_paradas_na_bandeja >= self.sorteadas.len();
                if self.ligado <= 0.0 && ((todas && self.comporta == Comporta::Fechada) || self.no_estado() >= 30.0) {
                    self.mudar(EstadoSorteio::Finished);
                }
            }
            EstadoSorteio::Finished => {}
        }
        self.angulo_anterior = Some(e.angulo_agitador);

        // Comporta do pé do canal, independente da mistura.
        self.comporta = match self.comporta {
            Comporta::Fechada => e.bola_no_suporte.map_or(Comporta::Fechada, |_| Comporta::Expondo(self.tempo)),
            Comporta::Expondo(desde) => {
                if e.bola_no_suporte.is_none() {
                    Comporta::Fechada
                } else if self.tempo - desde >= c.tempo_de_exibicao_s {
                    Comporta::Aberta
                } else {
                    Comporta::Expondo(desde)
                }
            }
            Comporta::Aberta => {
                if e.bola_no_suporte.is_none() && e.comporta_livre {
                    Comporta::Fechada
                } else {
                    Comporta::Aberta
                }
            }
        };

        Comandos {
            travas_abertas: !matches!(self.estado, EstadoSorteio::Loading),
            ligado: self.ligado,
            mistura: self.mistura,
            gaveta_aberta,
            comporta_aberta: self.comporta == Comporta::Aberta,
        }
    }

    /// Detecta quando a próxima pá do agitador cruza o buraco inferior (`angulo_de_alinhamento_graus`),
    /// após a primeira pá já ter passado, para disparar a retomada à velocidade normal no ponto exato.
    fn verificar_proxima_pa_no_buraco(&mut self, e: &Entradas) {
        if self.proxima_pa_no_buraco
            || self.giro_na_fase_lenta < (0.5 * self.config.angulo_fase_lenta_graus).to_radians()
        {
            return;
        }
        let Some(anterior) = self.angulo_anterior else {
            return;
        };
        let alvo = self.config.angulo_de_alinhamento_graus.to_radians();
        let hastes = e.hastes.max(1);
        for k in 0..hastes {
            let fase = k as f64 * TAU / hastes as f64;
            if cruzou_o_angulo(anterior + fase, e.angulo_agitador + fase, alvo, e.sentido_agitador) {
                self.proxima_pa_no_buraco = true;
                break;
            }
        }
    }

    /// A primeira bola inteira no bolso é a sorteada do ciclo; a catraca aguarda o tempo de retenção antes de fechar.
    fn registrar_captura(&mut self, e: &Entradas) {
        if self.capturou_neste_ciclo || self.momento_da_captura.is_some() {
            return;
        }
        if let Some(bola) = e.bola_no_bolso {
            self.momento_da_captura = Some(self.tempo);
            if e.bolas_na_passagem > 1 {
                self.capturas_com_mais_de_uma_bola += 1;
            }
            if !self.sorteadas.contains(&bola) {
                self.sorteadas.push(bola);
                self.instantes_das_capturas.push(self.tempo);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sorteada_aparece_depois_do_tempo_na_catraca() {
        let mut ciclo = CicloSorteio::novo(config(), true);
        assert_eq!(ciclo.sorteada_ha_pelo_menos(1.0), None);
        ciclo.sorteadas = vec![12, 7];
        ciclo.instantes_das_capturas = vec![5.0, 14.0];
        ciclo.tempo = 14.5;
        assert_eq!(ciclo.sorteada_ha_pelo_menos(1.0), Some(12), "a 7 ainda não fez 1 s na catraca");
        ciclo.tempo = 15.0;
        assert_eq!(ciclo.sorteada_ha_pelo_menos(1.0), Some(7));
    }

    fn config() -> CicloConfig {
        CicloConfig {
            quantidade_sorteada: 2,
            espera_inicial_s: 0.1,
            atraso_dos_rotores_s: 0.2,
            voltas_antes_da_primeira: 2.0,
            voltas_entre_capturas: 1.0,
            angulo_de_alinhamento_graus: 270.0,
            angulo_fase_lenta_graus: 120.0,
            duracao_desaceleracao_s: 0.2,
            duracao_aceleracao_s: 0.2,
            tempo_de_exibicao_s: 0.5,
            espera_maxima_de_captura_s: 3.0,
            duracao_da_parada_s: 0.2,
            espera_da_catraca_s: 3.0,
            congelar_carga_ate_o_inicio: true,
        }
    }

    #[test]
    fn congelamento_ligado_por_padrao() {
        let mut json: serde_json::Value =
            serde_json::from_str(include_str!("../../../assets/sorteio/globo_stresa.json")).expect("JSON do globo");
        let ciclo = json["ciclo"].as_object_mut().expect("ciclo");
        assert_eq!(ciclo.remove("congelar_carga_ate_o_inicio"), Some(serde_json::Value::Bool(true)), "o JSON declara o campo ligado");
        let sem_o_campo: CicloConfig = serde_json::from_value(json["ciclo"].clone()).expect("ciclo sem o campo");
        assert!(sem_o_campo.congelar_carga_ate_o_inicio, "sem o campo, a regra fica ligada");
    }

    #[test]
    fn sorteio_alinhamento_detectado_por_cruzamento() {
        let g = |graus: f64| graus.to_radians();
        // Passou pelo alvo no meio do passo.
        assert!(cruzou_o_angulo(g(268.0), g(272.0), g(270.0), 1.0));
        // Chegou exatamente no alvo: conta nesse passo, e não de novo no seguinte.
        assert!(cruzou_o_angulo(g(268.0), g(270.0), g(270.0), 1.0));
        assert!(!cruzou_o_angulo(g(270.0), g(272.0), g(270.0), 1.0));
        // Ainda não chegou e já passou.
        assert!(!cruzou_o_angulo(g(260.0), g(264.0), g(270.0), 1.0));
        assert!(!cruzou_o_angulo(g(272.0), g(276.0), g(270.0), 1.0));
        // Passagem de 2π para 0, nos dois sentidos.
        assert!(cruzou_o_angulo(g(359.0), g(1.0), g(0.0), 1.0));
        assert!(cruzou_o_angulo(g(1.0), g(359.0), g(0.0), -1.0));
        assert!(cruzou_o_angulo(g(359.0), g(361.0), g(0.0), 1.0));
        // Sentido negativo: o ângulo diminui; quem vem de cima cruza, quem vem de baixo não.
        assert!(cruzou_o_angulo(g(272.0), g(268.0), g(270.0), -1.0));
        assert!(!cruzou_o_angulo(g(268.0), g(272.0), g(270.0), -1.0));
        // Ângulos em voltas diferentes.
        assert!(cruzou_o_angulo(g(268.0) + TAU, g(272.0) + TAU, g(270.0) - TAU, 1.0));
        // Parado não cruza.
        assert!(!cruzou_o_angulo(g(270.0), g(270.0), g(270.0), 1.0));
    }

    /// Globo de mentira: o agitador gira na rotação que o ciclo manda e uma bola cai no bolso
    /// meio segundo depois de a gaveta abrir.
    struct GloboFalso {
        angulo: f64,
        sentido: f64,
        gaveta: f64,
        aberta_ha: f64,
        no_bolso: Option<usize>,
        no_suporte: Option<(usize, f64)>,
        na_bandeja: usize,
        proxima: usize,
    }

    impl GloboFalso {
        fn entradas(&self) -> Entradas {
            Entradas {
                angulo_agitador: self.angulo,
                sentido_agitador: self.sentido,
                hastes: 3,
                bolas_no_reservatorio: 0,
                bola_no_bolso: self.no_bolso,
                bolas_na_passagem: usize::from(self.no_bolso.is_some()),
                bola_no_suporte: self.no_suporte.map(|(b, _)| b),
                comporta_livre: true,
                gaveta_fechada: self.gaveta <= 0.0,
                bolas_paradas_na_bandeja: self.na_bandeja,
            }
        }

        fn aplicar(&mut self, c: &Comandos, dt: f64) {
            let rpm = c.ligado * (8.0 + (57.0 - 8.0) * c.mistura);
            self.angulo = (self.angulo + self.sentido * rpm * TAU / 60.0 * dt).rem_euclid(TAU);
            let alvo = if c.gaveta_aberta { 1.0 } else { 0.0 };
            self.gaveta = if self.gaveta < alvo { (self.gaveta + dt / 0.25).min(alvo) } else { (self.gaveta - dt / 0.25).max(alvo) };
            if c.gaveta_aberta && self.gaveta >= 1.0 {
                self.aberta_ha += dt;
                if self.aberta_ha >= 0.5 && self.no_bolso.is_none() {
                    self.no_bolso = Some(self.proxima);
                    self.proxima += 7;
                }
            } else {
                self.aberta_ha = 0.0;
            }
            if self.gaveta <= 0.0 {
                if let Some(b) = self.no_bolso.take() {
                    self.no_suporte = Some((b, 0.0));
                }
            }
            if c.comporta_aberta && self.no_suporte.take().is_some() {
                self.na_bandeja += 1;
            }
        }
    }

    #[test]
    fn sorteio_ciclo_abre_no_alinhamento_e_os_rotores_desaceleram_e_retomam_juntos() {
        for sentido in [1.0, -1.0] {
            let dt = 1.0 / 960.0;
            let mut ciclo = CicloSorteio::novo(config(), true);
            let mut globo = GloboFalso {
                angulo: 0.3,
                sentido,
                gaveta: 0.0,
                aberta_ha: 0.0,
                no_bolso: None,
                no_suporte: None,
                na_bandeja: 0,
                proxima: 4,
            };
            let mut estados = vec![ciclo.estado];
            let mut angulo_na_abertura = Vec::new();
            let mut menor_mistura_na_captura: f64 = 1.0;
            let mut gaveta_aberta_fora_da_captura = false;
            for _ in 0..(60.0 / dt) as usize {
                let antes = ciclo.estado;
                let c = ciclo.passo(&globo.entradas(), dt);
                if ciclo.estado != antes {
                    estados.push(ciclo.estado);
                    if ciclo.estado == EstadoSorteio::SlowingForCapture {
                        let fase = ciclo.haste_de_referencia as f64 * TAU / 3.0;
                        angulo_na_abertura.push((globo.angulo + fase).rem_euclid(TAU).to_degrees());
                    }
                }
                let capturando = matches!(ciclo.estado, EstadoSorteio::SlowingForCapture | EstadoSorteio::Capturing);
                if c.gaveta_aberta && !capturando {
                    gaveta_aberta_fora_da_captura = true;
                }
                if ciclo.estado == EstadoSorteio::Capturing {
                    menor_mistura_na_captura = menor_mistura_na_captura.min(c.mistura);
                }
                if ciclo.estado == EstadoSorteio::Mixing && ciclo.no_estado() > 0.3 {
                    assert!(c.mistura >= 1.0 && c.ligado >= 1.0, "a mistura não voltou à rotação normal");
                }
                globo.aplicar(&c, dt);
                if ciclo.concluido() {
                    break;
                }
            }
            use EstadoSorteio::*;
            assert_eq!(
                estados,
                vec![
                    Loading,
                    ReleasingBalls,
                    Mixing,
                    WaitingForAlignment,
                    SlowingForCapture,
                    Capturing,
                    ReturningToNormalSpeed,
                    Mixing,
                    WaitingForAlignment,
                    SlowingForCapture,
                    Capturing,
                    Finishing,
                    Finished
                ],
                "sentido {sentido}"
            );
            assert_eq!(ciclo.sorteadas, vec![4, 11]);
            assert_eq!(ciclo.capturas_com_mais_de_uma_bola, 0);
            assert_eq!(globo.na_bandeja, 2);
            // A abertura acontece com uma haste na vertical inferior (270°), a menos de um subpasso.
            let passo_graus = 57.0 * 360.0 / 60.0 * dt;
            for a in &angulo_na_abertura {
                let desvio = (a - 270.0).abs();
                assert!(desvio <= passo_graus + 1e-9, "abriu a {a:.3}°, fora do alinhamento");
            }
            assert_eq!(angulo_na_abertura.len(), 2);
            assert!(menor_mistura_na_captura <= 0.0, "os rotores não chegaram à rotação lenta");
            assert!(!gaveta_aberta_fora_da_captura, "a gaveta abriu fora da captura");
        }
    }

    #[test]
    fn sorteio_segunda_bola_no_mesmo_ciclo_nao_conta() {
        let dt = 1.0 / 960.0;
        let mut ciclo = CicloSorteio::novo(config(), true);
        ciclo.estado = EstadoSorteio::Capturing;
        ciclo.ligado = 1.0;
        ciclo.mistura = 0.0;
        let mut e = Entradas { sentido_agitador: 1.0, hastes: 3, comporta_livre: true, ..Default::default() };
        // Gaveta aberta, bolso vazio.
        let c = ciclo.passo(&e, dt);
        assert!(c.gaveta_aberta);
        // A bola 9 cai no bolso: é registrada e a catraca aguarda os 3 segundos na posição aberta.
        e.bola_no_bolso = Some(9);
        e.bolas_na_passagem = 1;
        let c = ciclo.passo(&e, dt);
        assert!(c.gaveta_aberta, "a catraca deve aguardar os 3 segundos na posição aberta");
        assert_eq!(ciclo.sorteadas, vec![9]);
        // Avança o tempo até completar os 3 segundos da catraca:
        let passos_3s = (3.0 / dt).ceil() as usize;
        for _ in 0..passos_3s {
            ciclo.passo(&e, dt);
        }
        let c = ciclo.passo(&e, dt);
        assert!(!c.gaveta_aberta, "a catraca deve fechar após 3 segundos");
        // Outra bola aparece no bolso no mesmo ciclo: não entra no sorteio.
        e.bola_no_bolso = Some(21);
        let c = ciclo.passo(&e, dt);
        assert!(!c.gaveta_aberta);
        assert_eq!(ciclo.sorteadas, vec![9]);
        // Duas bolas na passagem no instante da captura ficam registradas como falha.
        let mut outro = CicloSorteio::novo(config(), true);
        outro.estado = EstadoSorteio::Capturing;
        e.bola_no_bolso = Some(3);
        e.bolas_na_passagem = 2;
        outro.passo(&e, dt);
        assert_eq!(outro.capturas_com_mais_de_uma_bola, 1);
    }

    #[test]
    fn sorteio_comporta_expoe_a_bola_e_so_fecha_com_o_caminho_livre() {
        let dt = 0.01;
        let mut ciclo = CicloSorteio::novo(config(), false);
        let mut e = Entradas { sentido_agitador: 1.0, hastes: 3, comporta_livre: true, ..Default::default() };
        assert!(!ciclo.passo(&e, dt).comporta_aberta);
        e.bola_no_suporte = Some(5);
        let mut abriu_em = None;
        for k in 0..100 {
            if ciclo.passo(&e, dt).comporta_aberta {
                abriu_em = Some(k as f64 * dt);
                break;
            }
        }
        let abriu_em = abriu_em.expect("a comporta não abriu");
        assert!((abriu_em - 0.5).abs() < 0.03, "abriu depois de {abriu_em:.2} s, e não de 0,5 s");
        // A bola está atravessando: a comporta continua aberta.
        e.bola_no_suporte = None;
        e.comporta_livre = false;
        assert!(ciclo.passo(&e, dt).comporta_aberta);
        e.comporta_livre = true;
        assert!(!ciclo.passo(&e, dt).comporta_aberta);
        // Sem a ordem de iniciar, o ciclo não sai da carga.
        assert_eq!(ciclo.estado, EstadoSorteio::Loading);
        assert!(!ciclo.passo(&e, dt).travas_abertas);
        ciclo.iniciar();
        for _ in 0..20 {
            ciclo.passo(&e, dt);
        }
        assert_eq!(ciclo.estado, EstadoSorteio::ReleasingBalls);
    }

    #[test]
    fn sorteio_retoma_velocidade_quando_proxima_pa_cruza_o_buraco() {
        let dt = 1.0 / 960.0;
        let mut cfg = config();
        cfg.duracao_desaceleracao_s = 1.4;
        cfg.duracao_aceleracao_s = 1.5;
        cfg.espera_da_catraca_s = 0.5;
        let mut ciclo = CicloSorteio::novo(cfg, true);
        let mut globo = GloboFalso {
            angulo: 0.3,
            sentido: 1.0,
            gaveta: 0.0,
            aberta_ha: 0.0,
            no_bolso: None,
            no_suporte: None,
            na_bandeja: 0,
            proxima: 4,
        };
        let mut angulo_na_retomada = None;
        for _ in 0..(40.0 / dt) as usize {
            let antes = ciclo.estado;
            let c = ciclo.passo(&globo.entradas(), dt);
            if antes == EstadoSorteio::Capturing && ciclo.estado == EstadoSorteio::ReturningToNormalSpeed {
                let melhor = (0..3)
                    .map(|k| {
                        let a = (globo.angulo + k as f64 * TAU / 3.0).rem_euclid(TAU).to_degrees();
                        (a - 270.0).abs()
                    })
                    .fold(f64::INFINITY, f64::min);
                angulo_na_retomada = Some(melhor);
                break;
            }
            globo.aplicar(&c, dt);
        }
        let desvio = angulo_na_retomada.expect("não entrou em ReturningToNormalSpeed");
        assert!(desvio < 2.0, "retomou velocidade com a pá a {desvio:.2}° do buraco (esperado ≈ 0°)");
    }
}
