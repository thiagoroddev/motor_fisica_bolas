// Benchmark de engines (E11 · TASK-SPIKE-018): UI HTML/DOM adaptada diretamente do Bevy e painel.gd,
// com placares animados (destaque dourado para pos.y >= 0.689 m e pop ease-out-back nos 6 círculos).

import { IMPLEMENTADAS, indisponiveis } from './efeitos.js';

const $ = (id) => document.getElementById(id);

const CATS_ATALHOS = [
  ['SORTEIO', [['Espaço', 'Medir benchmark (70 s)'], ['1 / 2 / 3', 'Presets Mínima / Média / Alta'], ['R', 'Reiniciar'], ['P', 'Pausar / continuar'], ['C', 'Câmera lenta (0,25×)']]],
  ['GLOBOS', [['Q', 'Mais um globo (até 7)'], ['E', 'Menos um globo']]],
  ['CÂMERA', [['F1 a F7', 'Câmeras do globo 1 a 7'], ['0', 'Visão geral (todos os globos)'], ['X / Shift+X', 'Próxima / anterior câmera'], ['V', 'Prévia da CAM 2'], ['A / D', 'Orbitar (ou botão direito)'], ['Setas', 'Mover (ou botão do meio)'], ['Roda', 'Zoom']]],
  ['PAINÉIS', [['K', 'Atalhos (este painel)'], ['G', 'Gráficos'], ['I', 'Info técnica'], ['F / F9', 'Desempenho (FPS)'], ['B', 'Placar'], ['N', 'Cartão do benchmark'], ['T', 'Tema claro / escuro'], ['H / F10', 'Ocultar toda a interface'], ['Esc', 'Fechar painel aberto']]],
  ['LOCAL E MODO', [['?reproduzir', 'Reproduz semente / referência'], ['?semente=N', 'Semente inicial do globo 1']]],
  ['ÁUDIO', [['M', 'Música liga / desliga'], ['- / +', 'Volume']]],
];

function criarEsferaDom(indice, tamanho) {
  const root = document.createElement('div');
  root.className = 'esfera';
  root.style.width = `${tamanho}px`;
  root.style.height = `${tamanho}px`;
  const disco = document.createElement('div');
  disco.className = 'esfera-disco';
  disco.style.fontSize = `${Math.round(tamanho * 0.36)}px`;
  disco.textContent = String(indice);
  root.appendChild(disco);
  return { root, disco, num: -1 };
}

function atualizarEsferaDom(slot, indice, numero, paleta) {
  if (slot.num === numero) return;
  slot.num = numero;
  if (numero <= 0) {
    slot.root.style.background = 'rgba(20, 36, 66, 0.55)';
    slot.root.style.borderColor = 'rgba(148, 189, 235, 0.6)';
    slot.disco.style.background = 'transparent';
    slot.disco.style.color = 'rgba(200, 214, 240, 0.65)';
    slot.disco.textContent = String(indice);
    return;
  }
  const c = paleta[String(numero % 10)];
  const to255 = (x) => Math.round(x * 255);
  const clara = c[0] > 0.85 && c[1] > 0.85 && c[2] > 0.80;
  slot.root.style.background = `rgb(${to255(c[0])}, ${to255(c[1])}, ${to255(c[2])})`;
  slot.root.style.borderColor = 'rgba(245, 248, 255, 0.65)';
  slot.disco.style.background = clara ? 'rgb(30, 33, 38)' : 'rgb(247, 242, 230)';
  slot.disco.style.color = clara ? 'rgb(247, 242, 230)' : 'rgb(20, 23, 28)';
  slot.disco.textContent = String(numero).padStart(2, '0');
}

function escalaPopSlot(progresso, temNumero) {
  if (!temNumero || progresso >= 1) return 1;
  const u = Math.max(0, Math.min(1, progresso)) - 1;
  const sOv = 1.25;
  const back = 1 + (sOv + 1) * u * u * u + sOv * u * u;
  return 0.28 + (1 - 0.28) * back;
}

export class PainelUI {
  constructor(ctx) {
    this.ctx = ctx;
    this.placarVisivel = true;
    this.benchVisivel = true;
    this.ocultarTodaUI = false;
    this.controles = {};
    this.botoesPreset = {};
    this.cardsMulti = [];
    this.placar1gSlots = [];
    this.placar1gDestaqueSlot = null;
    this.animGlobos = Array.from({ length: 7 }, () => ({
      numeroDestaque: 0,
      progressoDestaque: 0,
      numerosSlots: Array(6).fill(0),
      progressoSlots: Array(6).fill(0),
    }));
    this._frames1s = [];
    this._frames5s = [];
    this._ultimoMs = 0;
    this._ultimoTextoMs = 0;
  }

  montar() {
    $('gaveta-titulo').textContent = `GRÁFICOS · BABYLON ${this.ctx.versaoEngine}`;
    $('campo-servidor').value = location.origin;
    this._montarAtalhos();
    this._montarGaveta();
    this._montarPlacares();
    this._ligarBotoes();
    this.atualizarAudio();
    this.atualizarGlobos();
    this.atualizarBenchmark();
  }

  servidor() {
    return $('campo-servidor').value.trim().replace(/\/+$/, '');
  }

  _montarAtalhos() {
    const g = $('atalhos-grade');
    g.replaceChildren();
    for (const [titulo, itens] of CATS_ATALHOS) {
      const col = document.createElement('div');
      const ct = document.createElement('div');
      ct.className = 'sec-tit';
      ct.textContent = titulo;
      col.appendChild(ct);
      for (const [tecla, desc] of itens) {
        const l = document.createElement('div');
        l.className = 'atalho-item';
        const kb = document.createElement('span');
        kb.className = 'tecla-badge';
        kb.textContent = tecla;
        const d = document.createElement('span');
        d.textContent = desc;
        l.append(kb, d);
        col.appendChild(l);
      }
      g.appendChild(col);
    }
  }

  _montarGaveta() {
    for (const btn of document.querySelectorAll('[data-preset]')) {
      const id = btn.dataset.preset;
      this.botoesPreset[id] = btn;
      btn.onclick = () => {
        if (this.ctx.medida.rodando) return;
        if (id === 'personalizado') this.ctx.ativarPersonalizado();
        else this.ctx.aplicarPreset(id);
      };
    }

    const lista = $('gaveta-lista');
    lista.replaceChildren();
    const visiveis = this.ctx.configuracoesVisiveis();
    const ind = indisponiveis(this.ctx.caminho);
    for (const grupo of this.ctx.painelJson.grupos) {
      const doGrupo = visiveis.filter((c) => c.grupo === grupo.id);
      if (!doGrupo.length) continue;
      const gTit = document.createElement('div');
      gTit.className = 'sec-tit';
      gTit.textContent = grupo.rotulo;
      lista.appendChild(gTit);
      for (const c of doGrupo) {
        const id = c.id;
        const row = document.createElement('div');
        row.className = 'cfg-row';
        if (ind[id]) {
          row.classList.add('indisp');
          row.title = ind[id];
        }
        const lbl = document.createElement('span');
        lbl.className = 'cfg-lbl';
        lbl.textContent = c.rotulo;
        row.appendChild(lbl);

        if (c.tipo === 'escolha') {
          const sel = document.createElement('select');
          sel.className = 'cfg-select';
          const opcoes = this.ctx.opcoesDaEngine(c);
          for (const [val, rot] of Object.entries(opcoes)) {
            sel.add(new Option(rot, val));
          }
          sel.onchange = () => this.ctx.mudarChave(id, sel.value);
          row.appendChild(sel);
          this.controles[id] = { tipo: 'escolha', el: sel };
        } else if (c.tipo === 'valor') {
          const { min, max, passo } = c.faixa;
          const wrap = document.createElement('div');
          wrap.className = 'cfg-val';
          const bm = document.createElement('button');
          bm.textContent = '−';
          const valSpan = document.createElement('span');
          const bp = document.createElement('button');
          bp.textContent = '+';
          const ajustar = (delta) => {
            const atual = Number(this.ctx.estado[id]);
            const prox = Math.min(max, Math.max(min, Math.round((atual + delta) / passo) * passo));
            this.ctx.mudarChave(id, Number(prox.toFixed(4)));
          };
          bm.onclick = () => ajustar(-passo);
          bp.onclick = () => ajustar(passo);
          wrap.append(bm, valSpan, bp);
          row.appendChild(wrap);
          this.controles[id] = { tipo: 'valor', el: valSpan };
        } else {
          const btn = document.createElement('button');
          btn.className = 'cfg-toggle off';
          btn.textContent = 'OFF';
          btn.onclick = () => this.ctx.mudarChave(id, !this.ctx.estado[id]);
          row.appendChild(btn);
          this.controles[id] = { tipo: 'liga', el: btn };
        }
        lista.appendChild(row);
      }
    }
  }

  _montarPlacares() {
    this.placar1gDestaqueSlot = criarEsferaDom(0, 38);
    $('p1g-destaque').appendChild(this.placar1gDestaqueSlot.root);
    const p1gSlotsEl = $('p1g-slots');
    p1gSlotsEl.replaceChildren();
    for (let i = 0; i < 6; i++) {
      const s = criarEsferaDom(i + 1, 38);
      this.placar1gSlots.push(s);
      p1gSlotsEl.appendChild(s.root);
    }

    const col = $('coluna-multi');
    col.replaceChildren();
    this.cardsMulti = [];
    for (let k = 0; k < 7; k++) {
      const card = document.createElement('div');
      card.className = 'card card-multi';
      const cab = document.createElement('div');
      cab.className = 'multi-cab';
      const btnFoco = document.createElement('button');
      btnFoco.textContent = `G${k + 1} [${k + 1}]`;
      btnFoco.onclick = () => this.ctx.focarGlobo(k);
      const statusLbl = document.createElement('span');
      statusLbl.className = 'multi-status';
      statusLbl.textContent = `Pronto · 0/6 · s${k + 1}`;
      cab.append(btnFoco, statusLbl);

      const linhaBolas = document.createElement('div');
      linhaBolas.className = 'multi-bolas';
      const destaqueBox = document.createElement('div');
      destaqueBox.className = 'destaque-box';
      destaqueBox.hidden = true;
      const destaqueSlot = criarEsferaDom(0, 28);
      destaqueBox.appendChild(destaqueSlot.root);
      const sep = document.createElement('div');
      sep.className = 'multi-sep';
      sep.hidden = true;
      linhaBolas.append(destaqueBox, sep);

      const slots = [];
      for (let i = 0; i < 6; i++) {
        const s = criarEsferaDom(i + 1, 28);
        slots.push(s);
        linhaBolas.appendChild(s.root);
      }
      card.append(cab, linhaBolas);
      col.appendChild(card);
      this.cardsMulti.push({ card, btnFoco, statusLbl, destaqueBox, sep, destaqueSlot, slots });
    }
  }

  _ligarBotoes() {
    $('btn-atalhos').onclick = () => this.alternarAtalhos();
    $('btn-fechar-atalhos').onclick = () => this.fecharPainelAberto();
    $('btn-graficos').onclick = () => this.alternarGaveta();
    $('btn-info').onclick = () => this.alternarInfo();
    $('btn-musica').onclick = () => this.ctx.alternarMusica();
    $('btn-autoteste').onclick = () => this.ctx.fisica.autotesteIniciar();
    $('btn-medir').onclick = () => this.ctx.medir();
    $('btn-reiniciar').onclick = () => this.ctx.reiniciar();
    $('btn-ocultar-bench').onclick = () => this.alternarBenchmark();
    $('btn-globo-mais').onclick = () => this.ctx.alterarQuantidadeGlobos(1);
    $('btn-globo-menos').onclick = () => this.ctx.alterarQuantidadeGlobos(-1);
    $('btn-iniciar').onclick = () => this.ctx.iniciarSorteio();
    $('btn-pausar').onclick = () => this.ctx.alternarPausar();
    $('btn-lenta').onclick = () => this.ctx.alternarCameraLenta();
    $('btn-placar').onclick = () => this.alternarPlacar();
    $('btn-cam2').onclick = () => {
      this.ctx.cam2PreviewManual = !this.ctx.cam2PreviewManual;
      this.atualizarCam2();
      this.ctx.atualizarTvsECam2();
    };
    $('btn-camera').onclick = () => this.ctx.proximaCamera(1);
  }

  _atualizarBotoesTopo() {
    $('btn-atalhos').classList.toggle('ativo', !$('atalhos-card').hidden);
    $('btn-graficos').classList.toggle('ativo', !$('gaveta').hidden);
    $('btn-info').classList.toggle('ativo', !$('info-card').hidden);
  }

  _atualizarBenchmarkVisibilidade() {
    const suprimido = !$('atalhos-card').hidden || !$('info-card').hidden;
    $('bench-card').hidden = !this.benchVisivel || suprimido;
  }

  alternarGaveta() {
    $('gaveta').hidden = !$('gaveta').hidden;
    this._atualizarBotoesTopo();
  }

  alternarAtalhos() {
    $('atalhos-card').hidden = !$('atalhos-card').hidden;
    this._atualizarBenchmarkVisibilidade();
    this._atualizarBotoesTopo();
  }

  alternarInfo() {
    $('info-card').hidden = !$('info-card').hidden;
    this._atualizarBenchmarkVisibilidade();
    this._atualizarBotoesTopo();
  }

  alternarBenchmark() {
    this.benchVisivel = !this.benchVisivel;
    this._atualizarBenchmarkVisibilidade();
  }

  alternarDesempenho() {
    $('desempenho-card').hidden = !$('desempenho-card').hidden;
  }

  alternarPlacar() {
    this.placarVisivel = !this.placarVisivel;
    this.atualizarGlobos();
  }

  alternarOcultarTodaUI() {
    this.ocultarTodaUI = !this.ocultarTodaUI;
    $('ui').classList.toggle('oculto', this.ocultarTodaUI);
  }

  fecharPainelAberto() {
    if (!$('atalhos-card').hidden) $('atalhos-card').hidden = true;
    else if (!$('info-card').hidden) $('info-card').hidden = true;
    this._atualizarBenchmarkVisibilidade();
    this._atualizarBotoesTopo();
  }

  mouseSobreGaveta(x, y) {
    const g = $('gaveta');
    if (g.hidden) return false;
    const r = g.getBoundingClientRect();
    return x >= r.left && x <= r.right && y >= r.top && y <= r.bottom;
  }

  atualizar() {
    for (const [id, c] of Object.entries(this.controles)) {
      const val = this.ctx.estado[id];
      if (c.tipo === 'escolha') {
        c.el.value = String(val);
      } else if (c.tipo === 'liga') {
        const on = Boolean(val);
        c.el.textContent = on ? 'ON' : 'OFF';
        c.el.classList.toggle('ativo', on);
        c.el.classList.toggle('off', !on);
      } else if (c.tipo === 'valor') {
        c.el.textContent = Number(val).toFixed(2);
      }
    }
    for (const [id, btn] of Object.entries(this.botoesPreset)) {
      const ativo = id === 'personalizado'
        ? this.ctx.personalizado
        : (id === this.ctx.presetOrigem && !this.ctx.personalizado);
      btn.classList.toggle('ativo', ativo);
      btn.classList.toggle('off', !ativo);
    }
    const pilula = $('preset-pilula');
    if (pilula) {
      const baseRot = String(this.ctx.painelJson.presets[this.ctx.presetOrigem]?.rotulo ?? this.ctx.presetOrigem).toUpperCase();
      pilula.textContent = this.ctx.personalizado ? `PERSONALIZADO (${baseRot})` : baseRot;
      pilula.classList.toggle('personalizado', this.ctx.personalizado);
    }
    this.atualizarCam2();
    this.atualizarBenchmark();
  }

  atualizarGlobos() {
    const n = this.ctx.nGlobos;
    $('lbl-qtd-globos').textContent = `${n} / 7`;
    $('local-pilula').textContent = this.ctx.localPilulaTexto();
    $('selo-origem').textContent = this.ctx.seloOrigemTexto();
    $('placar-1g').hidden = !(this.placarVisivel && n === 1);
    $('coluna-multi').hidden = !(this.placarVisivel && n > 1);
    for (let k = 0; k < this.cardsMulti.length; k++) {
      const d = this.cardsMulti[k];
      d.card.hidden = k >= n;
      const focado = k === this.ctx.globoFocado && !this.ctx.grupoGeral;
      d.btnFoco.classList.toggle('azul', focado);
    }
    this.atualizarCam2();
    this.atualizarBenchmark();
  }

  atualizarAudio() {
    const b = $('btn-musica');
    b.textContent = `Música [M]: ${this.ctx.musicaAtiva ? 'ON' : 'OFF'}`;
    b.classList.toggle('ativo', this.ctx.musicaAtiva);
    b.classList.toggle('off', !this.ctx.musicaAtiva);
  }

  atualizarCam2() {
    const vis = this.ctx.nGlobos === 1 && Boolean(this.ctx.estado.camera_mesa) && (this.ctx.cam2CapturaAtiva || this.ctx.cam2PreviewManual);
    $('cam2-card').hidden = !vis;
    $('btn-cam2').classList.toggle('ativo', this.ctx.cam2PreviewManual);
    $('btn-cam2').classList.toggle('off', !this.ctx.cam2PreviewManual);
  }

  atualizarBenchmark() {
    const baseRot = String(this.ctx.painelJson.presets[this.ctx.presetOrigem]?.rotulo ?? this.ctx.presetOrigem).toUpperCase();
    const presetRot = this.ctx.personalizado ? `PERSONALIZADO (${baseRot})` : baseRot;
    const carga = `${this.ctx.nGlobos} globo(s), casos de referência 1 a ${this.ctx.nGlobos} · ${presetRot}`;
    if (this.ctx.medida.rodando) {
      $('bench-texto').textContent = `${carga}\nMedindo ${this.ctx.tempoDoSorteio().toFixed(1)} / ${this.ctx.medida.roteiroS} s · câmera ${this.ctx.nomeCameraAtual()}`;
    } else if (this.ctx.medida.preparada) {
      $('bench-texto').textContent = `${carga}\nPreparando física inicial…`;
    } else {
      let base = `${carga}\nEspaço mede 70 s · R reinicia · N oculta o cartão · 1/2/3 Mínima/Média/Alta · F1–F7 globo · 0 geral · X câmera · T tema · Q/E globos`;
      if (this.ctx.modoReproduzir) base = `${carga}\nModo reproduzir: Iniciar roda a semente · Medir (botão) roda o benchmark de 70 s`;
      if (this.ctx.medida.resultado) base += `\n${this.ctx.medida.resultado}`;
      $('bench-texto').textContent = base;
    }
  }

  _atualizarAnimacoesPlacares(dt) {
    const paleta = this.ctx.bolaJson.cores_da_bola.paleta_por_final;
    for (let k = 0; k < this.ctx.nGlobos; k++) {
      const anim = this.animGlobos[k];
      const { confirmadas, emExibicao } = this.ctx.bolasPlacarGlobo(k);
      if (emExibicao > 0) {
        anim.numeroDestaque = emExibicao;
        anim.progressoDestaque = Math.min(1, anim.progressoDestaque + dt / 0.28);
      } else {
        anim.progressoDestaque = Math.max(0, anim.progressoDestaque - dt / 0.26);
        if (anim.progressoDestaque <= 0.001) anim.numeroDestaque = 0;
      }
      for (let s = 0; s < 6; s++) {
        const atual = s < confirmadas.length ? confirmadas[s] : 0;
        if (atual > 0) {
          if (anim.numerosSlots[s] !== atual) {
            anim.numerosSlots[s] = atual;
            anim.progressoSlots[s] = 0;
          } else {
            anim.progressoSlots[s] = Math.min(1, anim.progressoSlots[s] + dt / 0.34);
          }
        } else {
          anim.numerosSlots[s] = 0;
          anim.progressoSlots[s] = 0;
        }
      }
    }

    if (this.ctx.nGlobos === 1) {
      const a0 = this.animGlobos[0];
      const box = $('p1g-destaque');
      const temDest = a0.numeroDestaque > 0 && a0.progressoDestaque > 0.02;
      if (box.hidden !== !temDest) box.hidden = !temDest;
      if (temDest) {
        atualizarEsferaDom(this.placar1gDestaqueSlot, 0, a0.numeroDestaque, paleta);
        const esc = `scale(${a0.progressoDestaque.toFixed(3)})`;
        if (this.placar1gDestaqueSlot.escalaStr !== esc) {
          this.placar1gDestaqueSlot.escalaStr = esc;
          box.style.transform = esc;
        }
      }
      for (let i = 0; i < 6; i++) {
        const num = a0.numerosSlots[i];
        const slotDom = this.placar1gSlots[i];
        atualizarEsferaDom(slotDom, i + 1, num, paleta);
        const esc = `scale(${escalaPopSlot(a0.progressoSlots[i], num > 0).toFixed(3)})`;
        if (slotDom.escalaStr !== esc) {
          slotDom.escalaStr = esc;
          slotDom.root.style.transform = esc;
        }
      }
    } else {
      for (let k = 0; k < this.ctx.nGlobos; k++) {
        const ak = this.animGlobos[k];
        const card = this.cardsMulti[k];
        const temDest = ak.numeroDestaque > 0 && ak.progressoDestaque > 0.02;
        if (card.destaqueBox.hidden !== !temDest) card.destaqueBox.hidden = !temDest;
        if (card.sep.hidden !== !temDest) card.sep.hidden = !temDest;
        if (temDest) {
          atualizarEsferaDom(card.destaqueSlot, 0, ak.numeroDestaque, paleta);
          const esc = `scale(${ak.progressoDestaque.toFixed(3)})`;
          if (card.destaqueSlot.escalaStr !== esc) {
            card.destaqueSlot.escalaStr = esc;
            card.destaqueBox.style.transform = esc;
          }
        }
        for (let i = 0; i < 6; i++) {
          const num = ak.numerosSlots[i];
          const slotDom = card.slots[i];
          atualizarEsferaDom(slotDom, i + 1, num, paleta);
          const esc = `scale(${escalaPopSlot(ak.progressoSlots[i], num > 0).toFixed(3)})`;
          if (slotDom.escalaStr !== esc) {
            slotDom.escalaStr = esc;
            slotDom.root.style.transform = esc;
          }
        }
      }
    }
  }

  quadro(tSim, agoraMs) {
    const dt = this._ultimoMs > 0 ? Math.min(0.1, (agoraMs - this._ultimoMs) / 1000) : 1 / 60;
    if (this._ultimoMs > 0) {
      const dtMs = agoraMs - this._ultimoMs;
      this._frames1s.push({ t: agoraMs, dt: dtMs });
      this._frames5s.push({ t: agoraMs, dt: dtMs });
      while (this._frames1s.length && agoraMs - this._frames1s[0].t > 1000) this._frames1s.shift();
      while (this._frames5s.length && agoraMs - this._frames5s[0].t > 5000) this._frames5s.shift();
    }
    this._ultimoMs = agoraMs;
    this._atualizarAnimacoesPlacares(dt);

    if (agoraMs - this._ultimoTextoMs < 200) return;
    this._ultimoTextoMs = agoraMs;

    const m0 = this.ctx.fisica.metricasSlot(0);
    let maxR = m0.r;
    for (let k = 0; k < this.ctx.nGlobos; k++) {
      maxR = Math.max(maxR, this.ctx.fisica.metricasSlot(k).r);
    }
    const presetRot = this.ctx.personalizado
      ? `Personalizado (de ${this.ctx.painelJson.presets[this.ctx.presetOrigem].rotulo})`
      : this.ctx.painelJson.presets[this.ctx.presetOrigem].rotulo;

    let soma1s = 0;
    const dts1s = [];
    for (const f of this._frames1s) {
      soma1s += f.dt;
      dts1s.push(f.dt);
    }
    const fpsMed = soma1s > 0 ? this._frames1s.length / (soma1s / 1000) : 0;
    const frameMs = this._frames1s.length ? soma1s / this._frames1s.length : 0;
    let fps1pct = fpsMed;
    if (dts1s.length) {
      dts1s.sort((a, b) => b - a);
      const n1 = Math.max(1, Math.ceil(dts1s.length * 0.01));
      const piorMedia = dts1s.slice(0, n1).reduce((a, b) => a + b, 0) / n1;
      fps1pct = 1000 / Math.max(0.01, piorMedia);
    }
    let pior5s = 0;
    for (const f of this._frames5s) pior5s = Math.max(pior5s, f.dt);
    const fpsMin5s = pior5s > 0 ? 1000 / pior5s : 0;
    const passoMs = 1000 / this.ctx.passoHz;
    const fisicaMs = passoMs * maxR;
    const modoApi = this.ctx.caminho === 'webgpu' ? 'WebGPU' : 'WebGL2';

    $('desempenho-texto').textContent = [
      `DESEMPENHO [F] (${this.ctx.nGlobos}× globo · ${this.ctx.nGlobos * 60} bolas)`,
      `Babylon ${this.ctx.versaoEngine} (${modoApi}) · ${presetRot}`,
      `FPS: ${fpsMed.toFixed(1)} | 1% low: ${fps1pct.toFixed(1)} | mín 5s: ${fpsMin5s.toFixed(1)}`,
      `Frame: ${frameMs.toFixed(2)} ms (pior 5s: ${pior5s.toFixed(2)} ms)`,
      `Física: ${fisicaMs.toFixed(2)} / ${passoMs.toFixed(2)} ms (${this.ctx.passoHz} Hz × ${this.ctx.subpassos} sub)`,
    ].join('\n');

    $('btn-pausar').classList.toggle('ativo', this.ctx.pausado);
    $('btn-pausar').classList.toggle('off', !this.ctx.pausado);
    $('btn-lenta').classList.toggle('ativo', this.ctx.escalaTempo < 0.5);
    $('btn-lenta').classList.toggle('off', this.ctx.escalaTempo >= 0.5);

    if (this.ctx.medida.rodando || this.ctx.medida.preparada) this.atualizarBenchmark();

    if (!$('info-card').hidden) {
      const vel = this.ctx.pausado ? 'pausado' : (this.ctx.escalaTempo < 0.99 ? `câmera lenta ${this.ctx.escalaTempo.toFixed(2)}×` : 'tempo real');
      const d0 = this.ctx.fisica.digestFinalSlot(0);
      const d0Esp = this.ctx.fisica.digestEsperado(0);
      const rep = this.ctx.reproducaoInfo;
      $('info-texto').textContent = [
        'INFO TÉCNICA [I]',
        '',
        'SORTEIO',
        `Globos: ${this.ctx.nGlobos} de 7 (${this.ctx.nGlobos * 60} bolas)`,
        `Globo 1: ${rotuloTecnico(this.ctx.estadoGlobo(0))}`,
        `Tempo: ${vel} (${tSim.toFixed(1)} s)`,
        `Semente do globo 1: ${this.ctx.cenaSementeStr(0)}`,
        `Digest: ${d0 || `${d0Esp} (esperado)`}`,
        '',
        'LOCAL E CLIMA',
        `Local: ${rep.localidade}`,
        `Altitude: ${rep.altitudeM} m`,
        `Física ambiental: ${rep.modoFisica}`,
        `Clima: ${rep.origemClima}`,
        `Temperatura: ${rep.temperaturaC.toFixed(1)} °C`,
        `Pressão: ${rep.pressaoHpa.toFixed(1)} hPa`,
        `Umidade: ${rep.umidadePct.toFixed(0)}%`,
        '',
        'GLOBO 1',
        `Roda de pás: ${this.ctx.rpmRoda} rpm (${this.ctx.rpmRodaLento} na fase lenta)`,
        `Hastes: ${this.ctx.rpmAgitador} rpm (${this.ctx.rpmAgitadorLento} na fase lenta)`,
        '',
        'DESEMPENHO',
        `Física: ${fisicaMs.toFixed(2)} ms por passo de ${passoMs.toFixed(2)} ms`,
        `Áudio: ${this.ctx.musicaAtiva ? `Volume ${(this.ctx.volumeLin * 100).toFixed(0)}%` : 'MUDO'}`,
      ].join('\n');
    }

    if (this.ctx.nGlobos === 1) {
      const { confirmadas, emExibicao } = this.ctx.bolasPlacarGlobo(0);
      const est = this.ctx.estadoGlobo(0);
      $('p1g-titulo').textContent = est === 0 ? 'AGUARDANDO' : est === 8 ? 'CONCLUÍDO' : 'AO VIVO';
      $('p1g-sub').textContent = emExibicao > 0
        ? `Exibindo bola ${String(emExibicao).padStart(2, '0')} · ${confirmadas.length} / 6`
        : `${confirmadas.length} / 6 · Semente ${this.ctx.cenaSementeStr(0)}`;
      $('p1g-ponto').style.background = est === 8 ? '#6bd6ff' : est > 0 ? '#38eb8f' : '#fab247';
    } else {
      for (let k = 0; k < this.ctx.nGlobos; k++) {
        const { confirmadas, emExibicao } = this.ctx.bolasPlacarGlobo(k);
        const est = this.ctx.estadoGlobo(k);
        const card = this.cardsMulti[k];
        if (emExibicao > 0) {
          card.statusLbl.textContent = `Exibindo ${String(emExibicao).padStart(2, '0')} · ${confirmadas.length}/6`;
        } else {
          const fase = est === 8 ? 'Fim' : est > 0 ? 'Ativo' : 'Pronto';
          const sem = this.ctx.cenaSementeStr(k);
          const curto = sem.length <= 6 ? sem : `${sem.slice(0, 6)}…`;
          card.statusLbl.textContent = `${fase} · ${confirmadas.length}/6 · s${curto}`;
        }
      }
    }

    if (!$('cam2-card').hidden) {
      $('cam2-titulo').textContent = `CAM 2 · G${this.ctx.globoFocado + 1} CLOSE-UP [V]`;
    }

    const linhasAuto = [`física: ${m0.calculado_s.toFixed(1)} s calculados${m0.fim ? ' (fim)' : ''} · r ${maxR.toFixed(3)}`];
    if (m0.fim) {
      const d = this.ctx.fisica.digestFinalSlot(0);
      linhasAuto.push(`digest ${d} ${d === this.ctx.fisica.digestEsperado(0) ? '= referência' : '≠ referência'}`);
    }
    const a = this.ctx.fisica.autoteste;
    if (a.rodando || a.feitos > 0) {
      linhasAuto.push(`autoteste: ${a.iguais}/${a.feitos} iguais de ${a.total}${a.divergentes.length ? ` · div: ${a.divergentes.join(', ')}` : ''}`);
    }
    $('estado-autoteste').textContent = linhasAuto.join('\n');
  }
}

function rotuloTecnico(cod) {
  return ['bolas nos tubos', 'soltando bolas', 'misturando', 'alinhando catraca', 'desacelerando', 'capturando', 'acelerando', 'finalizando', 'concluído'][cod] ?? 'aguardando';
}
