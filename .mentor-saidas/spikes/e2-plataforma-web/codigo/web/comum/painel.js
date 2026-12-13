// Laboratório do E2 · F4 (TASK-SPIKE-009): painel de efeitos (?painel), comum ao Babylon e ao Three.
//
// As chaves espelham as do app nativo (src/sorteio/graficos_ui.rs): cada página diz o que a engine dela
// tem e liga cada chave a uma propriedade dela. O painel só desenha, guarda o estado e mede o FPS.
//
// - O estado vai no endereço (#efeitos=...): recarregar ou mandar o link repete a mesma imagem.
// - O FPS é o da página, medido no laço da engine (quadro(agora)), e não substitui o roteiro de medida.
// - Tecla P mostra e esconde o painel.

/** As chaves, na ordem do painel do app nativo. */
export const CHAVES = [
  { grupo: 'Luzes', id: 'luzes_area', rotulo: 'Luzes de área' },
  { grupo: 'Luzes', id: 'luzes_show', rotulo: 'Luzes de show' },
  { grupo: 'Luzes', id: 'sombras', rotulo: 'Sombras' },
  { grupo: 'Luzes', id: 'sombras_contato', rotulo: 'Sombras de contato' },
  { grupo: 'Luzes', id: 'neon', rotulo: 'Neon do globo' },
  { grupo: 'Luzes', id: 'ibl', rotulo: 'Reflexo do ambiente (IBL)' },
  { grupo: 'Atmosfera', id: 'neblina', rotulo: 'Neblina volumétrica' },
  { grupo: 'Atmosfera', id: 'ssao', rotulo: 'Oclusão (SSAO)' },
  { grupo: 'Atmosfera', id: 'ssr', rotulo: 'Reflexos na tela (SSR)' },
  { grupo: 'Imagem', id: 'aa', rotulo: 'Antisserrilhado', escolha: true },
  { grupo: 'Imagem', id: 'nitidez', rotulo: 'Nitidez' },
  { grupo: 'Imagem', id: 'bloom', rotulo: 'Bloom' },
  { grupo: 'Imagem', id: 'dof', rotulo: 'Profundidade de campo' },
  { grupo: 'Imagem', id: 'movimento', rotulo: 'Desfoque de movimento' },
  { grupo: 'Imagem', id: 'vinheta', rotulo: 'Vinheta' },
  { grupo: 'Imagem', id: 'saturacao', rotulo: 'Saturação 1,08' },
  { grupo: 'Imagem', id: 'aberracao', rotulo: 'Aberração cromática' },
  { grupo: 'Imagem', id: 'deband', rotulo: 'Deband' },
  { grupo: 'Tela', id: 'escala', rotulo: 'Resolução', escolha: true },
];

/** Rótulos das opções de antisserrilhado e de escala. */
export const OPCOES = {
  aa: { nenhum: 'nenhum', msaa: 'MSAA 4×', msaa_fxaa: 'MSAA 4× + FXAA', smaa: 'SMAA', taa: 'TAA' },
  escala: { 1: '100%', 0.75: '75%', 0.5: '50%' },
};

/** O normal (sem parâmetro): a cena do contrato, igual nas engines. */
export const ESTADO_NORMAL = {
  luzes_area: true, luzes_show: false, sombras: true, sombras_contato: false, neon: true, ibl: true,
  neblina: false, ssao: false, ssr: false,
  aa: 'msaa', nitidez: false, bloom: true, dof: false, movimento: false, vinheta: false, saturacao: false, aberracao: false, deband: false,
  escala: 1,
};

/** Estado inicial: o do perfil da página, com o que estiver no endereço por cima. */
export function lerEstado(doPerfil) {
  const estado = { ...ESTADO_NORMAL, ...doPerfil };
  const salvo = new URLSearchParams(location.hash.slice(1)).get('efeitos');
  for (const par of salvo ? salvo.split(',') : []) {
    const [id, v] = par.split(':');
    if (!(id in estado)) continue;
    // Valor fora das opções (endereço digitado ou de outra engine) fica com o do perfil.
    if (id === 'escala' && !(v in OPCOES.escala)) continue;
    if (id === 'aa' && !(v in OPCOES.aa)) continue;
    estado[id] = typeof estado[id] === 'boolean' ? v === '1' : id === 'escala' ? Number(v) : v;
  }
  return estado;
}

function gravarEstado(estado) {
  const v = Object.entries(estado).map(([id, x]) => `${id}:${typeof x === 'boolean' ? (x ? 1 : 0) : x}`).join(',');
  history.replaceState(null, '', `${location.pathname}${location.search}#efeitos=${v}`);
}

export class PainelEfeitos {
  /**
   * @param {object} o
   * @param {string} o.engine nome que aparece no título
   * @param {object} o.estado estado inicial (lerEstado)
   * @param {Record<string, string>} o.indisponivel chave → motivo, para o que a engine não tem
   * @param {string[]} o.opcoesAA as opções de antisserrilhado que a engine tem
   * @param {(id: string, valor: unknown, estado: object) => (void | Promise<void>)} o.aoMudar
   */
  constructor({ engine, estado, indisponivel = {}, opcoesAA, aoMudar }) {
    // O antisserrilhado de outra engine (o SMAA do Three aberto no Babylon) volta para o MSAA.
    if (!opcoesAA.includes(estado.aa)) estado.aa = 'msaa';
    this.estado = estado;
    this.aoMudar = aoMudar;
    this.tempos = [];
    this.ultimoTexto = 0;

    const caixa = document.createElement('div');
    caixa.id = 'efeitos';
    Object.assign(caixa.style, {
      position: 'fixed', left: '8px', bottom: '8px', maxHeight: 'calc(100vh - 16px)', overflowY: 'auto',
      background: 'rgba(4, 6, 11, 0.82)', color: '#dde4ee', font: '12px/1.35 system-ui, sans-serif',
      padding: '8px 10px', borderRadius: '6px', zIndex: 10, minWidth: '210px',
    });
    const titulo = document.createElement('div');
    titulo.innerHTML = `<b style="color:#7fd8ff">Efeitos · ${engine}</b> <span style="opacity:.6">(P esconde)</span>`;
    this.fps = document.createElement('div');
    Object.assign(this.fps.style, { fontWeight: 600, color: '#ffd27f', margin: '4px 0 6px' });
    this.fps.textContent = 'FPS: …';
    caixa.append(titulo, this.fps);

    let grupoAtual = null;
    this.controles = [];
    for (const ch of CHAVES) {
      if (ch.grupo !== grupoAtual) {
        grupoAtual = ch.grupo;
        const g = document.createElement('div');
        Object.assign(g.style, { margin: '6px 0 2px', opacity: 0.7, fontSize: '11px', textTransform: 'uppercase' });
        g.textContent = ch.grupo;
        caixa.append(g);
      }
      const linha = document.createElement('label');
      Object.assign(linha.style, { display: 'flex', gap: '6px', alignItems: 'center', margin: '1px 0' });
      const motivo = indisponivel[ch.id];
      let controle;
      if (ch.escolha) {
        controle = document.createElement('select');
        const opcoes = ch.id === 'aa' ? opcoesAA : Object.keys(OPCOES.escala);
        for (const op of opcoes) controle.add(new Option(OPCOES[ch.id][op], op));
        controle.value = String(estado[ch.id]);
        controle.onchange = () => this.mudar(ch.id, ch.id === 'escala' ? Number(controle.value) : controle.value);
        linha.append(`${ch.rotulo}: `, controle);
      } else {
        controle = document.createElement('input');
        controle.type = 'checkbox';
        controle.checked = Boolean(estado[ch.id]) && !motivo;
        controle.onchange = () => this.mudar(ch.id, controle.checked);
        linha.append(controle, ch.rotulo);
      }
      if (motivo) {
        controle.disabled = true;
        linha.style.opacity = 0.45;
        linha.title = motivo;
        linha.append(Object.assign(document.createElement('span'), { textContent: ' (não tem)', style: 'font-size:10px' }));
      }
      this.controles.push(controle);
      caixa.append(linha);
    }
    document.body.append(caixa);
    addEventListener('keydown', (e) => {
      if (e.key === 'p' || e.key === 'P') caixa.hidden = !caixa.hidden;
    });
    gravarEstado(estado);
  }

  async mudar(id, valor) {
    this.estado[id] = valor;
    gravarEstado(this.estado);
    for (const c of this.controles) c.inert = true;
    try {
      await this.aoMudar(id, valor, this.estado);
    } catch (erro) {
      console.error(`painel: ${id}`, erro);
    }
    for (const c of this.controles) c.inert = false;
  }

  /** Chamar a cada quadro desenhado, com o performance.now() do laço. */
  quadro(agora) {
    this.tempos.push(agora);
    while (this.tempos.length > 2 && agora - this.tempos[0] > 1000) this.tempos.shift();
    if (agora - this.ultimoTexto < 250 || this.tempos.length < 2) return;
    this.ultimoTexto = agora;
    const n = this.tempos.length - 1;
    const media = (this.tempos[n] - this.tempos[0]) / n;
    let pior = 0;
    for (let i = 1; i <= n; i++) pior = Math.max(pior, this.tempos[i] - this.tempos[i - 1]);
    this.fps.textContent = `FPS: ${(1000 / media).toFixed(1)} · ${media.toFixed(1)} ms · pior ${pior.toFixed(0)} ms`;
  }
}
