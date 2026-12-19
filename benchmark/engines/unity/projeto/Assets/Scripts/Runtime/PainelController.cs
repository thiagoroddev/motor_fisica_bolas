using System;
using System.Collections.Generic;
using System.Diagnostics;
using System.Globalization;
using System.Linq;
using Newtonsoft.Json.Linq;
using UnityEngine;
using UnityEngine.UIElements;

namespace E11Benchmark
{
    /// <summary>
    /// Interface completa em UI Toolkit (com.unity.ui 2.0) alinhada ao Bevy (PARIDADE_ENGINES.md):
    /// barra superior, cartão [N], modais [K] e [I], gaveta [G], desempenho [F], CAM 2 [V] (só 1 globo),
    /// placar lower-third 1-globo e coluna G1..G7 com destaque animado (y >= 0,689 m) e cache de estilos.
    /// </summary>
    public sealed class PainelController : MonoBehaviour
    {
        private sealed class EsferaSlotUi
        {
            public VisualElement Root;
            public VisualElement Disco;
            public Label NumLbl;
            public int NumAtual = -1;
            public float EscalaAtual = 1f;
        }

        private sealed class CardMultiUi
        {
            public VisualElement Card;
            public Button BtnFoco;
            public Label StatusLbl;
            public VisualElement DestaqueBox;
            public EsferaSlotUi DestaqueSlot;
            public EsferaSlotUi[] Slots = new EsferaSlotUi[6];
            public bool DestVisivel;
            public float DestLargura = -1f;
            public float DestAlpha = -1f;
        }

        private sealed class AnimGlobo
        {
            public float ProgressoDestaque;
            public int NumeroDestaque;
            public readonly float[] ProgressoSlots = { 1f, 1f, 1f, 1f, 1f, 1f };
            public readonly int[] NumerosSlots = new int[6];
        }

        private PrincipalSorteio _p;
        private VisualElement _raiz;
        private VisualElement _gaveta;
        private VisualElement _infoCard;
        private Label _infoTexto;
        private VisualElement _benchCard;
        private Label _benchTexto;
        private VisualElement _atalhosCard;
        private VisualElement _desempenhoCard;
        private Label _desempenhoLbl;
        private VisualElement _cam2Card;
        private Label _cam2Titulo;
        private Image _cam2Img;
        private VisualElement _placar1gCard;
        private VisualElement _placar1gPonto;
        private Label _placar1gTitulo;
        private Label _placar1gSub;
        private VisualElement _placar1gDestBox;
        private EsferaSlotUi _placar1gDestSlot;
        private readonly EsferaSlotUi[] _placar1gSlots = new EsferaSlotUi[6];
        private bool _p1gDestVis;
        private float _p1gDestLarg = -1f;
        private float _p1gDestAlpha = -1f;

        private VisualElement _colunaMulti;
        private readonly CardMultiUi[] _cardsMulti = new CardMultiUi[PrincipalSorteio.MaxGlobos];
        private readonly AnimGlobo[] _animGlobos = new AnimGlobo[PrincipalSorteio.MaxGlobos];

        private Button _btnAtalhosTopo, _btnGraficosTopo, _btnInfoTopo, _btnMusicaTopo;
        private Label _localTopoLbl, _seloOrigemLbl, _qtdGlobosLbl, _estadoFisicaLbl;
        private Button _btnPausar, _btnLenta;
        private TextField _campoServidor;

        private readonly Dictionary<string, VisualElement> _controles = new();
        private readonly Dictionary<string, Button> _botoesPreset = new();
        private readonly Dictionary<string, Button> _botoesPresetMobile = new();
        private Button _btnPersonalizado;
        private Label _presetAtualLbl;

        private bool _benchVisivel = true;
        private bool _placarVisivel = true;
        private bool _ocultarTodaUi;
        private bool _mouseSobreGaveta;
        private int _ponteirosSobreUi;
        private Rect _safeAreaAnt;
        private Vector2Int _telaAnt;

        // Telemetria FPS (buffers O(1) com índice de cabeça)
        private readonly List<(long tMs, double dtMs)> _frames1s = new(512);
        private readonly List<(long tMs, double dtMs)> _frames5s = new(2048);
        private int _idx1s, _idx5s;
        private long _ultimoTick;
        private long _ultimoTextoMs;
        private int _pausadoAnt = -1, _lentaAnt = -1;

        public void Montar(PrincipalSorteio p, UIDocument doc)
        {
            _p = p;
            var root = doc.rootVisualElement;
            root.Clear();
            root.pickingMode = PickingMode.Ignore;
            if (doc.TryGetComponent<E11StyleBinder>(out var binder) && binder.EstiloPrincipal != null && !root.styleSheets.Contains(binder.EstiloPrincipal))
            {
                root.styleSheets.Add(binder.EstiloPrincipal);
            }

            _raiz = new VisualElement();
            _raiz.AddToClassList("e11-root");
            if (_p.UiMobile) _raiz.AddToClassList("e11-mobile");
            _raiz.pickingMode = PickingMode.Ignore;
            root.Add(_raiz);

            // 1. Barra superior pública
            var topoWrap = new VisualElement();
            topoWrap.AddToClassList("e11-topo-wrap");
            topoWrap.pickingMode = PickingMode.Ignore;
            var barraTopo = MontarBarraSuperior();
            RegistrarCapturaToqueUi(barraTopo);
            topoWrap.Add(barraTopo);
            _raiz.Add(topoWrap);

            // 2. Área central: [G] | [I] + espaço | [F] + [V] + G1..G7
            var meio = new VisualElement();
            meio.AddToClassList("e11-meio");
            meio.pickingMode = PickingMode.Ignore;
            _raiz.Add(meio);

            _gaveta = MontarGaveta();
            _gaveta.RegisterCallback<PointerEnterEvent>(_ => _mouseSobreGaveta = true);
            _gaveta.RegisterCallback<PointerLeaveEvent>(_ => _mouseSobreGaveta = false);
            RegistrarCapturaToqueUi(_gaveta);
            if (_p.UiMobile) _gaveta.AddToClassList("e11-hidden");
            meio.Add(_gaveta);

            var miolo = new VisualElement { style = { flexGrow = 1, alignItems = Align.FlexStart } };
            miolo.pickingMode = PickingMode.Ignore;
            _infoCard = MontarInfoCard();
            RegistrarCapturaToqueUi(_infoCard);
            _infoCard.AddToClassList("e11-hidden");
            miolo.Add(_infoCard);
            meio.Add(miolo);

            var colDir = new VisualElement();
            colDir.AddToClassList("e11-col-dir");
            colDir.pickingMode = PickingMode.Ignore;
            meio.Add(colDir);

            _desempenhoCard = new VisualElement();
            _desempenhoCard.AddToClassList("e11-painel");
            RegistrarCapturaToqueUi(_desempenhoCard);
            _desempenhoLbl = new Label("DESEMPENHO [F]") { style = { whiteSpace = WhiteSpace.Normal, fontSize = _p.UiMobile ? 10 : 11 } };
            _desempenhoCard.Add(_desempenhoLbl);
            colDir.Add(_desempenhoCard);

            _cam2Card = MontarCam2Card();
            RegistrarCapturaToqueUi(_cam2Card);
            colDir.Add(_cam2Card);

            _colunaMulti = MontarColunaMultiGlobo();
            RegistrarCapturaToqueUi(_colunaMulti);
            colDir.Add(_colunaMulti);

            // 3. Rodapé: deck controle + placar 1-globo
            var rodape = new VisualElement();
            rodape.AddToClassList("e11-rodape");
            rodape.pickingMode = PickingMode.Ignore;
            var deck = MontarDeckControle();
            RegistrarCapturaToqueUi(deck);
            rodape.Add(deck);
            _placar1gCard = MontarPlacar1Globo();
            RegistrarCapturaToqueUi(_placar1gCard);
            rodape.Add(_placar1gCard);
            _raiz.Add(rodape);

            // 4. Overlay flutuante superior: [N] Benchmark e [K] Atalhos
            var overlay = new VisualElement();
            overlay.AddToClassList("e11-overlay-topo");
            overlay.pickingMode = PickingMode.Ignore;
            _benchCard = MontarBenchmarkCard();
            RegistrarCapturaToqueUi(_benchCard);
            overlay.Add(_benchCard);
            _atalhosCard = MontarAtalhosCard();
            RegistrarCapturaToqueUi(_atalhosCard);
            _atalhosCard.AddToClassList("e11-hidden");
            overlay.Add(_atalhosCard);
            _raiz.Add(overlay);

            AtualizarSafeArea();
            AtualizarBotoesTopo();
            AtualizarAudio();
            AtualizarGlobos();
            AtualizarCam2();
            AtualizarBenchmark();
        }

        private void RegistrarCapturaToqueUi(VisualElement el)
        {
            if (el == null) return;
            el.RegisterCallback<PointerDownEvent>(_ => _ponteirosSobreUi++);
            el.RegisterCallback<PointerUpEvent>(_ => _ponteirosSobreUi = Math.Max(0, _ponteirosSobreUi - 1));
            el.RegisterCallback<PointerCancelEvent>(_ => _ponteirosSobreUi = Math.Max(0, _ponteirosSobreUi - 1));
        }

        public bool ToqueSobreUi() => _ponteirosSobreUi > 0 || MouseSobreGaveta();

        private void AtualizarSafeArea()
        {
            if (_raiz == null || !_p.UiMobile) return;
            Rect sa = Screen.safeArea;
            var tela = new Vector2Int(Screen.width, Screen.height);
            if (sa == _safeAreaAnt && tela == _telaAnt) return;
            _safeAreaAnt = sa;
            _telaAnt = tela;
            if (tela.x <= 0 || tela.y <= 0) return;
            float escY = 720f / tela.y;
            float left = Mathf.Max(6f, sa.xMin * escY + 4f);
            float right = Mathf.Max(6f, (tela.x - sa.xMax) * escY + 4f);
            float top = Mathf.Max(6f, (tela.y - sa.yMax) * escY + 4f);
            float bottom = Mathf.Max(6f, sa.yMin * escY + 4f);
            _raiz.style.paddingLeft = left;
            _raiz.style.paddingRight = right;
            _raiz.style.paddingTop = top;
            _raiz.style.paddingBottom = bottom;
        }

        private VisualElement MontarBarraSuperior()
        {
            var bar = new VisualElement();
            bar.AddToClassList("e11-barra");

            var tit = new Label(_p.UiMobile ? "STRESA" : "SORTEIO · STRESA");
            tit.AddToClassList("e11-titulo-topo");
            bar.Add(tit);

            _btnAtalhosTopo = Botao(_p.UiMobile ? "Atalhos" : "Atalhos [K]", AlternarAtalhos);
            _btnGraficosTopo = Botao(_p.UiMobile ? "Gráficos" : "Gráficos [G]", AlternarGaveta);
            _btnInfoTopo = Botao(_p.UiMobile ? "Info" : "Info [I]", AlternarInfo);
            bar.Add(_btnAtalhosTopo);
            bar.Add(_btnGraficosTopo);
            bar.Add(_btnInfoTopo);

            var sep1 = new VisualElement(); sep1.AddToClassList("e11-sep"); bar.Add(sep1);

            _btnMusicaTopo = Botao(_p.UiMobile ? "Som: ON" : "Música [M]: ON", () => _p.AlternarMusica());
            bar.Add(_btnMusicaTopo);

            if (!_p.UiMobile)
            {
                var sep2 = new VisualElement(); sep2.AddToClassList("e11-sep"); bar.Add(sep2);

                var locPill = new VisualElement();
                locPill.AddToClassList("e11-pilula-local");
                _localTopoLbl = new Label(_p.LocalPilulaTexto()) { style = { fontSize = 11 } };
                locPill.Add(_localTopoLbl);

                var selo = new VisualElement();
                selo.AddToClassList("e11-selo-origem");
                _seloOrigemLbl = new Label(_p.SeloOrigemTexto()) { style = { fontSize = 10 } };
                selo.Add(_seloOrigemLbl);
                locPill.Add(selo);

                bar.Add(locPill);
            }
            else
            {
                var sep2 = new VisualElement(); sep2.AddToClassList("e11-sep"); bar.Add(sep2);
                var selo = new VisualElement();
                selo.AddToClassList("e11-selo-origem");
                _seloOrigemLbl = new Label(_p.SeloOrigemTexto()) { style = { fontSize = 10 } };
                selo.Add(_seloOrigemLbl);
                bar.Add(selo);
            }
            return bar;
        }

        private VisualElement MontarBenchmarkCard()
        {
            var card = new VisualElement();
            card.AddToClassList("e11-painel");
            card.AddToClassList("e11-bench-card");

            var tit = new Label("BENCHMARK DE ENGINES");
            tit.AddToClassList("e11-secao");
            tit.style.marginTop = 0;
            card.Add(tit);

            _benchTexto = new Label("") { style = { whiteSpace = WhiteSpace.Normal, marginTop = 2, marginBottom = 6, fontSize = 11 } };
            card.Add(_benchTexto);

            var row = new VisualElement();
            row.AddToClassList("e11-row");
            row.Add(Botao(_p.UiMobile ? "Medir (70 s)" : "Medir [Espaço]", () => _p.Medir()));
            row.Add(Botao(_p.UiMobile ? "Reiniciar" : "Reiniciar [R]", () => _p.Reiniciar()));
            row.Add(Botao(_p.UiMobile ? "Ocultar" : "Ocultar [N]", AlternarBenchmark));
            card.Add(row);

            if (_p.UiMobile)
            {
                var pRow = new VisualElement();
                pRow.AddToClassList("e11-row");
                pRow.style.marginTop = 4;
                foreach (var pair in new[] { ("minima", "Mínima"), ("media", "Média"), ("alta", "Alta") })
                {
                    var bp = Botao(pair.Item2, () => { if (!_p.Medida.Rodando) _p.AplicarPreset(pair.Item1); });
                    bp.style.flexGrow = 1;
                    pRow.Add(bp);
                    _botoesPresetMobile[pair.Item1] = bp;
                }
                card.Add(pRow);
            }
            return card;
        }

        private VisualElement MontarInfoCard()
        {
            var card = new VisualElement();
            card.AddToClassList("e11-painel");
            card.AddToClassList("e11-info-card");
            var sc = new ScrollView(ScrollViewMode.Vertical);
            _infoTexto = new Label("INFO TÉCNICA [I]") { style = { whiteSpace = WhiteSpace.Normal, fontSize = 11 } };
            sc.Add(_infoTexto);
            card.Add(sc);
            return card;
        }

        private VisualElement MontarAtalhosCard()
        {
            var card = new VisualElement();
            card.AddToClassList("e11-painel");
            card.AddToClassList("e11-atalhos-card");

            var hdr = new VisualElement { style = { flexDirection = FlexDirection.Row, justifyContent = Justify.SpaceBetween, alignItems = Align.Center, marginBottom = 6 } };
            var hTit = new Label("ATALHOS [K]") { style = { fontSize = 12, unityFontStyleAndWeight = FontStyle.Bold } };
            hdr.Add(hTit);
            hdr.Add(Botao("Fechar [Esc]", AlternarAtalhos));
            card.Add(hdr);

            var grade = new VisualElement { style = { flexDirection = FlexDirection.Row, flexWrap = Wrap.Wrap, justifyContent = Justify.SpaceBetween } };
            var cats = new (string titulo, (string tecla, string desc)[] itens)[]
            {
                ("SORTEIO", new[] { ("Espaço", "Medir 70 s"), ("1 / 2 / 3", "Mínima / Média / Alta"), ("R", "Reiniciar"), ("P", "Pausar"), ("C", "Lenta 0,25×") }),
                ("GLOBOS", new[] { ("Q", "Mais um globo (até 7)"), ("E", "Menos um globo") }),
                ("CÂMERA", new[] { ("F1-F7", "Globo 1 a 7"), ("0", "Visão geral"), ("X / Shift+X", "Próxima / anterior"), ("V", "Prévia CAM 2"), ("A / D / Mouse", "Orbitar / Pan / Zoom") }),
                ("PAINÉIS", new[] { ("K / G / I", "Atalhos / Gráficos / Info"), ("F / F9", "Desempenho"), ("B / N", "Placar / Cartão"), ("T", "Tema claro/escuro"), ("H / F10 / Esc", "Ocultar UI / Fechar") }),
                ("LOCAL E MODO", new[] { ("--reproduzir", "Reproduz último sorteio"), ("--semente=N", "Semente do globo 1") }),
                ("ÁUDIO", new[] { ("M", "Música liga / desliga"), ("- / +", "Volume") }),
            };

            foreach (var cat in cats)
            {
                var col = new VisualElement { style = { width = 200, marginBottom = 8 } };
                var ct = new Label(cat.titulo);
                ct.AddToClassList("e11-secao");
                col.Add(ct);
                foreach (var it in cat.itens)
                {
                    var l = new Label($"[{it.tecla}]  {it.desc}") { style = { fontSize = 10, color = new Color(0.80f, 0.85f, 0.93f), marginTop = 1 } };
                    col.Add(l);
                }
                grade.Add(col);
            }
            card.Add(grade);
            return card;
        }

        private VisualElement MontarGaveta()
        {
            var g = new VisualElement();
            g.AddToClassList("e11-painel");
            g.AddToClassList("e11-gaveta");

            var sc = new ScrollView(ScrollViewMode.Vertical)
            {
                horizontalScrollerVisibility = ScrollerVisibility.Hidden,
                style = { flexGrow = 1 },
            };
            g.Add(sc);

            var cab = new VisualElement { style = { flexDirection = FlexDirection.Row, justifyContent = Justify.SpaceBetween, marginBottom = 4 } };
            cab.Add(new Label("GRÁFICOS · UNITY 6.7 URP") { style = { fontSize = 12, unityFontStyleAndWeight = FontStyle.Bold } });
            cab.Add(new Label("[G]") { style = { color = new Color(0.75f, 0.82f, 0.90f) } });
            sc.Add(cab);

            // Pílula do preset ativo (igual ao Bevy) + botões Mínima | Média | Alta | Personalizado
            var preInfo = new VisualElement();
            preInfo.AddToClassList("e11-cfg-linha");
            preInfo.Add(new Label("Preset") { style = { color = new Color(0.88f, 0.92f, 0.97f), fontSize = 11 } });
            _presetAtualLbl = new Label("ALTA");
            _presetAtualLbl.AddToClassList("e11-preset-pilula");
            preInfo.Add(_presetAtualLbl);
            sc.Add(preInfo);

            var preRow = new VisualElement { style = { flexDirection = FlexDirection.Row, marginBottom = 4, marginTop = 2 } };
            foreach (var pair in new[] { ("minima", "Mínima"), ("media", "Média"), ("alta", "Alta") })
            {
                var bp = Botao(pair.Item2, () => { if (!_p.Medida.Rodando) _p.AplicarPreset(pair.Item1); });
                bp.style.flexGrow = 1;
                bp.style.paddingLeft = 4;
                bp.style.paddingRight = 4;
                preRow.Add(bp);
                _botoesPreset[pair.Item1] = bp;
            }
            _btnPersonalizado = Botao("Person.", () => { if (!_p.Medida.Rodando) _p.AtivarPersonalizado(); });
            _btnPersonalizado.tooltip = "Personalizado: ative efeitos exclusivos da engine (Volumétrico, GI Ray Tracing, Bloom, DoF, Lens Flare, etc.)";
            _btnPersonalizado.style.flexGrow = 1;
            _btnPersonalizado.style.paddingLeft = 4;
            _btnPersonalizado.style.paddingRight = 4;
            preRow.Add(_btnPersonalizado);
            sc.Add(preRow);

            var ind = EfeitosURP.Indisponiveis(_p.Plataforma, _p.NomeRenderizador());
            var visiveis = _p.ConfiguracoesVisiveis().Where(c => !ind.ContainsKey((string)c["id"])).ToList();
            var grupos = _p.PainelJson["grupos"] as JArray;
            if (grupos != null)
            {
                foreach (JObject grp in grupos)
                {
                    string gid = (string)grp["id"];
                    var doGrupo = visiveis.Where(c => (string)c["grupo"] == gid).ToList();
                    if (doGrupo.Count == 0) continue;

                    var sec = new Label((string)grp["rotulo"]);
                    sec.AddToClassList("e11-secao");
                    sc.Add(sec);
                    if (gid == "exclusivo")
                    {
                        var dica = new Label("Desligados nos presets · livres no Personalizado")
                        {
                            style = { fontSize = 9.5f, color = new Color(0.68f, 0.78f, 0.90f), marginBottom = 3 }
                        };
                        sc.Add(dica);
                    }

                    foreach (var c in doGrupo)
                    {
                        string cid = (string)c["id"];
                        string tipo = (string)c["tipo"];
                        var linha = new VisualElement();
                        linha.AddToClassList("e11-cfg-linha");
                        var rot = new Label((string)c["rotulo"]);
                        rot.AddToClassList("e11-cfg-rotulo");
                        linha.Add(rot);

                        if (tipo == "liga")
                        {
                            var b = Botao("OFF", () =>
                            {
                                bool atual = EfeitosURP.Bool(_p.Estado, cid, false);
                                _p.MudarChave(cid, !atual);
                            });
                            b.AddToClassList("e11-toggle");
                            linha.Add(b);
                            _controles[cid] = b;
                        }
                        else if (tipo == "escolha")
                        {
                            var ops = _p.OpcoesDaUnity(c);
                            var chaves = ops.Keys.ToList();
                            var rotulos = ops.Values.ToList();
                            var dd = new DropdownField(rotulos, 0) { style = { width = 160, fontSize = 10 } };
                            dd.RegisterValueChangedCallback(ev =>
                            {
                                int idx = rotulos.IndexOf(ev.newValue);
                                if (idx >= 0 && idx < chaves.Count) _p.MudarChave(cid, chaves[idx]);
                            });
                            dd.userData = (chaves, rotulos);
                            linha.Add(dd);
                            _controles[cid] = dd;
                        }
                        else if (tipo == "valor")
                        {
                            var faixa = c["faixa"] as JObject;
                            float minV = (float)(faixa?["min"] ?? 0f);
                            float maxV = (float)(faixa?["max"] ?? 3f);
                            float passo = (float)(faixa?["passo"] ?? 0.1f);
                            var box = new VisualElement();
                            box.AddToClassList("e11-row");
                            var valLbl = new Label("1.00") { style = { width = 40, unityTextAlign = TextAnchor.MiddleCenter } };
                            box.Add(Botao("-", () =>
                            {
                                float nv = Mathf.Clamp(EfeitosURP.Float(_p.Estado, cid, 1f) - passo, minV, maxV);
                                _p.MudarChave(cid, (float)Math.Round(nv, 3));
                            }));
                            box.Add(valLbl);
                            box.Add(Botao("+", () =>
                            {
                                float nv = Mathf.Clamp(EfeitosURP.Float(_p.Estado, cid, 1f) + passo, minV, maxV);
                                _p.MudarChave(cid, (float)Math.Round(nv, 3));
                            }));
                            linha.Add(box);
                            _controles[cid] = valLbl;
                        }
                        sc.Add(linha);
                    }
                }
            }

            // Servidor e Autoteste
            var tSrv = new Label("SERVIDOR E AUTOTESTE");
            tSrv.AddToClassList("e11-secao");
            sc.Add(tSrv);

            _campoServidor = new TextField { value = _p.UrlServidor };
            _campoServidor.RegisterValueChangedCallback(ev => _p.UrlServidor = ev.newValue.Trim().TrimEnd('/'));
            sc.Add(_campoServidor);

            var btnAuto = Botao("Autoteste da física (10 sorteios)", () => _p.IniciarAutoteste());
            btnAuto.style.marginTop = 4;
            sc.Add(btnAuto);

            _estadoFisicaLbl = new Label("") { style = { whiteSpace = WhiteSpace.Normal, fontSize = 10, color = new Color(0.76f, 0.82f, 0.90f), marginTop = 4 } };
            sc.Add(_estadoFisicaLbl);

            return g;
        }

        private VisualElement MontarCam2Card()
        {
            var c = new VisualElement();
            c.AddToClassList("e11-cam2-card");
            _cam2Titulo = new Label("CAM 2 · G1 CLOSE-UP [V]") { style = { color = new Color(0.92f, 0.78f, 0.48f), fontSize = 11 } };
            c.Add(_cam2Titulo);
            _cam2Img = new Image { image = _p.Cam2Rt, scaleMode = ScaleMode.ScaleToFit };
            _cam2Img.AddToClassList("e11-cam2-img");
            c.Add(_cam2Img);
            return c;
        }

        private VisualElement MontarDeckControle()
        {
            var bar = new VisualElement();
            bar.AddToClassList("e11-barra");

            bar.Add(new Label(_p.UiMobile ? "Globos" : "Quantidade de Globos") { style = { color = new Color(0.92f, 0.78f, 0.48f), marginRight = 4 } });
            bar.Add(Botao(_p.UiMobile ? "+" : "Aumentar [Q]", () => _p.AlterarQuantidadeGlobos(1)));
            bar.Add(Botao(_p.UiMobile ? "-" : "Diminuir [E]", () => _p.AlterarQuantidadeGlobos(-1)));
            _qtdGlobosLbl = new Label("1 / 7") { style = { marginLeft = 4, marginRight = 6 } };
            bar.Add(_qtdGlobosLbl);

            var bIni = Botao("Iniciar", () => _p.IniciarSorteio());
            bIni.AddToClassList("e11-btn-verde");
            bar.Add(bIni);

            _btnPausar = Botao(_p.UiMobile ? "Pausar" : "Pausar [P]", () => _p.AlternarPausar());
            _btnLenta = Botao(_p.UiMobile ? "Lenta" : "Lenta [C]", () => _p.AlternarCameraLenta());
            bar.Add(_btnPausar);
            bar.Add(_btnLenta);
            bar.Add(Botao(_p.UiMobile ? "Placar" : "Placar [B]", AlternarPlacar));
            bar.Add(Botao(_p.UiMobile ? "CAM 2" : "CAM 2 [V]", () =>
            {
                _p.Cam2PreviewManual = !_p.Cam2PreviewManual;
                AtualizarCam2();
                _p.AtualizarTvsECam2();
            }));
            bar.Add(Botao(_p.UiMobile ? "Câmera" : "Câmera [X/F1-F7]", () => _p.ProximaCamera(1)));
            if (_p.UiMobile)
            {
                bar.Add(Botao("Medir", AlternarBenchmark));
            }
            return bar;
        }

        private VisualElement MontarPlacar1Globo()
        {
            var card = new VisualElement();
            card.AddToClassList("e11-placar-1g");

            int tamBola1g = _p.UiMobile ? 36 : 46;
            var info = new VisualElement { style = { width = _p.UiMobile ? 132 : 165, marginRight = _p.UiMobile ? 6 : 10 } };
            var cab = new VisualElement();
            cab.AddToClassList("e11-row");
            _placar1gPonto = new VisualElement { style = { width = 9, height = 9, borderTopLeftRadius = 5, borderTopRightRadius = 5, borderBottomLeftRadius = 5, borderBottomRightRadius = 5, backgroundColor = new Color(0.98f, 0.76f, 0.28f), marginRight = 6 } };
            _placar1gTitulo = new Label("AGUARDANDO") { style = { fontSize = _p.UiMobile ? 11 : 12, unityFontStyleAndWeight = FontStyle.Bold } };
            cab.Add(_placar1gPonto);
            cab.Add(_placar1gTitulo);
            info.Add(cab);
            _placar1gSub = new Label("0 / 6 · Semente 1") { style = { fontSize = 10, color = new Color(0.76f, 0.84f, 0.94f), marginTop = 2 } };
            info.Add(_placar1gSub);
            card.Add(info);

            _placar1gDestBox = new VisualElement();
            _placar1gDestBox.AddToClassList("e11-destaque");
            _placar1gDestBox.style.width = 0;
            _placar1gDestBox.style.height = tamBola1g + 10;
            _placar1gDestBox.AddToClassList("e11-hidden");
            _placar1gDestSlot = CriarEsferaSlot(1, tamBola1g);
            _placar1gDestBox.Add(_placar1gDestSlot.Root);
            card.Add(_placar1gDestBox);

            var sep = new VisualElement(); sep.AddToClassList("e11-sep"); sep.style.height = tamBola1g - 8; card.Add(sep);

            var slotsRow = new VisualElement();
            slotsRow.AddToClassList("e11-row");
            for (int i = 0; i < 6; i++)
            {
                _placar1gSlots[i] = CriarEsferaSlot(i + 1, tamBola1g);
                slotsRow.Add(_placar1gSlots[i].Root);
            }
            card.Add(slotsRow);
            return card;
        }

        private VisualElement MontarColunaMultiGlobo()
        {
            var col = new VisualElement { style = { flexDirection = FlexDirection.Column } };
            for (int k = 0; k < PrincipalSorteio.MaxGlobos; k++)
            {
                int slotIdx = k;
                _animGlobos[k] = new AnimGlobo();
                var card = new VisualElement();
                card.AddToClassList("e11-card-azul");

                var cab = new VisualElement { style = { flexDirection = FlexDirection.Row, justifyContent = Justify.SpaceBetween, alignItems = Align.Center, marginBottom = 3 } };
                var btnFoco = Botao($"G{k + 1} [{k + 1}]", () => _p.FocarGlobo(slotIdx));
                btnFoco.style.paddingTop = 1;
                btnFoco.style.paddingBottom = 1;
                btnFoco.style.fontSize = 10;
                var stLbl = new Label("Pronto · 0/6") { style = { fontSize = 10, color = new Color(0.76f, 0.84f, 0.94f) } };
                cab.Add(btnFoco);
                cab.Add(stLbl);
                card.Add(cab);

                int tamSlotM = _p.UiMobile ? 22 : 28;
                int tamDestM = _p.UiMobile ? 20 : 26;
                var row = new VisualElement { style = { flexDirection = FlexDirection.Row, justifyContent = Justify.FlexEnd, alignItems = Align.Center } };
                var destBox = new VisualElement();
                destBox.AddToClassList("e11-destaque");
                destBox.style.width = 0;
                destBox.style.height = tamDestM + 6;
                destBox.AddToClassList("e11-hidden");
                var dSlot = CriarEsferaSlot(1, tamDestM);
                destBox.Add(dSlot.Root);
                row.Add(destBox);

                var cm = new CardMultiUi { Card = card, BtnFoco = btnFoco, StatusLbl = stLbl, DestaqueBox = destBox, DestaqueSlot = dSlot };
                for (int i = 0; i < 6; i++)
                {
                    cm.Slots[i] = CriarEsferaSlot(i + 1, tamSlotM);
                    row.Add(cm.Slots[i].Root);
                }
                card.Add(row);
                col.Add(card);
                _cardsMulti[k] = cm;
            }
            return col;
        }

        private static EsferaSlotUi CriarEsferaSlot(int indice1a6, int tamanho)
        {
            var r = new VisualElement();
            r.AddToClassList("e11-esfera");
            r.style.width = tamanho;
            r.style.height = tamanho;
            r.style.borderTopLeftRadius = tamanho / 2f;
            r.style.borderTopRightRadius = tamanho / 2f;
            r.style.borderBottomLeftRadius = tamanho / 2f;
            r.style.borderBottomRightRadius = tamanho / 2f;

            // Diâmetro par para margem simétrica exata dentro da borda de 2px (46->30, 28->18, 26->16)
            int dTam = ((int)Mathf.Round(tamanho * 0.65f)) & ~1;
            var d = new VisualElement();
            d.AddToClassList("e11-esfera-disco");
            d.style.width = dTam;
            d.style.height = dTam;
            d.style.borderTopLeftRadius = dTam / 2f;
            d.style.borderTopRightRadius = dTam / 2f;
            d.style.borderBottomLeftRadius = dTam / 2f;
            d.style.borderBottomRightRadius = dTam / 2f;

            var lbl = new Label(indice1a6.ToString());
            lbl.AddToClassList("e11-esfera-num");
            lbl.style.fontSize = Mathf.Max(10, Mathf.RoundToInt(tamanho * 0.37f));
            lbl.style.color = new Color(0.78f, 0.84f, 0.94f, 0.65f);
            d.Add(lbl);
            r.Add(d);
            return new EsferaSlotUi { Root = r, Disco = d, NumLbl = lbl };
        }

        private void AtualizarEsferaSlot(EsferaSlotUi sl, int indice1a6, int numero)
        {
            if (sl.NumAtual == numero) return;
            sl.NumAtual = numero;
            if (numero <= 0)
            {
                sl.Root.style.backgroundColor = new Color(0.08f, 0.14f, 0.26f, 0.55f);
                sl.Root.style.borderTopColor = sl.Root.style.borderBottomColor = sl.Root.style.borderLeftColor = sl.Root.style.borderRightColor = new Color(0.58f, 0.74f, 0.92f, 0.60f);
                sl.Disco.style.backgroundColor = Color.clear;
                sl.NumLbl.text = indice1a6.ToString();
                sl.NumLbl.style.color = new Color(0.78f, 0.84f, 0.94f, 0.65f);
            }
            else
            {
                Color cor = _p.CorBolaSrgb(numero);
                bool clara = cor.r > 0.85f && cor.g > 0.85f && cor.b > 0.80f;
                sl.Root.style.backgroundColor = cor;
                sl.Root.style.borderTopColor = sl.Root.style.borderBottomColor = sl.Root.style.borderLeftColor = sl.Root.style.borderRightColor = new Color(0.96f, 0.97f, 1f);
                sl.Disco.style.backgroundColor = clara ? new Color(0.12f, 0.13f, 0.15f) : new Color(0.97f, 0.95f, 0.90f);
                sl.NumLbl.text = numero.ToString("00");
                sl.NumLbl.style.color = clara ? new Color(0.97f, 0.95f, 0.90f) : new Color(0.08f, 0.09f, 0.11f);
            }
        }

        private static Button Botao(string texto, Action onClick)
        {
            var b = new Button(onClick) { text = texto, focusable = false };
            b.AddToClassList("e11-btn");
            return b;
        }

        private static void SetVisivel(VisualElement el, bool vis)
        {
            if (el == null) return;
            if (vis) el.RemoveFromClassList("e11-hidden");
            else el.AddToClassList("e11-hidden");
        }

        private static bool EstaVisivel(VisualElement el) => el != null && !el.ClassListContains("e11-hidden");

        public bool MouseSobreGaveta() => EstaVisivel(_gaveta) && _mouseSobreGaveta;

        public void AlternarGaveta() { SetVisivel(_gaveta, !EstaVisivel(_gaveta)); AtualizarBotoesTopo(); }
        public void AlternarDesempenho() => SetVisivel(_desempenhoCard, !EstaVisivel(_desempenhoCard));
        public void AlternarPlacar() { _placarVisivel = !_placarVisivel; AtualizarGlobos(); }
        public void AlternarBenchmark() { _benchVisivel = !_benchVisivel; AtualizarVisibilidadeBenchmark(); }
        public void AlternarOcultarTodaUi() { _ocultarTodaUi = !_ocultarTodaUi; SetVisivel(_raiz, !_ocultarTodaUi); }
        public void OcultarTudo() { _ocultarTodaUi = true; SetVisivel(_raiz, false); }

        public void AlternarAtalhos()
        {
            SetVisivel(_atalhosCard, !EstaVisivel(_atalhosCard));
            AtualizarVisibilidadeBenchmark();
            AtualizarBotoesTopo();
        }

        public void AlternarInfo()
        {
            SetVisivel(_infoCard, !EstaVisivel(_infoCard));
            AtualizarVisibilidadeBenchmark();
            AtualizarBotoesTopo();
        }

        public void FecharPainelAberto()
        {
            if (EstaVisivel(_atalhosCard)) SetVisivel(_atalhosCard, false);
            else if (EstaVisivel(_infoCard)) SetVisivel(_infoCard, false);
            AtualizarVisibilidadeBenchmark();
            AtualizarBotoesTopo();
        }

        private void AtualizarVisibilidadeBenchmark()
        {
            bool supress = EstaVisivel(_atalhosCard) || EstaVisivel(_infoCard);
            SetVisivel(_benchCard, _benchVisivel && !supress);
        }

        private void AtualizarBotoesTopo()
        {
            SetClasse(_btnAtalhosTopo, "e11-btn-on", EstaVisivel(_atalhosCard));
            SetClasse(_btnGraficosTopo, "e11-btn-on", EstaVisivel(_gaveta));
            SetClasse(_btnInfoTopo, "e11-btn-on", EstaVisivel(_infoCard));
        }

        public void AtualizarAudio()
        {
            if (_btnMusicaTopo == null) return;
            _btnMusicaTopo.text = _p.UiMobile
                ? $"Som: {(_p.MusicaAtiva ? "ON" : "OFF")}"
                : $"Música [M]: {(_p.MusicaAtiva ? "ON" : "OFF")}";
            SetClasse(_btnMusicaTopo, "e11-btn-on", _p.MusicaAtiva);
        }

        public void AtualizarCam2()
        {
            if (_cam2Card == null) return;
            bool mostrar = _p.NGlobos == 1 && EfeitosURP.Bool(_p.Estado, "camera_mesa", true) && (_p.Cam2CapturaAtiva || _p.Cam2PreviewManual);
            SetVisivel(_cam2Card, mostrar);
        }

        public void AtualizarGlobos()
        {
            if (_qtdGlobosLbl != null) _qtdGlobosLbl.text = $"{_p.NGlobos} / 7";
            if (_localTopoLbl != null) _localTopoLbl.text = _p.LocalPilulaTexto();
            if (_seloOrigemLbl != null) _seloOrigemLbl.text = _p.SeloOrigemTexto();
            SetVisivel(_placar1gCard, _placarVisivel && _p.NGlobos == 1);
            SetVisivel(_colunaMulti, _placarVisivel && _p.NGlobos > 1);
            for (int k = 0; k < _cardsMulti.Length; k++)
            {
                SetVisivel(_cardsMulti[k].Card, k < _p.NGlobos);
                SetClasse(_cardsMulti[k].BtnFoco, "e11-btn-azul", k == _p.GloboFocado && !_p.GrupoGeral);
            }
            AtualizarCam2();
            AtualizarBenchmark();
        }

        public void AtualizarBenchmark()
        {
            if (_benchTexto == null || _p.PainelJson == null) return;
            string preRot = ((string)_p.PainelJson["presets"]?[_p.PresetOrigem]?["rotulo"] ?? _p.PresetOrigem).ToUpperInvariant();
            if (_p.Personalizado) preRot = $"PERSONALIZADO ({preRot})";
            string carga = $"{_p.NGlobos} globo(s), casos de referência 1 a {_p.NGlobos} · {preRot}";
            if (_p.Medida.Rodando)
            {
                _benchTexto.text = $"{carga}\nMedindo {_p.TempoDoSorteio():F1} / {_p.Medida.RoteiroS:F0} s · câmera {_p.NomeCameraAtual()}";
            }
            else if (_p.Medida.Preparada)
            {
                _benchTexto.text = $"{carga}\nPreparando física inicial…";
            }
            else
            {
                string b = $"{carga}\nEspaço mede 70 s · R reinicia · N oculta o cartão · 1/2/3 Mínima/Média/Alta · F1-F7 globo · 0 geral · X câmera · T tema · Q/E globos";
                if (!string.IsNullOrEmpty(_p.Medida.Resultado)) b += "\n" + _p.Medida.Resultado;
                _benchTexto.text = b;
            }
        }

        public void AtualizarControles()
        {
            foreach (var kv in _controles)
            {
                string id = kv.Key;
                if (!_p.Estado.TryGetValue(id, out var val)) continue;
                if (kv.Value is DropdownField dd && dd.userData is ValueTuple<List<string>, List<string>> par)
                {
                    int idx = par.Item1.IndexOf(val.ToString());
                    if (idx >= 0) dd.SetValueWithoutNotify(par.Item2[idx]);
                }
                else if (kv.Value is Button b)
                {
                    bool on = val is bool bv && bv;
                    b.text = on ? "ON" : "OFF";
                    SetClasse(b, "e11-btn-on", on);
                }
                else if (kv.Value is Label lbl)
                {
                    lbl.text = EfeitosURP.Float(_p.Estado, id, 1f).ToString("F2", CultureInfo.InvariantCulture);
                }
            }
            foreach (var kv in _botoesPreset)
            {
                bool ativo = kv.Key == _p.PresetOrigem && !_p.Personalizado;
                SetClasse(kv.Value, "e11-btn-on", ativo);
            }
            foreach (var kv in _botoesPresetMobile)
            {
                bool ativo = kv.Key == _p.PresetOrigem && !_p.Personalizado;
                SetClasse(kv.Value, "e11-btn-on", ativo);
            }
            SetClasse(_btnPersonalizado, "e11-btn-on", _p.Personalizado);
            if (_presetAtualLbl != null)
            {
                string baseRot = ((string)_p.PainelJson?["presets"]?[_p.PresetOrigem]?["rotulo"] ?? _p.PresetOrigem).ToUpperInvariant();
                _presetAtualLbl.text = _p.Personalizado ? $"PERSONALIZADO ({baseRot})" : baseRot;
                SetClasse(_presetAtualLbl, "e11-preset-pilula-pers", _p.Personalizado);
            }
            AtualizarCam2();
            AtualizarBenchmark();
        }

        private static void SetClasse(VisualElement el, string cls, bool on)
        {
            if (el == null) return;
            if (on) el.AddToClassList(cls);
            else el.RemoveFromClassList(cls);
        }

        private static float EscalaPopSlot(float progresso, bool temNum)
        {
            if (!temNum || progresso >= 1f) return 1f;
            float u = Mathf.Clamp01(progresso) - 1f;
            const float s = 1.25f;
            float back = 1f + (s + 1f) * u * u * u + s * u * u;
            return Mathf.Lerp(0.28f, 1f, back);
        }

        private void AtualizarAnimacoesPlacares(float dt)
        {
            for (int k = 0; k < _p.NGlobos; k++)
            {
                var anim = _animGlobos[k];
                var (conf, ex) = _p.BolasPlacarGlobo(k);
                if (ex > 0)
                {
                    anim.NumeroDestaque = ex;
                    anim.ProgressoDestaque = Mathf.Min(1f, anim.ProgressoDestaque + dt / 0.28f);
                }
                else
                {
                    anim.ProgressoDestaque = Mathf.Max(0f, anim.ProgressoDestaque - dt / 0.26f);
                    if (anim.ProgressoDestaque <= 0.001f) anim.NumeroDestaque = 0;
                }
                for (int s = 0; s < 6; s++)
                {
                    int atual = s < conf.Count ? conf[s] : 0;
                    if (atual != anim.NumerosSlots[s])
                    {
                        anim.NumerosSlots[s] = atual;
                        anim.ProgressoSlots[s] = atual > 0 ? 0f : 1f;
                    }
                    else if (atual > 0 && anim.ProgressoSlots[s] < 1f)
                    {
                        anim.ProgressoSlots[s] = Mathf.Min(1f, anim.ProgressoSlots[s] + dt / 0.34f);
                    }
                }
            }

            if (_p.NGlobos == 1)
            {
                var a0 = _animGlobos[0];
                float f = 1f - Mathf.Pow(1f - Mathf.Clamp01(a0.ProgressoDestaque), 3f);
                bool vis = f > 0.005f && a0.NumeroDestaque > 0;
                if (vis != _p1gDestVis) { _p1gDestVis = vis; SetVisivel(_placar1gDestBox, vis); }
                if (vis)
                {
                    float larg = Mathf.Round(56f * f * 2f) * 0.5f;
                    if (Mathf.Abs(_p1gDestLarg - larg) > 0.1f) { _p1gDestLarg = larg; _placar1gDestBox.style.width = larg; }
                    if (Mathf.Abs(_p1gDestAlpha - f) > 0.005f) { _p1gDestAlpha = f; _placar1gDestBox.style.opacity = f; }
                    AtualizarEsferaSlot(_placar1gDestSlot, 1, a0.NumeroDestaque);
                }
                for (int i = 0; i < 6; i++)
                {
                    int numI = a0.NumerosSlots[i];
                    AtualizarEsferaSlot(_placar1gSlots[i], i + 1, numI);
                    float esc = EscalaPopSlot(a0.ProgressoSlots[i], numI > 0);
                    if (Mathf.Abs(_placar1gSlots[i].EscalaAtual - esc) > 0.003f)
                    {
                        _placar1gSlots[i].EscalaAtual = esc;
                        _placar1gSlots[i].Root.style.scale = new Scale(new Vector2(esc, esc));
                    }
                }
            }
            else
            {
                for (int k = 0; k < _p.NGlobos; k++)
                {
                    var ak = _animGlobos[k];
                    var cm = _cardsMulti[k];
                    float fk = 1f - Mathf.Pow(1f - Mathf.Clamp01(ak.ProgressoDestaque), 3f);
                    bool vis = fk > 0.005f && ak.NumeroDestaque > 0;
                    if (vis != cm.DestVisivel) { cm.DestVisivel = vis; SetVisivel(cm.DestaqueBox, vis); }
                    if (vis)
                    {
                        float larg = Mathf.Round(32f * fk * 2f) * 0.5f;
                        if (Mathf.Abs(cm.DestLargura - larg) > 0.1f) { cm.DestLargura = larg; cm.DestaqueBox.style.width = larg; }
                        if (Mathf.Abs(cm.DestAlpha - fk) > 0.005f) { cm.DestAlpha = fk; cm.DestaqueBox.style.opacity = fk; }
                        AtualizarEsferaSlot(cm.DestaqueSlot, 1, ak.NumeroDestaque);
                    }
                    for (int i = 0; i < 6; i++)
                    {
                        int numKi = ak.NumerosSlots[i];
                        AtualizarEsferaSlot(cm.Slots[i], i + 1, numKi);
                        float esc = EscalaPopSlot(ak.ProgressoSlots[i], numKi > 0);
                        if (Mathf.Abs(cm.Slots[i].EscalaAtual - esc) > 0.003f)
                        {
                            cm.Slots[i].EscalaAtual = esc;
                            cm.Slots[i].Root.style.scale = new Scale(new Vector2(esc, esc));
                        }
                    }
                }
            }
        }

        public void Quadro(double tSimS, float dt)
        {
            AtualizarSafeArea();
            AtualizarAnimacoesPlacares(Mathf.Max(dt, 1f / 120f));

            long agoraTick = Stopwatch.GetTimestamp();
            long agoraMs = (long)(agoraTick * (1000.0 / Stopwatch.Frequency));
            if (_ultimoTick > 0)
            {
                double dtMs = (agoraTick - _ultimoTick) * 1000.0 / Stopwatch.Frequency;
                _frames1s.Add((agoraMs, dtMs));
                _frames5s.Add((agoraMs, dtMs));
                while (_idx1s < _frames1s.Count && agoraMs - _frames1s[_idx1s].tMs > 1000) _idx1s++;
                if (_idx1s > 256 && _idx1s * 2 >= _frames1s.Count) { _frames1s.RemoveRange(0, _idx1s); _idx1s = 0; }
                while (_idx5s < _frames5s.Count && agoraMs - _frames5s[_idx5s].tMs > 5000) _idx5s++;
                if (_idx5s > 512 && _idx5s * 2 >= _frames5s.Count) { _frames5s.RemoveRange(0, _idx5s); _idx5s = 0; }
            }
            _ultimoTick = agoraTick;

            if (agoraMs - _ultimoTextoMs < 200) return;
            if (_frames1s.Count - _idx1s >= 2) _ultimoTextoMs = agoraMs;

            int pInt = _p.Pausado ? 1 : 0;
            if (_pausadoAnt != pInt) { _pausadoAnt = pInt; SetClasse(_btnPausar, "e11-btn-on", _p.Pausado); }
            int lInt = _p.EscalaTempo < 0.5f ? 1 : 0;
            if (_lentaAnt != lInt) { _lentaAnt = lInt; SetClasse(_btnLenta, "e11-btn-on", lInt == 1); }

            // Métricas de desempenho [F]
            int n1 = _frames1s.Count - _idx1s;
            double soma1 = 0, fps = 0, frameMs = 0, low1 = 0;
            if (n1 > 0)
            {
                var dts = new double[n1];
                for (int i = 0; i < n1; i++) { double d = _frames1s[_idx1s + i].dtMs; soma1 += d; dts[i] = d; }
                frameMs = soma1 / n1;
                fps = frameMs > 0 ? 1000.0 / frameMs : 0;
                Array.Sort(dts);
                double p99 = dts[Math.Min(n1 - 1, (int)(n1 * 0.99))];
                low1 = p99 > 0 ? 1000.0 / p99 : 0;
            }
            double pior5 = 0;
            for (int i = _idx5s; i < _frames5s.Count; i++) if (_frames5s[i].dtMs > pior5) pior5 = _frames5s[i].dtMs;
            double min5 = pior5 > 0 ? 1000.0 / pior5 : 0;

            var m0 = _p.Fisica.ObterMetricasSlot(0);
            double maxR = m0.R;
            for (int k = 1; k < _p.NGlobos; k++) maxR = Math.Max(maxR, _p.Fisica.ObterMetricasSlot(k).R);
            double passoMs = 1000.0 / _p.PassoHz;
            double fisMs = maxR * passoMs;

            string preRot = _p.Personalizado
                ? $"Personalizado (de {(string)_p.PainelJson["presets"]?[_p.PresetOrigem]?["rotulo"]})"
                : ((string)_p.PainelJson["presets"]?[_p.PresetOrigem]?["rotulo"] ?? _p.PresetOrigem);

            _desempenhoLbl.text =
                $"DESEMPENHO [F] ({_p.NGlobos}× globo · {_p.NGlobos * 60} bolas)\n" +
                $"Unity {Application.unityVersion} URP ({_p.NomeRenderizadorCurto()}) · {preRot}\n" +
                $"FPS: {fps:F1} | 1% low: {low1:F1} | mín 5s: {min5:F1}\n" +
                $"Frame: {frameMs:F2} ms (pior 5s: {pior5:F2} ms)\n" +
                $"Física: {fisMs:F2} / {passoMs:F2} ms ({_p.PassoHz:F0} Hz × {_p.Subpassos} sub)\n" +
                $"Draw calls: {_p.Medida.DrawCallsAtuais} | Tris: {_p.Medida.TriangulosAtuais:N0}";

            if (_p.Medida.Rodando || _p.Medida.Preparada) AtualizarBenchmark();

            // Placar 1-globo ou G1..G7
            if (_p.NGlobos == 1)
            {
                var (conf0, ex0) = _p.BolasPlacarGlobo(0);
                int cod = _p.EstadoGlobo(0);
                _placar1gTitulo.text = cod == 0 ? "AGUARDANDO" : (cod == 8 ? "CONCLUÍDO" : "AO VIVO");
                _placar1gSub.text = ex0 > 0
                    ? $"Exibindo bola {ex0:00} · {conf0.Count} / 6"
                    : $"{conf0.Count} / 6 · Semente {_p.SementeSlot(0)}";
                _placar1gPonto.style.backgroundColor = cod == 8
                    ? new Color(0.42f, 0.84f, 1f)
                    : (cod > 0 ? new Color(0.22f, 0.92f, 0.56f) : new Color(0.98f, 0.76f, 0.28f));
            }
            else
            {
                for (int k = 0; k < _p.NGlobos; k++)
                {
                    var (confK, exK) = _p.BolasPlacarGlobo(k);
                    int codK = _p.EstadoGlobo(k);
                    string semS = _p.GlobosCena[k].SementeStr;
                    string semCurto = semS.Length <= 6 ? semS : semS.Substring(0, 6) + "…";
                    _cardsMulti[k].StatusLbl.text = exK > 0
                        ? $"Exibindo {exK:00} · {confK.Count}/6"
                        : $"{(codK == 8 ? "Fim" : (codK > 0 ? "Ativo" : "Pronto"))} · {confK.Count}/6 · s{semCurto}";
                }
            }

            if (EstaVisivel(_cam2Card))
                _cam2Titulo.text = $"CAM 2 · G{_p.GloboFocado + 1} CLOSE-UP [V]";

            if (EstaVisivel(_infoCard))
            {
                string d0 = _p.Fisica.DigestFinalHex(0);
                string dEsp = _p.Fisica.DigestEsperadoHex(0);
                var rep = _p.Reproducao;
                _infoTexto.text =
                    $"INFO TÉCNICA [I]\n\n" +
                    $"SORTEIO\n" +
                    $"Globos: {_p.NGlobos} de 7 ({_p.NGlobos * 60} bolas)\n" +
                    $"Tempo: {(_p.Pausado ? "pausado" : (_p.EscalaTempo < 0.99f ? $"lenta {_p.EscalaTempo:F2}×" : "tempo real"))} ({tSimS:F1} s)\n" +
                    $"Semente do globo 1: {_p.SementeSlot(0)}\n" +
                    $"Digest: {(string.IsNullOrEmpty(d0) ? $"{dEsp} (esperado)" : d0)}\n\n" +
                    $"LOCAL E CLIMA\n" +
                    $"Local: {rep.Localidade}\n" +
                    $"Altitude: {rep.AltitudeM:F0} m · Física: {rep.ModoFisica}\n" +
                    $"Clima: {rep.OrigemClima} · {rep.TemperaturaC:F1} °C · {rep.PressaoHpa:F1} hPa · {rep.UmidadePct:F0}%\n\n" +
                    $"GLOBO 1\n" +
                    $"Roda: {_p.RpmRoda:F0} rpm ({_p.RpmRodaLento:F0} lenta) · Hastes: {_p.RpmAgitador:F0} rpm\n\n" +
                    $"DESEMPENHO\n" +
                    $"Física: {fisMs:F2} / {passoMs:F2} ms · Áudio: {(_p.MusicaAtiva ? $"{(int)(_p.VolumeLinear * 100)}%" : "MUDO")}";
            }

            var auto = _p.EstadoAutoteste();
            string lin = $"física: {m0.CalculadoS:F1} s{(m0.Fim ? " (fim)" : "")} · r {maxR:F3}";
            if (m0.Fim)
            {
                string d = _p.Fisica.DigestFinalHex(0);
                string esp = _p.Fisica.DigestEsperadoHex(0);
                lin += $"\ndigest {d} {(d == esp ? "= referência" : "≠ referência")}";
            }
            if (auto.Rodando || auto.Feitos > 0)
                lin += $"\nautoteste: {auto.Iguais}/{auto.Feitos} iguais de {auto.Total}" + (string.IsNullOrEmpty(auto.Divergentes) ? "" : $" · div: {auto.Divergentes}");
            _estadoFisicaLbl.text = lin;
        }
    }
}
