#include "E11Interface.h"

#include "Brushes/SlateRoundedBoxBrush.h"
#include "Styling/CoreStyle.h"
#include "Widgets/Input/SButton.h"
#include "Widgets/Layout/SBorder.h"
#include "Widgets/Layout/SBox.h"
#include "Widgets/SBoxPanel.h"
#include "Widgets/SOverlay.h"
#include "Widgets/Text/STextBlock.h"

namespace
{
	// As cores da interface da Godot (painel.gd), tiradas do Bevy.
	const FLinearColor FundoBarra(0.04f, 0.06f, 0.11f, 0.88f);
	const FLinearColor FundoCard(0.035f, 0.072f, 0.155f, 0.92f);
	const FLinearColor Champanhe(0.92f, 0.78f, 0.48f);
	const FLinearColor CorSecao(0.95f, 0.64f, 0.24f);
	const FLinearColor CorEspera(0.98f, 0.76f, 0.28f);
	const FLinearColor CorVivo(0.22f, 0.92f, 0.56f);
	const FLinearColor CorFim(0.42f, 0.84f, 1.0f);
	const FLinearColor TextoSuave(0.76f, 0.84f, 0.94f);

	FSlateFontInfo Fonte(int32 Tamanho, bool bNegrito = false)
	{
		return FCoreStyle::GetDefaultFontStyle(bNegrito ? "Bold" : "Regular", Tamanho);
	}

	/** Cores do texto com a conversão sRGB do Slate: as constantes acima são sRGB, como as da Godot. */
	FSlateColor Srgb(const FLinearColor& C) { return FSlateColor(FLinearColor::FromSRGBColor(C.ToFColor(false))); }
	FLinearColor SrgbL(const FLinearColor& C)
	{
		FLinearColor L = FLinearColor::FromSRGBColor(C.ToFColor(false));
		L.A = C.A;
		return L;
	}

	FString RotuloEstado(int32 Cod)
	{
		return Cod == 0 ? TEXT("AGUARDANDO") : Cod == 8 ? TEXT("CONCLUÍDO") : TEXT("AO VIVO");
	}

	FString RotuloTecnico(int32 Cod)
	{
		static const TCHAR* Nomes[] = { TEXT("bolas nos tubos"), TEXT("soltando bolas"), TEXT("misturando"),
			TEXT("alinhando catraca"), TEXT("desacelerando"), TEXT("capturando"), TEXT("acelerando"),
			TEXT("finalizando"), TEXT("concluído") };
		return Cod >= 0 && Cod <= 8 ? Nomes[Cod] : TEXT("aguardando");
	}

	struct FAtalho { const TCHAR* Teclas; const TCHAR* Faz; };
	struct FCategoria { const TCHAR* Nome; TArray<FAtalho> Itens; };

	/** O catálogo do Bevy (src/sorteio/atalhos.rs), só com o que esta engine faz. */
	const TArray<FCategoria>& Catalogo()
	{
		static const TArray<FCategoria> C = {
			{ TEXT("SORTEIO"), { { TEXT("Espaço"), TEXT("Medir (sorteio do início e roteiro de 70 s)") }, { TEXT("R"), TEXT("Reiniciar") },
				{ TEXT("P"), TEXT("Pausar / continuar") }, { TEXT("C"), TEXT("Câmera lenta (0,25×)") },
				{ TEXT("1 / 2 / 3"), TEXT("Presets Mínima, Média e Alta") } } },
			{ TEXT("GLOBOS"), { { TEXT("Q"), TEXT("Mais um globo (até 7)") }, { TEXT("E"), TEXT("Menos um globo") } } },
			{ TEXT("CÂMERA"), { { TEXT("F1 a F7"), TEXT("Câmeras do globo 1 a 7") }, { TEXT("0"), TEXT("Visão geral (todos os globos)") },
				{ TEXT("X / Shift+X"), TEXT("Próxima / anterior câmera do grupo") }, { TEXT("V"), TEXT("Prévia da CAM 2") },
				{ TEXT("A / D"), TEXT("Orbitar (ou botão direito)") }, { TEXT("Setas"), TEXT("Mover o alvo") }, { TEXT("Roda"), TEXT("Zoom") } } },
			{ TEXT("PAINÉIS"), { { TEXT("K"), TEXT("Atalhos (este painel)") }, { TEXT("G"), TEXT("Gráficos") }, { TEXT("I"), TEXT("Info técnica") },
				{ TEXT("F / F9"), TEXT("Desempenho (FPS)") }, { TEXT("B"), TEXT("Placar") }, { TEXT("N"), TEXT("Cartão do benchmark") },
				{ TEXT("T"), TEXT("Tema claro / escuro") }, { TEXT("H / F10"), TEXT("Ocultar toda a interface") }, { TEXT("Esc"), TEXT("Fechar painel aberto") } } },
			{ TEXT("ÁUDIO"), { { TEXT("M"), TEXT("Música liga / desliga") }, { TEXT("- / +"), TEXT("Volume") } } },
		};
		return C;
	}
}

void SE11Interface::Construct(const FArguments& Args)
{
	E = Args._Estado;
	Acao = Args._Acao;
	auto Visivel = [](TFunction<bool()> F)
	{
		return TAttribute<EVisibility>::CreateLambda([F] { return F() ? EVisibility::SelfHitTestInvisible : EVisibility::Collapsed; });
	};
	ChildSlot
	[
		SNew(SOverlay)
		+ SOverlay::Slot().HAlign(HAlign_Right).VAlign(VAlign_Top).Padding(16.f)
		[
			SNew(SVerticalBox)
			+ SVerticalBox::Slot().AutoHeight().HAlign(HAlign_Right)[BarraSuperior()]
			+ SVerticalBox::Slot().AutoHeight().HAlign(HAlign_Right).Padding(0, 8, 0, 0)
			[
				SNew(SBox).Visibility(Visivel([this] { return E->bPlacar && E->NGlobos > 1; }))[ColunaGlobos()]
			]
		]
		+ SOverlay::Slot().HAlign(HAlign_Center).VAlign(VAlign_Bottom).Padding(0, 0, 0, 22)
		[
			SNew(SBox).Visibility(Visivel([this] { return E->bPlacar && E->NGlobos == 1; }))[Placar1Globo()]
		]
		+ SOverlay::Slot().HAlign(HAlign_Left).VAlign(VAlign_Bottom).Padding(16.f)
		[
			SNew(SBox).Visibility(Visivel([this] { return E->bDesempenho; }))[CartaoDesempenho()]
		]
		+ SOverlay::Slot().HAlign(HAlign_Center).VAlign(VAlign_Center)
		[
			SNew(SBox).Visibility(Visivel([this] { return E->bAtalhos; }))[CartaoAtalhos()]
		]
		+ SOverlay::Slot().HAlign(HAlign_Center).VAlign(VAlign_Center)
		[
			SNew(SBox).Visibility(Visivel([this] { return E->bInfo && !E->bAtalhos; }))[CartaoInfo()]
		]
	];
}

const FSlateBrush* SE11Interface::Circulo(float Tamanho)
{
	return Cantos(Tamanho * 0.5f);
}

const FSlateBrush* SE11Interface::Cantos(float Raio)
{
	const int32 Chave = FMath::RoundToInt(Raio * 10.f);
	if (const TSharedPtr<FSlateBrush>* B = Brushes.Find(Chave)) return B->Get();
	TSharedPtr<FSlateBrush> Novo = MakeShared<FSlateRoundedBoxBrush>(FLinearColor::White, Raio);
	Brushes.Add(Chave, Novo);
	return Novo.Get();
}

TSharedRef<SWidget> SE11Interface::Esfera(TFunction<int32()> Numero, int32 Indice, float Tamanho)
{
	TSharedPtr<FE11EstadoUi> Es = E;
	auto CorFinal = [Es, Numero]() -> FLinearColor
	{
		const int32 N = Numero();
		return N > 0 && Es->Paleta.Num() == 10 ? Es->Paleta[N % 10] : FLinearColor::White;
	};
	auto Clara = [CorFinal]() { const FLinearColor C = CorFinal(); return C.R > 0.68f && C.G > 0.68f && C.B > 0.6f; };
	const float Miolo = FMath::RoundToFloat(Tamanho * 0.62f / 2.f) * 2.f;
	return SNew(SBox).WidthOverride(Tamanho).HeightOverride(Tamanho)
	[
		SNew(SOverlay)
		+ SOverlay::Slot()
		[
			SNew(SBorder).BorderImage(Circulo(Tamanho))
			.BorderBackgroundColor_Lambda([Numero]() { return Numero() > 0 ? SrgbL(FLinearColor(0.96f, 0.97f, 1.f, 0.65f)) : SrgbL(FLinearColor(0.58f, 0.74f, 0.92f, 0.6f)); })
		]
		+ SOverlay::Slot().Padding(2.f)
		[
			SNew(SBorder).BorderImage(Circulo(Tamanho - 4.f))
			.BorderBackgroundColor_Lambda([Numero, CorFinal]() { return Numero() > 0 ? CorFinal() : SrgbL(FLinearColor(0.08f, 0.14f, 0.26f, 0.85f)); })
		]
		+ SOverlay::Slot().HAlign(HAlign_Center).VAlign(VAlign_Center)
		[
			SNew(SBox).WidthOverride(Miolo).HeightOverride(Miolo)
			[
				SNew(SBorder).BorderImage(Circulo(Miolo)).Padding(0.f).HAlign(HAlign_Center).VAlign(VAlign_Center)
				.BorderBackgroundColor_Lambda([Numero, Clara]()
				{
					if (Numero() <= 0) return FLinearColor::Transparent;
					return Clara() ? SrgbL(FLinearColor(0.12f, 0.13f, 0.15f)) : SrgbL(FLinearColor(0.97f, 0.95f, 0.90f));
				})
				[
					SNew(STextBlock).Font(Fonte(FMath::RoundToInt(Tamanho * 0.27f), true)).Justification(ETextJustify::Center)
					.Text_Lambda([Numero, Indice]() { const int32 N = Numero(); return FText::FromString(N > 0 ? FString::Printf(TEXT("%02d"), N) : FString::FromInt(Indice)); })
					.ColorAndOpacity_Lambda([Numero, Clara]()
					{
						if (Numero() <= 0) return Srgb(FLinearColor(0.78f, 0.84f, 0.94f, 0.65f));
						return Clara() ? Srgb(FLinearColor(0.97f, 0.95f, 0.90f)) : Srgb(FLinearColor(0.08f, 0.09f, 0.11f));
					})
				]
			]
		]
	];
}

TSharedRef<SWidget> SE11Interface::BarraSuperior()
{
	auto Botao = [this](const FString& Rotulo, const FString& Id, TFunction<bool()> Ativo)
	{
		return SNew(SButton).IsFocusable(false).ContentPadding(FMargin(10.f, 4.f))
			.ButtonColorAndOpacity_Lambda([Ativo]() { return Ativo() ? SrgbL(FLinearColor(0.42f, 0.30f, 0.10f)) : SrgbL(FLinearColor(0.08f, 0.12f, 0.22f)); })
			.OnClicked_Lambda([this, Id]() { Acao(Id); return FReply::Handled(); })
			[SNew(STextBlock).Font(Fonte(10, true)).Text(FText::FromString(Rotulo)).ColorAndOpacity(Srgb(FLinearColor(0.95f, 0.97f, 1.f)))];
	};
	TSharedPtr<FE11EstadoUi> Es = E;
	return SNew(SBorder).BorderImage(Cantos(10.f)).BorderBackgroundColor(SrgbL(FundoBarra)).Padding(FMargin(10.f, 6.f))
	[
		SNew(SHorizontalBox)
		+ SHorizontalBox::Slot().AutoWidth().VAlign(VAlign_Center).Padding(0, 0, 10, 0)
		[
			SNew(STextBlock).Font(Fonte(10, true)).ColorAndOpacity(Srgb(Champanhe))
			.Text_Lambda([Es]()
			{
				const FString Semente = Es->Globos.Num() ? FString::Printf(TEXT("%llu"), Es->Globos[0].Semente) : TEXT("?");
				const FString Estado = Es->bPausado ? TEXT(" · PAUSADO") : Es->EscalaTempo < 1.0 ? TEXT(" · 0,25×") : TEXT("");
				return FText::FromString(FString::Printf(TEXT("UNREAL 5.9 · SORTEIO · %d globo(s) · semente %s%s"), Es->NGlobos, *Semente, *Estado));
			})
		]
		+ SHorizontalBox::Slot().AutoWidth().Padding(2, 0)[Botao(TEXT("Atalhos [K]"), TEXT("atalhos"), [Es] { return Es->bAtalhos; })]
		+ SHorizontalBox::Slot().AutoWidth().Padding(2, 0)[Botao(TEXT("Gráficos [G]"), TEXT("painel"), [] { return false; })]
		+ SHorizontalBox::Slot().AutoWidth().Padding(2, 0)[Botao(TEXT("Info [I]"), TEXT("info"), [Es] { return Es->bInfo; })]
		+ SHorizontalBox::Slot().AutoWidth().Padding(2, 0)[Botao(TEXT("Desempenho [F]"), TEXT("desempenho"), [Es] { return Es->bDesempenho; })]
		+ SHorizontalBox::Slot().AutoWidth().Padding(2, 0)[Botao(TEXT("Música [M]"), TEXT("musica"), [Es] { return Es->bMusica; })]
	];
}

TSharedRef<SWidget> SE11Interface::Placar1Globo()
{
	TSharedPtr<FE11EstadoUi> Es = E;
	auto Globo = [Es]() -> const FE11GloboUi& { static const FE11GloboUi Vazio; return Es->Globos.Num() ? Es->Globos[0] : Vazio; };
	TSharedRef<SHorizontalBox> Slots = SNew(SHorizontalBox);
	for (int32 I = 0; I < 6; ++I)
	{
		Slots->AddSlot().AutoWidth().Padding(4, 0)[Esfera([Globo, I]() { const auto& G = Globo(); return I < G.Confirmadas.Num() ? G.Confirmadas[I] : 0; }, I + 1, 50.f)];
	}
	return SNew(SBorder).BorderImage(Cantos(14.f)).BorderBackgroundColor(SrgbL(FundoBarra)).Padding(0.f)
	[
		SNew(SVerticalBox)
		+ SVerticalBox::Slot().AutoHeight()[SNew(SBorder).BorderImage(Cantos(1.5f)).BorderBackgroundColor(SrgbL(Champanhe)).Padding(0, 1.5f)]
		+ SVerticalBox::Slot().AutoHeight().Padding(FMargin(16.f, 8.f))
		[
			SNew(SHorizontalBox)
			+ SHorizontalBox::Slot().AutoWidth().VAlign(VAlign_Center).Padding(0, 0, 14, 0)
			[
				SNew(SBox).WidthOverride(190.f)
				[
					SNew(SVerticalBox)
					+ SVerticalBox::Slot().AutoHeight()
					[
						SNew(SHorizontalBox)
						+ SHorizontalBox::Slot().AutoWidth().VAlign(VAlign_Center).Padding(0, 0, 6, 0)
						[
							SNew(SBox).WidthOverride(9.f).HeightOverride(9.f)
							[
								SNew(SBorder).BorderImage(Circulo(9.f)).BorderBackgroundColor_Lambda([Globo]()
								{
									const int32 S = Globo().Estado;
									return SrgbL(S == 0 ? CorEspera : S == 8 ? CorFim : CorVivo);
								})
							]
						]
						+ SHorizontalBox::Slot().AutoWidth()
						[
							SNew(STextBlock).Font(Fonte(13, true)).ColorAndOpacity(Srgb(FLinearColor(0.95f, 0.97f, 1.f)))
							.Text_Lambda([Globo]() { return FText::FromString(RotuloEstado(Globo().Estado)); })
						]
					]
					+ SVerticalBox::Slot().AutoHeight()
					[
						SNew(STextBlock).Font(Fonte(10)).ColorAndOpacity(Srgb(TextoSuave))
						.Text_Lambda([Globo]()
						{
							const auto& G = Globo();
							return FText::FromString(FString::Printf(TEXT("%d / 6 · Semente %llu · %s"), G.Confirmadas.Num() + (G.EmExibicao > 0 ? 1 : 0), G.Semente, *RotuloTecnico(G.Estado)));
						})
					]
				]
			]
			+ SHorizontalBox::Slot().AutoWidth().VAlign(VAlign_Center).Padding(0, 0, 14, 0)
			[
				// O quadrado dourado: a bola na catraca ou na calha, antes de cair na caixa (y >= 0,689 m).
				SNew(SBox).WidthOverride(64.f).HeightOverride(64.f)
				.Visibility_Lambda([Globo]() { return Globo().EmExibicao > 0 ? EVisibility::SelfHitTestInvisible : EVisibility::Hidden; })
				[
					SNew(SOverlay)
					+ SOverlay::Slot()[SNew(SBorder).BorderImage(Cantos(10.f)).BorderBackgroundColor(SrgbL(FLinearColor(0.96f, 0.80f, 0.44f, 0.94f)))]
					+ SOverlay::Slot().Padding(2.f)[SNew(SBorder).BorderImage(Cantos(8.f)).BorderBackgroundColor(SrgbL(FLinearColor(0.08f, 0.17f, 0.32f, 0.94f)))]
					+ SOverlay::Slot().HAlign(HAlign_Center).VAlign(VAlign_Center)[Esfera([Globo]() { return Globo().EmExibicao; }, 1, 52.f)]
				]
			]
			+ SHorizontalBox::Slot().AutoWidth().VAlign(VAlign_Center).Padding(0, 0, 14, 0)
			[
				SNew(SBox).WidthOverride(2.f).HeightOverride(42.f)[SNew(SBorder).BorderImage(Cantos(1.f)).BorderBackgroundColor(SrgbL(FLinearColor(0.92f, 0.78f, 0.48f, 0.36f)))]
			]
			+ SHorizontalBox::Slot().AutoWidth().VAlign(VAlign_Center)[Slots]
		]
	];
}

TSharedRef<SWidget> SE11Interface::ColunaGlobos()
{
	TSharedRef<SVerticalBox> Col = SNew(SVerticalBox);
	TSharedPtr<FE11EstadoUi> Es = E;
	for (int32 K = 0; K < 7; ++K)
	{
		auto Globo = [Es, K]() -> const FE11GloboUi& { static const FE11GloboUi Vazio; return K < Es->Globos.Num() ? Es->Globos[K] : Vazio; };
		TSharedRef<SHorizontalBox> Linha = SNew(SHorizontalBox);
		Linha->AddSlot().AutoWidth().Padding(0, 0, 4, 0)
		[
			SNew(SBox).WidthOverride(34.f).HeightOverride(34.f)
			.Visibility_Lambda([Globo]() { return Globo().EmExibicao > 0 ? EVisibility::SelfHitTestInvisible : EVisibility::Hidden; })
			[
				SNew(SOverlay)
				+ SOverlay::Slot()[SNew(SBorder).BorderImage(Cantos(7.f)).BorderBackgroundColor(SrgbL(FLinearColor(0.96f, 0.80f, 0.44f, 0.92f)))]
				+ SOverlay::Slot().Padding(2.f)[SNew(SBorder).BorderImage(Cantos(5.f)).BorderBackgroundColor(SrgbL(FLinearColor(0.08f, 0.17f, 0.32f, 0.94f)))]
				+ SOverlay::Slot().HAlign(HAlign_Center).VAlign(VAlign_Center)[Esfera([Globo]() { return Globo().EmExibicao; }, 1, 28.f)]
			]
		];
		for (int32 I = 0; I < 6; ++I)
		{
			Linha->AddSlot().AutoWidth().Padding(2, 0)[Esfera([Globo, I]() { const auto& G = Globo(); return I < G.Confirmadas.Num() ? G.Confirmadas[I] : 0; }, I + 1, 28.f)];
		}
		Col->AddSlot().AutoHeight().Padding(0, 2)
		[
			SNew(SBox).WidthOverride(262.f)
			.Visibility_Lambda([Es, K]() { return K < Es->NGlobos ? EVisibility::SelfHitTestInvisible : EVisibility::Collapsed; })
			[
				SNew(SBorder).BorderImage(Cantos(8.f)).Padding(FMargin(8.f, 4.f))
				.BorderBackgroundColor_Lambda([Es, K]() { return SrgbL(K == Es->GloboFocado ? FLinearColor(0.10f, 0.16f, 0.30f, 0.94f) : FundoCard); })
				[
					SNew(SVerticalBox)
					+ SVerticalBox::Slot().AutoHeight()
					[
						SNew(SHorizontalBox)
						+ SHorizontalBox::Slot().AutoWidth()
						[
							SNew(SButton).IsFocusable(false).ContentPadding(FMargin(6.f, 1.f))
							.ButtonColorAndOpacity(SrgbL(FLinearColor(0.10f, 0.16f, 0.30f)))
							.OnClicked_Lambda([this, K]() { Acao(FString::Printf(TEXT("foco:%d"), K)); return FReply::Handled(); })
							[SNew(STextBlock).Font(Fonte(9, true)).Text(FText::FromString(FString::Printf(TEXT("G%d [F%d]"), K + 1, K + 1))).ColorAndOpacity(Srgb(Champanhe))]
						]
						+ SHorizontalBox::Slot().FillWidth(1.f).HAlign(HAlign_Right).VAlign(VAlign_Center)
						[
							SNew(STextBlock).Font(Fonte(9)).ColorAndOpacity(Srgb(TextoSuave))
							.Text_Lambda([Globo]()
							{
								const auto& G = Globo();
								return FText::FromString(FString::Printf(TEXT("%s · %d/6"), *RotuloTecnico(G.Estado), G.Confirmadas.Num() + (G.EmExibicao > 0 ? 1 : 0)));
							})
						]
					]
					+ SVerticalBox::Slot().AutoHeight().HAlign(HAlign_Right).Padding(0, 3, 0, 0)[Linha]
				]
			]
		];
	}
	return Col;
}

TSharedRef<SWidget> SE11Interface::CartaoAtalhos()
{
	TSharedRef<SVerticalBox> Lista = SNew(SVerticalBox);
	Lista->AddSlot().AutoHeight().Padding(0, 0, 0, 8)
	[
		SNew(STextBlock).Font(Fonte(12, true)).Text(FText::FromString(TEXT("ATALHOS [K]"))).ColorAndOpacity(Srgb(Champanhe))
	];
	for (const FCategoria& C : Catalogo())
	{
		Lista->AddSlot().AutoHeight().Padding(0, 6, 0, 2)[SNew(STextBlock).Font(Fonte(10, true)).Text(FText::FromString(C.Nome)).ColorAndOpacity(Srgb(CorSecao))];
		for (const FAtalho& A : C.Itens)
		{
			Lista->AddSlot().AutoHeight()
			[
				SNew(SHorizontalBox)
				+ SHorizontalBox::Slot().AutoWidth()[SNew(SBox).WidthOverride(110.f)[SNew(STextBlock).Font(Fonte(10, true)).Text(FText::FromString(A.Teclas)).ColorAndOpacity(Srgb(FLinearColor(0.95f, 0.97f, 1.f)))]]
				+ SHorizontalBox::Slot().AutoWidth()[SNew(STextBlock).Font(Fonte(10)).Text(FText::FromString(A.Faz)).ColorAndOpacity(Srgb(TextoSuave))]
			];
		}
	}
	return SNew(SBorder).BorderImage(Cantos(12.f)).BorderBackgroundColor(SrgbL(FLinearColor(0.055f, 0.07f, 0.098f, 0.95f))).Padding(18.f)[Lista];
}

TSharedRef<SWidget> SE11Interface::CartaoInfo()
{
	TSharedPtr<FE11EstadoUi> Es = E;
	return SNew(SBorder).BorderImage(Cantos(12.f)).BorderBackgroundColor(SrgbL(FLinearColor(0.055f, 0.07f, 0.098f, 0.95f))).Padding(18.f)
	[
		SNew(SVerticalBox)
		+ SVerticalBox::Slot().AutoHeight().Padding(0, 0, 0, 8)[SNew(STextBlock).Font(Fonte(12, true)).Text(FText::FromString(TEXT("INFO TÉCNICA [I]"))).ColorAndOpacity(Srgb(Champanhe))]
		+ SVerticalBox::Slot().AutoHeight()
		[
			SNew(STextBlock).Font(Fonte(10)).ColorAndOpacity(Srgb(TextoSuave))
			.Text_Lambda([Es]()
			{
				return FText::FromString(FString::Printf(TEXT("%s\nPreset: %s · tema %s · câmera %s\nGlobos: %d · sorteio %s"), *Es->Info, *Es->Preset, *Es->Tema,
					*Es->Vista, Es->NGlobos, Es->bTocando ? *FString::Printf(TEXT("em %.1f s"), Es->TempoS) : TEXT("parado")));
			})
		]
	];
}

TSharedRef<SWidget> SE11Interface::CartaoDesempenho()
{
	TSharedPtr<FE11EstadoUi> Es = E;
	return SNew(SBorder).BorderImage(Cantos(10.f)).BorderBackgroundColor(SrgbL(FundoBarra)).Padding(FMargin(12.f, 8.f))
	[
		SNew(SVerticalBox)
		+ SVerticalBox::Slot().AutoHeight()
		[
			SNew(STextBlock).Font(Fonte(16, true)).ColorAndOpacity(Srgb(CorVivo))
			.Text_Lambda([Es]() { return FText::FromString(FString::Printf(TEXT("%.0f FPS"), Es->Fps)); })
		]
		+ SVerticalBox::Slot().AutoHeight()
		[
			SNew(STextBlock).Font(Fonte(10)).ColorAndOpacity(Srgb(TextoSuave))
			.Text_Lambda([Es]()
			{
				return FText::FromString(FString::Printf(TEXT("quadro %.2f ms · CPU %.2f ms · GPU %.2f ms\n%.0f draw calls · %.0f mil triângulos"),
					Es->QuadroMs, Es->CpuMs, Es->GpuMs, Es->DrawCalls, Es->Triangulos / 1000.0));
			})
		]
	];
}
