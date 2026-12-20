#include "E11Painel.h"

#include "Dom/JsonObject.h"
#include "Misc/FileHelper.h"
#include "Misc/Paths.h"
#include "Serialization/JsonReader.h"
#include "Serialization/JsonSerializer.h"
#include "Serialization/JsonWriter.h"
#include "Styling/CoreStyle.h"
#include "Widgets/Input/SButton.h"
#include "Widgets/Layout/SBorder.h"
#include "Widgets/Layout/SBox.h"
#include "Widgets/Layout/SScrollBox.h"
#include "Widgets/SBoxPanel.h"
#include "Widgets/Text/STextBlock.h"

namespace
{
	FString ArquivoSalvo() { return FPaths::Combine(FPaths::ProjectSavedDir(), TEXT("E11Painel.json")); }

	const FSlateFontInfo Fonte(int32 Tamanho, bool bNegrito = false)
	{
		return FCoreStyle::GetDefaultFontStyle(bNegrito ? "Bold" : "Regular", Tamanho);
	}

	const FLinearColor Laranja(0.95f, 0.42f, 0.08f);
	const FLinearColor Apagado(0.10f, 0.12f, 0.18f);
}

void FE11Config::Carregar(const TSharedPtr<FJsonObject>& Painel, const TArray<FString>& Implementadas)
{
	Contrato = Painel;
	ItensLidos.Reset();
	GruposLidos.Reset();
	PadraoTexto.Reset();
	if (!Painel.IsValid()) return;

	for (const TSharedPtr<FJsonValue>& V : Painel->GetArrayField(TEXT("grupos")))
	{
		const TSharedPtr<FJsonObject> G = V->AsObject();
		GruposLidos.Emplace(G->GetStringField(TEXT("id")), G->GetStringField(TEXT("rotulo")));
	}
	for (const TSharedPtr<FJsonValue>& V : Painel->GetArrayField(TEXT("configuracoes")))
	{
		const TSharedPtr<FJsonObject> C = V->AsObject();
		FE11Item I;
		I.Id = C->GetStringField(TEXT("id"));
		bool bTem = false;
		const TSharedPtr<FJsonObject>* TemJson = nullptr;
		if (C->TryGetObjectField(TEXT("tem"), TemJson)) (*TemJson)->TryGetBoolField(TEXT("unreal"), bTem);
		if (!bTem || !Implementadas.Contains(I.Id)) continue;
		I.Rotulo = C->GetStringField(TEXT("rotulo"));
		I.Grupo = C->GetStringField(TEXT("grupo"));
		I.Tipo = C->GetStringField(TEXT("tipo"));
		// Opções: as do contrato (ou as do Unreal em opcoes_por_engine), sem as que opcoes_tem tira do Unreal.
		const TSharedPtr<FJsonObject>* OpcoesJson = nullptr;
		const TSharedPtr<FJsonObject>* PorEngine = nullptr;
		if (!C->TryGetObjectField(TEXT("opcoes"), OpcoesJson) && C->TryGetObjectField(TEXT("opcoes_por_engine"), PorEngine))
		{
			(*PorEngine)->TryGetObjectField(TEXT("unreal"), OpcoesJson);
		}
		const TSharedPtr<FJsonObject>* OpcoesTem = nullptr;
		C->TryGetObjectField(TEXT("opcoes_tem"), OpcoesTem);
		if (OpcoesJson)
		{
			for (const auto& Par : (*OpcoesJson)->Values)
			{
				const FString Opcao(*Par.Key);
				const TSharedPtr<FJsonObject>* QuemTem = nullptr;
				bool bOpcao = true;
				if (OpcoesTem && (*OpcoesTem)->TryGetObjectField(Opcao, QuemTem)) (*QuemTem)->TryGetBoolField(TEXT("unreal"), bOpcao);
				if (bOpcao) I.Opcoes.Emplace(Opcao, Par.Value->AsString());
			}
		}
		// Padrão de liga e escolha declarado no contrato (as de valor leem o seu em Padrao).
		const TSharedPtr<FJsonValue> PadraoJson = C->TryGetField(TEXT("padrao"));
		if (PadraoJson.IsValid() && PadraoJson->Type == EJson::Boolean) PadraoTexto.Add(I.Id, PadraoJson->AsBool() ? TEXT("1") : TEXT("0"));
		else if (PadraoJson.IsValid() && PadraoJson->Type == EJson::String) PadraoTexto.Add(I.Id, PadraoJson->AsString());
		const TSharedPtr<FJsonObject>* Faixa = nullptr;
		if (C->TryGetObjectField(TEXT("faixa"), Faixa))
		{
			I.Min = (*Faixa)->GetNumberField(TEXT("min"));
			I.Max = (*Faixa)->GetNumberField(TEXT("max"));
			I.Passo = (*Faixa)->GetNumberField(TEXT("passo"));
		}
		ItensLidos.Add(MoveTemp(I));
	}

	// Ponto de partida: o preset inicial do desktop (Alta); depois o que o mantenedor deixou gravado.
	FString Inicial = TEXT("alta");
	const TSharedPtr<FJsonObject>* PresetInicial = nullptr;
	if (Painel->TryGetObjectField(TEXT("preset_inicial"), PresetInicial)) (*PresetInicial)->TryGetStringField(TEXT("desktop"), Inicial);
	PresetSemGravar(Inicial);
	FString Texto;
	TSharedPtr<FJsonObject> Gravado;
	if (FFileHelper::LoadFileToString(Texto, *ArquivoSalvo()) && FJsonSerializer::Deserialize(TJsonReaderFactory<>::Create(Texto), Gravado) && Gravado.IsValid())
	{
		for (const auto& Par : Gravado->Values) Valores.Add(FString(*Par.Key), Par.Value->AsString());
	}
}

TArray<TPair<FString, FString>> FE11Config::Presets() const
{
	TArray<TPair<FString, FString>> Lista;
	for (const auto& Par : Contrato->GetObjectField(TEXT("presets"))->Values)
	{
		Lista.Emplace(FString(*Par.Key), Par.Value->AsObject()->GetStringField(TEXT("rotulo")));
	}
	return Lista;
}

void FE11Config::PresetSemGravar(const FString& Id)
{
	const TSharedPtr<FJsonObject>* Presets = nullptr;
	const TSharedPtr<FJsonObject>* Este = nullptr;
	if (!Contrato->TryGetObjectField(TEXT("presets"), Presets) || !(*Presets)->TryGetObjectField(Id, Este)) return;
	const TSharedPtr<FJsonObject> Preset = (*Este)->GetObjectField(TEXT("valores"));
	for (const FE11Item& I : ItensLidos)
	{
		// Tudo volta ao padrão primeiro (as de valor nos dois temas); depois entra o que o preset fixa.
		Valores.Remove(I.Id);
		Valores.Remove(TEXT("escuro/") + I.Id);
		Valores.Remove(TEXT("claro/") + I.Id);
		// Pelo tipo do campo: no 5.9 TryGetBoolField aceita texto ("ciano" vira false).
		const TSharedPtr<FJsonValue> V = Preset->TryGetField(I.Id);
		if (!V.IsValid()) continue;
		if (V->Type == EJson::Boolean) Valores.Add(I.Id, V->AsBool() ? TEXT("1") : TEXT("0"));
		// "melhor" (aa da Alta): o aa_melhor.unreal do contrato (TAA, decidido no Portão 1 desta tarefa).
		else if (V->Type == EJson::String && V->AsString() == TEXT("melhor"))
		{
			FString Melhor = TEXT("taa");
			const TSharedPtr<FJsonObject>* AaMelhor = nullptr;
			if (Contrato->TryGetObjectField(TEXT("aa_melhor"), AaMelhor)) (*AaMelhor)->TryGetStringField(TEXT("unreal"), Melhor);
			Valores.Add(I.Id, Melhor);
		}
		// "padrao": o padrão do item. Filtro de sombras: a primeira opção do Unreal (Suave); escalabilidade: o
		// padrao do contrato (Épico).
		else if (V->Type == EJson::String && V->AsString() == TEXT("padrao")) continue;
		else if (I.Tipo == TEXT("valor"))
		{
			const FString Numero = V->Type == EJson::Number ? FString::SanitizeFloat(V->AsNumber()) : V->AsString();
			Valores.Add(TEXT("escuro/") + I.Id, Numero);
			Valores.Add(TEXT("claro/") + I.Id, Numero);
		}
		else Valores.Add(I.Id, V->Type == EJson::Number ? FString::SanitizeFloat(V->AsNumber()) : V->AsString());
	}
	Valores.Add(TEXT("_preset"), Id);
	Valores.Add(TEXT("_personalizado"), TEXT("0"));
}

void FE11Config::AplicarPreset(const FString& Id)
{
	PresetSemGravar(Id);
	Salvar();
}

FString FE11Config::RotuloPreset() const
{
	FString Rotulo = PresetOrigem();
	for (const auto& P : Presets()) if (P.Key == Rotulo) Rotulo = P.Value;
	Rotulo = FText::FromString(Rotulo).ToUpper().ToString();
	return Personalizado() ? TEXT("PERSONALIZ. (") + Rotulo + TEXT(")") : Rotulo;
}

TSharedPtr<FJsonValue> FE11Config::ValorJson(const FString& Id) const
{
	const FE11Item* I = Item(Id);
	if (!I) return MakeShared<FJsonValueNull>();
	if (I->Tipo == TEXT("liga")) return MakeShared<FJsonValueBoolean>(Liga(Id));
	if (I->Tipo == TEXT("valor")) return MakeShared<FJsonValueNumber>(Valor(Id));
	return MakeShared<FJsonValueString>(Escolha(Id));
}

const FE11Item* FE11Config::Item(const FString& Id) const
{
	return ItensLidos.FindByPredicate([&Id](const FE11Item& I) { return I.Id == Id; });
}

FString FE11Config::Chave(const FString& Id) const
{
	const FE11Item* I = Item(Id);
	return I && I->Tipo == TEXT("valor") ? Tema() + TEXT("/") + Id : Id;
}

double FE11Config::Padrao(const FE11Item& I, const FString& Tema) const
{
	if (const double* Fixo = PadraoFixo.Find(I.Id)) return *Fixo;
	double P = 1.0;
	for (const TSharedPtr<FJsonValue>& V : Contrato->GetArrayField(TEXT("configuracoes")))
	{
		const TSharedPtr<FJsonObject> C = V->AsObject();
		if (C->GetStringField(TEXT("id")) != I.Id) continue;
		const TSharedPtr<FJsonObject>* PorTema = nullptr;
		if (C->TryGetObjectField(TEXT("padrao_por_tema"), PorTema)) (*PorTema)->TryGetNumberField(Tema, P);
		else C->TryGetNumberField(TEXT("padrao"), P);
		break;
	}
	// Ajuste fino do Unreal sobre o padrão comum (calibracao.unreal.<tema>.ajuste). Exposição: −1,5 EV no claro,
	// e a final fica em −1,0 EV nos dois temas, a da imagem aprovada em 19/12/2026 (no claro, com o piso escuro e
	// polido do Bevy, o reflexo do softbox não estoura: 0,3% de branco estourado, contra 12,5%).
	double Ajuste = 0.0;
	const TSharedPtr<FJsonObject> Cal = Calibracao(Tema);
	const TSharedPtr<FJsonObject>* AjusteJson = nullptr;
	if (Cal.IsValid() && Cal->TryGetObjectField(TEXT("ajuste"), AjusteJson)) (*AjusteJson)->TryGetNumberField(I.Id, Ajuste);
	return P + Ajuste;
}

TSharedPtr<FJsonObject> FE11Config::Calibracao(const FString& Tema) const
{
	const TSharedPtr<FJsonObject>* Todas = nullptr;
	const TSharedPtr<FJsonObject>* Unreal = nullptr;
	const TSharedPtr<FJsonObject>* DoTema = nullptr;
	if (Contrato.IsValid() && Contrato->TryGetObjectField(TEXT("calibracao"), Todas)
		&& (*Todas)->TryGetObjectField(TEXT("unreal"), Unreal) && (*Unreal)->TryGetObjectField(Tema, DoTema))
	{
		return *DoTema;
	}
	return nullptr;
}

bool FE11Config::Liga(const FString& Id) const
{
	const FString* V = Valores.Find(Id);
	if (!V) V = PadraoTexto.Find(Id);
	return V && *V == TEXT("1");
}

FString FE11Config::Escolha(const FString& Id) const
{
	const FE11Item* I = Item(Id);
	const FString* V = Valores.Find(Id);
	// Valor gravado ou do preset que esta engine não tem: a primeira opção dela.
	auto Tem = [I](const FString* X) { return X && (!I || I->Opcoes.ContainsByPredicate([X](const TPair<FString, FString>& O) { return O.Key == *X; })); };
	if (Tem(V)) return *V;
	if (Tem(PadraoTexto.Find(Id))) return PadraoTexto[Id];
	return I && I->Opcoes.Num() ? I->Opcoes[0].Key : FString();
}

double FE11Config::Valor(const FString& Id) const
{
	if (const FString* V = Valores.Find(Chave(Id))) return FCString::Atod(**V);
	const FE11Item* I = Item(Id);
	return I ? Padrao(*I, Tema()) : 1.0;
}

void FE11Config::Alternar(const FString& Id)
{
	Valores.Add(Id, Liga(Id) ? TEXT("0") : TEXT("1"));
	MarcarPersonalizado();
	Salvar();
}

void FE11Config::Ciclar(const FString& Id, int32 Passo)
{
	const FE11Item* I = Item(Id);
	if (!I || I->Opcoes.Num() == 0) return;
	const FString Atual = Escolha(Id);
	const int32 Indice = I->Opcoes.IndexOfByPredicate([&Atual](const TPair<FString, FString>& O) { return O.Key == Atual; });
	Valores.Add(Id, I->Opcoes[(FMath::Max(Indice, 0) + Passo + I->Opcoes.Num()) % I->Opcoes.Num()].Key);
	MarcarPersonalizado();
	Salvar();
}

void FE11Config::Somar(const FString& Id, int32 Passos)
{
	const FE11Item* I = Item(Id);
	if (!I) return;
	const double Novo = FMath::Clamp(FMath::RoundToDouble((Valor(Id) + Passos * I->Passo) / I->Passo) * I->Passo, I->Min, I->Max);
	Valores.Add(Chave(Id), FString::SanitizeFloat(Novo));
	MarcarPersonalizado();
	Salvar();
}

void FE11Config::Salvar() const
{
	TSharedRef<FJsonObject> O = MakeShared<FJsonObject>();
	for (const auto& Par : Valores) O->SetStringField(Par.Key, Par.Value);
	FString Texto;
	FJsonSerializer::Serialize(O, TJsonWriterFactory<>::Create(&Texto));
	FFileHelper::SaveStringToFile(Texto, *ArquivoSalvo());
}

void SE11Painel::Construct(const FArguments& Args, TFunction<void(const FString&)> InAoMudar)
{
	Config = Args._Config;
	AoMudar = MoveTemp(InAoMudar);

	TSharedRef<SVerticalBox> Lista = SNew(SVerticalBox)
		+ SVerticalBox::Slot().AutoHeight().Padding(0, 0, 0, 8)
		[
			SNew(STextBlock).Text(FText::FromString(TEXT("GRÁFICOS · UNREAL 5.9    [G]"))).Font(Fonte(13, true)).ColorAndOpacity(FLinearColor::White)
		];
	{
		// Preset em uso e os três botões (teclas 1, 2 e 3), como o painel do Bevy.
		FE11Config* C = Config;
		Lista->AddSlot().AutoHeight().Padding(0, 2)
		[
			SNew(SHorizontalBox)
			+ SHorizontalBox::Slot().FillWidth(1.f).VAlign(VAlign_Center)
			[
				SNew(STextBlock).Text(FText::FromString(TEXT("Preset"))).Font(Fonte(11)).ColorAndOpacity(FLinearColor(0.85f, 0.88f, 0.95f))
			]
			+ SHorizontalBox::Slot().AutoWidth()
			[
				SNew(SBox).WidthOverride(190.f).HAlign(HAlign_Right)
				[
					SNew(STextBlock).Font(Fonte(11, true)).ColorAndOpacity(Laranja)
					.Text(TAttribute<FText>::CreateLambda([C] { return FText::FromString(C->RotuloPreset()); }))
				]
			]
		];
		TSharedRef<SHorizontalBox> Botoes = SNew(SHorizontalBox);
		int32 Tecla = 1;
		for (const auto& P : Config->Presets())
		{
			const FString Id = P.Key;
			Botoes->AddSlot().FillWidth(1.f).Padding(2, 0)
			[
				SNew(SButton).IsFocusable(false).HAlign(HAlign_Center)
				.ButtonColorAndOpacity(TAttribute<FSlateColor>::CreateLambda([C, Id]
				{
					return FSlateColor(C->PresetOrigem() == Id && !C->Personalizado() ? Laranja : Apagado);
				}))
				.OnClicked(FOnClicked::CreateLambda([this, C, Id] { C->AplicarPreset(Id); Mudou(TEXT("_preset")); return FReply::Handled(); }))
				[
					SNew(STextBlock).Text(FText::FromString(FString::Printf(TEXT("%s [%d]"), *P.Value, Tecla++)))
					.Font(Fonte(10, true)).ColorAndOpacity(FLinearColor::White)
				]
			];
		}
		Lista->AddSlot().AutoHeight().Padding(0, 4, 0, 2)[Botoes];
	}
	for (const TPair<FString, FString>& Grupo : Config->Grupos())
	{
		bool bTem = false;
		for (const FE11Item& I : Config->Itens()) bTem |= I.Grupo == Grupo.Key;
		if (!bTem) continue;
		Lista->AddSlot().AutoHeight().Padding(0, 8, 0, 4)
		[
			SNew(STextBlock).Text(FText::FromString(Grupo.Value)).Font(Fonte(11, true)).ColorAndOpacity(Laranja)
		];
		for (const FE11Item& I : Config->Itens())
		{
			if (I.Grupo != Grupo.Key) continue;
			Lista->AddSlot().AutoHeight().Padding(0, 2)
			[
				SNew(SHorizontalBox)
				+ SHorizontalBox::Slot().FillWidth(1.f).VAlign(VAlign_Center)
				[
					SNew(STextBlock).Text(FText::FromString(I.Rotulo)).Font(Fonte(11)).ColorAndOpacity(FLinearColor(0.85f, 0.88f, 0.95f))
				]
				+ SHorizontalBox::Slot().AutoWidth()
				[
					SNew(SBox).WidthOverride(150.f)[Controle(I)]
				]
			];
		}
	}

	ChildSlot
	[
		SNew(SBox).WidthOverride(380.f).MaxDesiredHeight(860.f)
		[
			SNew(SBorder)
			.BorderImage(FCoreStyle::Get().GetBrush("WhiteBrush"))
			.BorderBackgroundColor(FLinearColor(0.012f, 0.018f, 0.04f, 0.86f))
			.Padding(14.f)
			[
				SNew(SScrollBox) + SScrollBox::Slot()[Lista]
			]
		]
	];
}

TSharedRef<SWidget> SE11Painel::Controle(const FE11Item& Item)
{
	const FString Id = Item.Id;
	FE11Config* C = Config;
	auto Botao = [](TAttribute<FText> Texto, TAttribute<FSlateColor> Cor, FOnClicked AoClicar)
	{
		// Sem foco: o Espaço e as outras teclas continuam indo para o jogo.
		return SNew(SButton).IsFocusable(false).HAlign(HAlign_Center).ButtonColorAndOpacity(Cor).OnClicked(AoClicar)
			[SNew(STextBlock).Text(Texto).Font(Fonte(10, true)).ColorAndOpacity(FLinearColor::White)];
	};

	if (Item.Tipo == TEXT("liga"))
	{
		return Botao(
			TAttribute<FText>::CreateLambda([C, Id] { return FText::FromString(C->Liga(Id) ? TEXT("ON") : TEXT("OFF")); }),
			TAttribute<FSlateColor>::CreateLambda([C, Id] { return FSlateColor(C->Liga(Id) ? Laranja : Apagado); }),
			FOnClicked::CreateLambda([this, C, Id] { C->Alternar(Id); Mudou(Id); return FReply::Handled(); }));
	}
	if (Item.Tipo == TEXT("escolha"))
	{
		return Botao(
			TAttribute<FText>::CreateLambda([C, Id]
			{
				const FE11Item* I = C->Item(Id);
				const FString Atual = C->Escolha(Id);
				const TPair<FString, FString>* O = I ? I->Opcoes.FindByPredicate([&Atual](const TPair<FString, FString>& P) { return P.Key == Atual; }) : nullptr;
				return FText::FromString(O ? O->Value : Atual);
			}),
			FSlateColor(FLinearColor(0.10f, 0.38f, 0.85f)),
			FOnClicked::CreateLambda([this, C, Id] { C->Ciclar(Id, 1); Mudou(Id); return FReply::Handled(); }));
	}
	return SNew(SHorizontalBox)
		+ SHorizontalBox::Slot().AutoWidth()
		[
			Botao(FText::FromString(TEXT("−")), FSlateColor(Apagado),
				FOnClicked::CreateLambda([this, C, Id] { C->Somar(Id, -1); Mudou(Id); return FReply::Handled(); }))
		]
		+ SHorizontalBox::Slot().FillWidth(1.f).HAlign(HAlign_Center).VAlign(VAlign_Center)
		[
			SNew(STextBlock).Font(Fonte(11, true)).ColorAndOpacity(FLinearColor::White)
			.Text(TAttribute<FText>::CreateLambda([C, Id] { return FText::FromString(FString::Printf(TEXT("%.2f"), C->Valor(Id))); }))
		]
		+ SHorizontalBox::Slot().AutoWidth()
		[
			Botao(FText::FromString(TEXT("+")), FSlateColor(Apagado),
				FOnClicked::CreateLambda([this, C, Id] { C->Somar(Id, 1); Mudou(Id); return FReply::Handled(); }))
		];
}

void SE11Painel::Mudou(const FString& Id)
{
	if (AoMudar) AoMudar(Id);
}
