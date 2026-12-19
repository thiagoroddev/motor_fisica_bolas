// Benchmark de engines (E11 · TASK-SPIKE-027): ponte WebGL/WebGPU -> pool de 1..7 Web Workers
// determinísticos com fisica_web.wasm (mesmo worker/interpolação de Babylon/nucleo_nativo),
// além de telemetria web (User-Agent, origin, pacote_bytes, js_heap_mb, tela/DPR).

mergeInto(LibraryManager.library, {
  $E11WebState: {
    inited: false,
    infoStatus: 0, // 0=carregando, 1=pronto, -1=erro
    infoErro: '',
    sementes: [],
    esperados: [],
    slots: {},
    autoteste: { rodando: false, feitos: 0, iguais: 0, total: 0, divergentes: [], worker: null },

    urlWorker: function () {
      try {
        return new URL('fisica.worker.js', window.location.href).href;
      } catch (e) {
        return 'fisica.worker.js';
      }
    },

    allocStr: function (str) {
      var s = str == null ? '' : String(str);
      var len = lengthBytesUTF8(s) + 1;
      var ptr = _malloc(len);
      stringToUTF8(s, ptr, len);
      return ptr;
    },

    difAng: function (a, b) {
      var tau = 2 * Math.PI;
      var d = (b - a) % tau;
      if (d > Math.PI) d -= tau;
      else if (d <= -Math.PI) d += tau;
      return d;
    },

    interpolar: function (a, b, f, saida) {
      var CAB = 14;
      var POR_BOLA = 7;
      saida.set(a);
      saida[0] = a[0] + (b[0] - a[0]) * f;
      saida[2] = a[2] + E11WebState.difAng(a[2], b[2]) * f;
      saida[3] = a[3] + E11WebState.difAng(a[3], b[3]) * f;
      saida[4] = a[4] + E11WebState.difAng(a[4], b[4]) * f;
      saida[5] = a[5] + (b[5] - a[5]) * f;
      saida[6] = a[6] + (b[6] - a[6]) * f;
      for (var o = CAB; o < a.length; o += POR_BOLA) {
        saida[o] = a[o] + (b[o] - a[o]) * f;
        saida[o + 1] = a[o + 1] + (b[o + 1] - a[o + 1]) * f;
        saida[o + 2] = a[o + 2] + (b[o + 2] - a[o + 2]) * f;
        var dot =
          a[o + 3] * b[o + 3] +
          a[o + 4] * b[o + 4] +
          a[o + 5] * b[o + 5] +
          a[o + 6] * b[o + 6];
        var sinal = dot < 0 ? -1 : 1;
        var qx = a[o + 3] + (sinal * b[o + 3] - a[o + 3]) * f;
        var qy = a[o + 4] + (sinal * b[o + 4] - a[o + 4]) * f;
        var qz = a[o + 5] + (sinal * b[o + 5] - a[o + 5]) * f;
        var qw = a[o + 6] + (sinal * b[o + 6] - a[o + 6]) * f;
        var inv = 1 / (Math.hypot(qx, qy, qz, qw) || 1);
        saida[o + 3] = qx * inv;
        saida[o + 4] = qy * inv;
        saida[o + 5] = qz * inv;
        saida[o + 6] = qw * inv;
      }
      return saida;
    },

    encerrarSlot: function (slot) {
      var s = E11WebState.slots[slot];
      if (!s) return;
      if (s.worker) {
        try { s.worker.terminate(); } catch (e) {}
        s.worker = null;
      }
      delete E11WebState.slots[slot];
    },

    iniciarSlot: function (slot, sementeStr) {
      E11WebState.encerrarSlot(slot);
      var s = {
        sementeStr: String(sementeStr || '1'),
        worker: null,
        quadros: [],
        tempos: [],
        quadroLen: 0,
        bolas: 60,
        custoMs: 0,
        terminouCalculo: false,
        digest: '',
        esperas: 0,
        saida: null,
      };
      var w = new Worker(E11WebState.urlWorker());
      s.worker = w;
      w.onmessage = function (ev) {
        var m = ev.data;
        if (!m) return;
        if (m.tipo === 'pronto') {
          s.quadroLen = m.quadroLen;
          s.bolas = m.bolas;
          s.saida = new Float64Array(m.quadroLen);
        } else if (m.tipo === 'bloco') {
          for (var k = 0; k < m.nQuadros; k++) {
            var q = m.quadros.subarray(k * s.quadroLen, (k + 1) * s.quadroLen);
            s.quadros.push(q);
            s.tempos.push(q[0]);
          }
          s.custoMs += m.custoMs;
          if (m.fim) s.terminouCalculo = true;
        } else if (m.tipo === 'fim') {
          s.terminouCalculo = true;
          s.digest = m.digest || '';
          try { w.terminate(); } catch (e) {}
          s.worker = null;
        } else if (m.tipo === 'erro') {
          console.error('[E11 Unity Web] Worker globo ' + (slot + 1) + ':', m.mensagem);
        }
      };
      w.onerror = function (ev) {
        console.error('[E11 Unity Web] Erro worker globo ' + (slot + 1) + ':', ev.message || ev);
      };
      E11WebState.slots[slot] = s;
      w.postMessage({ tipo: 'sorteio', semente: s.sementeStr });
      return s.bolas;
    },
  },

  e11_fisica_iniciar_info__deps: ['$E11WebState'],
  e11_fisica_iniciar_info: function () {
    if (E11WebState.inited) return;
    E11WebState.inited = true;
    E11WebState.infoStatus = 0;
    try {
      var w = new Worker(E11WebState.urlWorker());
      w.onmessage = function (ev) {
        var m = ev.data;
        if (m && m.tipo === 'info_referencia') {
          E11WebState.sementes = m.sementes || [];
          E11WebState.esperados = m.esperados || [];
          E11WebState.infoStatus = 1;
          try { w.terminate(); } catch (e) {}
        } else if (m && m.tipo === 'erro') {
          E11WebState.infoErro = m.mensagem || 'erro worker';
          E11WebState.infoStatus = -1;
          try { w.terminate(); } catch (e) {}
          console.error('[E11 Unity Web] info_referencia falhou:', E11WebState.infoErro);
        }
      };
      w.onerror = function (ev) {
        E11WebState.infoErro = (ev && ev.message) || 'falha ao carregar fisica.worker.js';
        E11WebState.infoStatus = -1;
        try { w.terminate(); } catch (e) {}
        console.error('[E11 Unity Web] info_referencia erro:', E11WebState.infoErro);
      };
      w.postMessage({ tipo: 'info_referencia' });
    } catch (e) {
      E11WebState.infoErro = String(e);
      E11WebState.infoStatus = -1;
      console.error('[E11 Unity Web] Falha ao criar Worker:', e);
    }
  },

  e11_fisica_info_pronta__deps: ['$E11WebState'],
  e11_fisica_info_pronta: function () {
    return E11WebState.infoStatus;
  },

  e11_fisica_iniciar_slot__deps: ['$E11WebState'],
  e11_fisica_iniciar_slot: function (slot, sementePtr, rpm) {
    var sem = UTF8ToString(sementePtr);
    return E11WebState.iniciarSlot(slot, sem);
  },

  e11_fisica_reiniciar_slot__deps: ['$E11WebState'],
  e11_fisica_reiniciar_slot: function (slot) {
    var atual = E11WebState.slots[slot];
    var sem = atual ? atual.sementeStr : (E11WebState.sementes[slot] || '1');
    E11WebState.iniciarSlot(slot, sem);
    return 1;
  },

  e11_fisica_encerrar_slot__deps: ['$E11WebState'],
  e11_fisica_encerrar_slot: function (slot) {
    E11WebState.encerrarSlot(slot);
  },

  e11_fisica_encerrar_todos__deps: ['$E11WebState'],
  e11_fisica_encerrar_todos: function () {
    var keys = Object.keys(E11WebState.slots);
    for (var i = 0; i < keys.length; i++) {
      E11WebState.encerrarSlot(keys[i]);
    }
    if (E11WebState.autoteste.worker) {
      try { E11WebState.autoteste.worker.terminate(); } catch (e) {}
      E11WebState.autoteste.worker = null;
      E11WebState.autoteste.rodando = false;
    }
  },

  e11_fisica_quadro_len_slot__deps: ['$E11WebState'],
  e11_fisica_quadro_len_slot: function (slot) {
    var s = E11WebState.slots[slot];
    return s ? s.quadroLen : 0;
  },

  e11_fisica_quadro_em_slot__deps: ['$E11WebState'],
  e11_fisica_quadro_em_slot: function (slot, tS, destPtr, maxLen, contarEspera) {
    var s = E11WebState.slots[slot];
    if (!s || !s.tempos.length || !s.saida || s.quadroLen === 0 || s.quadroLen > maxLen) return 0;
    var tempos = s.tempos;
    var n = tempos.length;
    var q;
    if (tS <= tempos[0]) {
      s.saida.set(s.quadros[0]);
      q = s.saida;
    } else if (tS >= tempos[n - 1]) {
      if (contarEspera && !s.terminouCalculo) s.esperas += 1;
      s.saida.set(s.quadros[n - 1]);
      q = s.saida;
    } else {
      var lo = 0;
      var hi = n - 1;
      while (hi - lo > 1) {
        var mid = (lo + hi) >> 1;
        if (tempos[mid] <= tS) lo = mid;
        else hi = mid;
      }
      var dt = tempos[hi] - tempos[lo];
      var f = dt > 0 ? (tS - tempos[lo]) / dt : 0;
      q = E11WebState.interpolar(s.quadros[lo], s.quadros[hi], f, s.saida);
    }
    HEAPF64.set(q, destPtr >>> 3);
    return s.quadroLen;
  },

  e11_fisica_metricas_slot__deps: ['$E11WebState'],
  e11_fisica_metricas_slot: function (slot, destPtr, maxLen) {
    var s = E11WebState.slots[slot];
    if (!s || maxLen < 8) return 0;
    var calc = s.tempos.length > 0 ? s.tempos[s.tempos.length - 1] : 0;
    var custoS = s.custoMs / 1000.0;
    var base = destPtr >>> 3;
    HEAPF64[base + 0] = calc;
    HEAPF64[base + 1] = custoS;
    HEAPF64[base + 2] = calc > 0 ? custoS / calc : 0;
    HEAPF64[base + 3] = s.quadros.length;
    HEAPF64[base + 4] = s.esperas;
    HEAPF64[base + 5] = s.terminouCalculo ? 1 : 0;
    HEAPF64[base + 6] = s.bolas;
    HEAPF64[base + 7] = s.quadroLen;
    return 8;
  },

  e11_fisica_digest_final_slot__deps: ['$E11WebState'],
  e11_fisica_digest_final_slot: function (slot) {
    var s = E11WebState.slots[slot];
    return E11WebState.allocStr(s ? s.digest : '');
  },

  e11_fisica_referencia_quantos__deps: ['$E11WebState'],
  e11_fisica_referencia_quantos: function () {
    return E11WebState.sementes.length;
  },

  e11_fisica_referencia_semente__deps: ['$E11WebState'],
  e11_fisica_referencia_semente: function (i) {
    var sem = E11WebState.sementes[i] || '1';
    return E11WebState.allocStr(sem);
  },

  e11_fisica_referencia_esperado__deps: ['$E11WebState'],
  e11_fisica_referencia_esperado: function (i) {
    var esp = E11WebState.esperados[i] || '';
    return E11WebState.allocStr(esp);
  },

  e11_fisica_autoteste_iniciar__deps: ['$E11WebState'],
  e11_fisica_autoteste_iniciar: function () {
    var a = E11WebState.autoteste;
    if (a.rodando) return 0;
    var total = E11WebState.sementes.length;
    if (total <= 0) return 0;
    a.rodando = true;
    a.feitos = 0;
    a.iguais = 0;
    a.total = total;
    a.divergentes = [];
    var w = new Worker(E11WebState.urlWorker());
    a.worker = w;
    var idx = 0;
    w.onmessage = function (ev) {
      var m = ev.data;
      if (!m || m.tipo !== 'autoteste') return;
      a.feitos += 1;
      if (m.calculado === m.esperado) a.iguais += 1;
      else a.divergentes.push('#' + (idx + 1));
      idx += 1;
      if (idx < total) {
        w.postMessage({ tipo: 'autoteste', indice: idx });
      } else {
        a.rodando = false;
        try { w.terminate(); } catch (e) {}
        a.worker = null;
      }
    };
    w.onerror = function () {
      a.rodando = false;
      try { w.terminate(); } catch (e) {}
      a.worker = null;
    };
    w.postMessage({ tipo: 'autoteste', indice: 0 });
    return 1;
  },

  e11_fisica_autoteste_estado__deps: ['$E11WebState'],
  e11_fisica_autoteste_estado: function (destIntPtr) {
    var a = E11WebState.autoteste;
    var base = destIntPtr >>> 2;
    HEAP32[base + 0] = a.rodando ? 1 : 0;
    HEAP32[base + 1] = a.feitos;
    HEAP32[base + 2] = a.iguais;
    HEAP32[base + 3] = a.total;
  },

  e11_fisica_autoteste_diverg__deps: ['$E11WebState'],
  e11_fisica_autoteste_diverg: function () {
    return E11WebState.allocStr(E11WebState.autoteste.divergentes.join(', '));
  },

  e11_web_user_agent__deps: ['$E11WebState'],
  e11_web_user_agent: function () {
    var ua = (typeof navigator !== 'undefined' && navigator.userAgent) ? navigator.userAgent : '';
    return E11WebState.allocStr(ua);
  },

  e11_web_origin__deps: ['$E11WebState'],
  e11_web_origin: function () {
    var orig = (typeof window !== 'undefined' && window.location && window.location.origin) ? window.location.origin : '';
    return E11WebState.allocStr(orig);
  },

  e11_web_pacote_bytes: function () {
    try {
      if (typeof performance === 'undefined' || !performance.getEntriesByType) return 0;
      var total = 0;
      var nav = performance.getEntriesByType('navigation');
      for (var i = 0; i < nav.length; i++) total += (nav[i].transferSize || nav[i].encodedBodySize || 0);
      var res = performance.getEntriesByType('resource');
      for (var j = 0; j < res.length; j++) total += (res[j].transferSize || res[j].encodedBodySize || 0);
      return Math.round(total);
    } catch (e) {
      return 0;
    }
  },

  e11_web_js_heap_mb: function () {
    try {
      if (typeof performance !== 'undefined' && performance.memory && performance.memory.usedJSHeapSize > 0) {
        return performance.memory.usedJSHeapSize / (1024.0 * 1024.0);
      }
    } catch (e) {}
    return -1.0;
  },

  e11_web_device_memory_gb: function () {
    try {
      if (typeof navigator !== 'undefined' && navigator.deviceMemory > 0) {
        return Number(navigator.deviceMemory);
      }
    } catch (e) {}
    return -1.0;
  },

  e11_web_screen_width: function () {
    try {
      var dpr = (typeof window !== 'undefined' && window.devicePixelRatio) ? window.devicePixelRatio : 1;
      return Math.round((window.screen ? window.screen.width : window.innerWidth) * dpr);
    } catch (e) {
      return 0;
    }
  },

  e11_web_screen_height: function () {
    try {
      var dpr = (typeof window !== 'undefined' && window.devicePixelRatio) ? window.devicePixelRatio : 1;
      return Math.round((window.screen ? window.screen.height : window.innerHeight) * dpr);
    } catch (e) {
      return 0;
    }
  },

  e11_web_dpr: function () {
    try {
      return (typeof window !== 'undefined' && window.devicePixelRatio) ? window.devicePixelRatio : 1.0;
    } catch (e) {
      return 1.0;
    }
  },

  e11_web_marcar_pronto: function (rendPtr) {
    try {
      if (typeof window !== 'undefined') {
        window.__e11Pronto = true;
        window.__e11Renderizador = UTF8ToString(rendPtr);
      }
    } catch (e) {}
  },

  $E11WebAudio: {
    ctx: null,
    gainMusica: null,
    gainSfx: null,
    buffers: { musica: null, inicio: null, captura: null, conclusao: null },
    musicaSrc: null,
    musicaAtiva: true,
    volume: 0.7,
    carregando: false,
    listenersInstalados: false,

    garantirCtx: function () {
      if (E11WebAudio.ctx) return E11WebAudio.ctx;
      var AC = (typeof window !== 'undefined') && (window.AudioContext || window.webkitAudioContext);
      if (!AC) return null;
      var ctx = new AC();
      var gm = ctx.createGain();
      var gs = ctx.createGain();
      gm.gain.value = E11WebAudio.musicaAtiva ? E11WebAudio.volume * 0.45 : 0;
      gs.gain.value = E11WebAudio.musicaAtiva ? E11WebAudio.volume : 0;
      gm.connect(ctx.destination);
      gs.connect(ctx.destination);
      E11WebAudio.ctx = ctx;
      E11WebAudio.gainMusica = gm;
      E11WebAudio.gainSfx = gs;
      return ctx;
    },

    iniciarMusicaSePronta: function () {
      var ctx = E11WebAudio.ctx;
      if (!ctx || !E11WebAudio.musicaAtiva || !E11WebAudio.buffers.musica) return;
      if (E11WebAudio.musicaSrc) return;
      if (ctx.state === 'suspended') return;
      try {
        var src = ctx.createBufferSource();
        src.buffer = E11WebAudio.buffers.musica;
        src.loop = true;
        src.connect(E11WebAudio.gainMusica);
        src.start(0);
        E11WebAudio.musicaSrc = src;
        if (typeof window !== 'undefined') window.__e11AudioTocando = true;
      } catch (e) {
        console.warn('[E11 Audio] falha ao iniciar trilha:', e);
      }
    },

    pararMusica: function () {
      if (E11WebAudio.musicaSrc) {
        try { E11WebAudio.musicaSrc.stop(); } catch (e) {}
        try { E11WebAudio.musicaSrc.disconnect(); } catch (e) {}
        E11WebAudio.musicaSrc = null;
      }
      if (typeof window !== 'undefined') window.__e11AudioTocando = false;
    },

    desbloquear: function () {
      var ctx = E11WebAudio.garantirCtx();
      if (!ctx) return;
      if (ctx.state === 'suspended') {
        ctx.resume().then(function () {
          E11WebAudio.iniciarMusicaSePronta();
        }).catch(function () {});
      } else {
        E11WebAudio.iniciarMusicaSePronta();
      }
    },

    instalarListeners: function () {
      if (E11WebAudio.listenersInstalados || typeof window === 'undefined') return;
      E11WebAudio.listenersInstalados = true;
      var fn = function () { E11WebAudio.desbloquear(); };
      window.addEventListener('pointerdown', fn, { passive: true });
      window.addEventListener('keydown', fn, { passive: true });
      window.addEventListener('touchstart', fn, { passive: true });
    },

    carregarArquivo: function (chave, relUrl) {
      var url;
      try { url = new URL(relUrl, window.location.href).href; } catch (e) { url = relUrl; }
      fetch(url)
        .then(function (r) { if (!r.ok) throw new Error('HTTP ' + r.status); return r.arrayBuffer(); })
        .then(function (ab) {
          var ctx = E11WebAudio.garantirCtx();
          if (!ctx) return null;
          return ctx.decodeAudioData(ab);
        })
        .then(function (buf) {
          if (!buf) return;
          E11WebAudio.buffers[chave] = buf;
          if (typeof window !== 'undefined') {
            window.__e11AudioCarregados = (window.__e11AudioCarregados || 0) + 1;
          }
          if (chave === 'musica') E11WebAudio.iniciarMusicaSePronta();
        })
        .catch(function (err) {
          console.warn('[E11 Audio] falha ao carregar ' + relUrl + ':', err);
        });
    },
  },

  e11_audio_iniciar__deps: ['$E11WebAudio'],
  e11_audio_iniciar: function (musicaAtiva, volumeLinear) {
    E11WebAudio.musicaAtiva = musicaAtiva !== 0;
    E11WebAudio.volume = Math.max(0, Math.min(1, volumeLinear));
    E11WebAudio.instalarListeners();
    E11WebAudio.garantirCtx();
    if (!E11WebAudio.carregando) {
      E11WebAudio.carregando = true;
      E11WebAudio.carregarArquivo('musica', 'StreamingAssets/cena/audio/trilha_sorteio.ogg');
      E11WebAudio.carregarArquivo('inicio', 'StreamingAssets/cena/audio/sfx_inicio.ogg');
      E11WebAudio.carregarArquivo('captura', 'StreamingAssets/cena/audio/sfx_captura.ogg');
      E11WebAudio.carregarArquivo('conclusao', 'StreamingAssets/cena/audio/sfx_conclusao.ogg');
    }
    E11WebAudio.desbloquear();
  },

  e11_audio_configurar__deps: ['$E11WebAudio'],
  e11_audio_configurar: function (musicaAtiva, volumeLinear) {
    E11WebAudio.musicaAtiva = musicaAtiva !== 0;
    E11WebAudio.volume = Math.max(0, Math.min(1, volumeLinear));
    var ctx = E11WebAudio.garantirCtx();
    if (ctx && E11WebAudio.gainMusica && E11WebAudio.gainSfx) {
      E11WebAudio.gainMusica.gain.setValueAtTime(E11WebAudio.musicaAtiva ? E11WebAudio.volume * 0.45 : 0, ctx.currentTime);
      E11WebAudio.gainSfx.gain.setValueAtTime(E11WebAudio.musicaAtiva ? E11WebAudio.volume : 0, ctx.currentTime);
    }
    if (E11WebAudio.musicaAtiva) {
      E11WebAudio.desbloquear();
    } else {
      E11WebAudio.pararMusica();
    }
  },

  e11_audio_tocar_sfx__deps: ['$E11WebAudio'],
  e11_audio_tocar_sfx: function (tipo) {
    if (!E11WebAudio.musicaAtiva) return;
    var chave = tipo === 0 ? 'inicio' : (tipo === 1 ? 'captura' : 'conclusao');
    var buf = E11WebAudio.buffers[chave];
    var ctx = E11WebAudio.garantirCtx();
    if (!ctx || !buf) return;
    var disparar = function () {
      try {
        var src = ctx.createBufferSource();
        src.buffer = buf;
        src.connect(E11WebAudio.gainSfx);
        src.start(0);
      } catch (e) {}
    };
    if (ctx.state === 'suspended') {
      ctx.resume().then(disparar).catch(function () {});
    } else {
      disparar();
    }
  },

  e11_audio_encerrar__deps: ['$E11WebAudio'],
  e11_audio_encerrar: function () {
    E11WebAudio.pararMusica();
  },
});
