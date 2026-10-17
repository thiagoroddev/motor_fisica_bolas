# Auditoria histórica das respostas originais — P30, P32, P43 e P52

Data da conferência: 2026-10-16  
Escopo: respostas P30, P32, P43 e P52 adicionadas nesta pasta, comparadas com as perguntas de extração e com as fontes primárias localizadas.

## Estado atual das sínteses temáticas

A avaliação detalhada abaixo registra problemas das respostas originais do NotebookLM e fica preservada como histórico. Desde então, as fontes foram localizadas e os quatro temas foram sintetizados nos arquivos indicados; para uso atual, prevalecem essas sínteses, não o veredito antigo desta auditoria.

| ID | Registro atualizado | Síntese vigente |
|---|---|---|
| P30 | A resposta original continha alternativas incompatíveis; a fonte primária de Vella foi consultada para a síntese. | [P30 — Vella: indentação de cascas pressurizadas](../temas-pesquisa/P30.md) |
| P32 | As respostas originais não separavam adequadamente contato com probe/plano e carga pontual. | [P32 — contato e rigidez de cascas](../temas-pesquisa/P32.md) |
| P43 | As respostas originais misturavam a lei exponencial de Robinson, ajustes de Watts–Ferrer/Sawicki e uma fórmula racional sem autoria. | [P43 — saturação do coeficiente de sustentação](../temas-pesquisa/P43.md) |
| P52 | A resposta original tratava como experimento o modelo teórico de Kajiyama e não preservava suas convenções. | [P52 — colisão oblíqua de bolas empilhadas](../temas-pesquisa/P52.md) |

Essas quatro sínteses são o resultado máximo obtido com as fontes publicadas localizadas. Isso não quer dizer que cada campo de parâmetros de todas as bolas esteja completo; a cobertura por bola e as novas perguntas para dados estruturais estão em [11 — Inventário e perguntas](../processso-pesquisa/11-matriz-e-perguntas-parametros-bolas.md). As outras divergências serão pesquisadas em perguntas individuais, conforme o fluxo definido pelo usuário.

## Auditoria histórica das respostas originais

Os comentários abaixo avaliam somente os textos brutos que chegaram nesta pasta. Suas recomendações de “refazer” P30/P32/P43/P52 foram supersedidas pelas sínteses temáticas acima e não devem ser lidas como pendências atuais.

## Conferência por pergunta

### P30 — Vella: indentação de casca pressurizada

**O que está confirmado:** o trabalho modela uma força pontual aplicada no polo de uma casca esférica pressurizada. O ensaio macroscópico usa uma bola Pezzi de raio 18,5 cm, parede de 1 mm, módulo de Young medido de 2,3 MPa e Poisson assumido como 0,5; o indentador hemisférico tem raio de curvatura de aproximadamente 3 mm. Foram testadas pressões de 1,2 e 5,4 kPa. O artigo separa o regime de pequena indentação do de grande indentação.

**Equações que batem com o artigo:** a expressão transcrita como Eq. 3.6 para \(k_1\), a escala \(\ell_b\) e o parâmetro \(\tau\) correspondem à formulação de Vella et al. A aproximação de alta pressão para pequena indentação é \(k_1 \sim \pi pR/\log(2\tau)\) (Eq. 3.7). Para grande indentação, o artigo dá \(F \sim \pi pR w_0\), portanto \(k_2 \sim \pi pR\) (Eqs. 4.8 e 5.1).

**O que impede fechar:** a resposta oferece ainda \(k_1=8B/\ell_b^2\sqrt{1+\tau}\) e \(k_1\approx2\pi\sqrt{pEhR}\) como alternativas. Essas expressões não são as fórmulas publicadas nas Eqs. 3.6–3.7 e entram em conflito com a expressão correta que a própria resposta já transcreveu. A descrição da Eq. 3.7 deve identificá-la como assíntota de alta pressão, não como ajuste experimental. A referência “Oxford Report 11/31” também deve ser substituída pela identificação bibliográfica do artigo e pela localização correta.

**Ação:** preservar os dados experimentais; remover as alternativas não sustentadas; conferir sinais/notação e transcrever as equações a partir do artigo. Depois disso, P30 pode ser fechado.

Fonte primária: [Vella et al., “The indentation of pressurized elastic shells”](https://imechanica.org/sites/default/files/Vella%20et%20al%202011-RSIF.pdf), em especial Eqs. 3.3–3.7, 4.7–4.8 e 5.1; ensaio da bola nas pp. 2–3 do PDF.

### P32 — Couturier: sonda esférica/placa plana; Sun–Paulose: outras geometrias

**O que está confirmado:** Couturier, Vella e Boudaoud estudam uma casca esférica pressurizada comprimida por uma sonda esférica ou por uma placa plana. No limite de contato pequeno e deslocamento pequeno, o artigo fornece \(F=\epsilon Eh k_1 w_0\) (Eq. 29), com \(k_1\) definido pela Eq. 25 e parâmetros \(\epsilon\) e \(\hat p\) nas Eqs. 22–23. A dependência do raio da sonda aparece nos termos de ordem superior e nas relações que envolvem o raio da área de contato. Sun–Paulose trata de cascas **elipsoidais e cilíndricas**, uma geometria distinta da esfera.

**O que está errado ou ausente na resposta:** ela não separa nem transcreve as equações de força e contato de Couturier para sonda esférica e placa plana. A expressão de \(\ell_p\) apresentada tem dimensão incorreta para um comprimento; na passagem para o resultado final, a expressão de alta pressão omite o fator logarítmico da rigidez inicial; e \(k_2=2\pi pR\) conflita com a assíntota \(k_2\sim\pi pR\) de Vella. A seção de Sun–Paulose diz que o resultado não foi encontrado, portanto a solicitação continua sem resposta. As expressões de pressão de contato e de casca elipsoidal/cilíndrica precisam ser verificadas antes de qualquer uso.

**Ação:** refazer a extração de Couturier separando probe esférica de placa plana, com as equações numeradas, parâmetros adimensionais e limites de validade. Acrescentar uma síntese fiel de Sun–Paulose: cascas elipsoidais/cilíndricas, rigidez de indentação linear e regimes de pressão, sem transportar fórmulas da esfera para essas formas.

Fontes primárias: [Couturier, Vella & Boudaoud, “Compression of a pressurized spherical shell by a spherical or flat probe”](https://arxiv.org/abs/2111.09710), Eqs. 22–30 e conclusão; [Sun & Paulose, “Indentation responses of pressurized ellipsoidal and cylindrical elastic shells”](https://arxiv.org/abs/2103.06307).

### P43 — Saturação de Magnus e Robinson

Os arquivos atuais de P43 são a resposta e o relatório do NotebookLM sobre Robinson & Robinson. A resposta transcreve a lei exponencial atribuída à Eq. (10), mas erra ao atribuir a Sawicki a lei racional: Sawicki et al. apresentam um ajuste bilinear na Eq. (29), p. 1156. O relatório ainda inventaria um domínio universal e explica a saturação por um mecanismo não localizado na fonte. Veja a [auditoria dos arquivos](P43-resposta-anexada-revisada.md).

**Pendência para fechar:** refazer a resposta usando os artigos primários selecionados, corrigir a comparação com Sawicki e separar a aproximação de Watts–Ferrer resumida por Nathan dos dados originais. Conferir diretamente os coeficientes e a página impressa da Eq. (10) de Robinson. Até lá, o registro seguro é “Eq. (10), Fig. 5”; a fórmula racional fica sem autoria confirmada.

### P52 — Kajiyama: colisão oblíqua de duas bolas

**O que está confirmado:** o artigo foi localizado e apresenta um modelo de colisão oblíqua no modelo de colisões independentes, assumindo colisões elásticas. A convenção é tal que \(\theta=90^\circ\) representa as bolas empilhadas verticalmente. O texto usa \(\mu=m/M\); entre as equações publicadas estão as Eqs. 7–12 para as velocidades antes/depois, e a otimização ideal dá \(\theta_{\max}=63{,}2^\circ\) e velocidade resultante \(2{,}72v_0\) (Eqs. 17–20).

**Erro decisivo:** apesar do título da seção conter “experiment”, o artigo não relata uma bancada nem medições com bolas reais. Ele calcula a geometria possível de uma bola de tênis sobre uma bola de handebol tamanho II, observa que a razão de massas real é finita (μ = 0,149–0,183) e diz que o cálculo precisaria ser modificado para experimentos reais; conclui explicitamente que a análise teórica e experimental será trabalho futuro. Portanto, a afirmação de que Kajiyama testou empiricamente bolas reais é falsa.

**Outras divergências:** a resposta muda o problema para coeficientes de restituição genéricos \(e_g\) e \(e\), que não são as hipóteses do modelo de Kajiyama; também trata \(\theta=0^\circ\) como alinhamento vertical, mas no artigo o alinhamento vertical é \(\theta=90^\circ\). Assim, a álgebra incluída não valida a fórmula do projeto nem pode ser atribuída ao artigo.

**Ação:** reescrever a partir das Eqs. 1–21 do artigo, mantendo a convenção angular original e separando claramente os resultados ideais dos exemplos geométricos com bolas reais. Marcar o artigo como teórico, sem validação experimental relatada.

Fonte primária: [Kajiyama, “Obliquely aligned bouncing ball experiment”](https://dialnet.unirioja.es/descarga/articulo/7023975.pdf), Eqs. 1–21 e conclusão, especialmente pp. 1–3 do PDF.

## Próxima rodada

As ações antigas listadas anteriormente foram supersedidas pelas sínteses P30, P32, P43 e P52. Para as pendências restantes, consulte [04 — Pendências de dados publicados](../processso-pesquisa/04-pendencias-de-validacao.md) e faça as buscas específicas em ordem individual. Nenhuma etapa depende de observação ou experimento feito pelo usuário.
