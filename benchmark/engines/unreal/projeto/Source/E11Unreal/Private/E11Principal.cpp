#include "E11Principal.h"

#include "Camera/CameraComponent.h"
#include "Components/ExponentialHeightFogComponent.h"
#include "Components/DirectionalLightComponent.h"
#include "Components/InstancedStaticMeshComponent.h"
#include "Components/PointLightComponent.h"
#include "Components/PostProcessComponent.h"
#include "Components/RectLightComponent.h"
#include "Components/SkyLightComponent.h"
#include "Components/SpotLightComponent.h"
#include "Components/StaticMeshComponent.h"
#include "Engine/StaticMesh.h"
#include "Engine/TextureCube.h"
#include "FisicaNativa.h"
#include "GameFramework/PlayerController.h"
#include "HAL/IConsoleManager.h"
#include "Kismet/GameplayStatics.h"
#include "Materials/MaterialInstanceDynamic.h"
#include "Materials/MaterialInterface.h"
#include "Misc/CommandLine.h"
#include "Misc/Parse.h"
#include "DynamicRHI.h"
#include "Engine/Engine.h"
#include "Engine/GameViewportClient.h"
#include "UnrealClient.h"
#include "Widgets/Layout/SBox.h"
#include "E11Medida.h"
#include "GenericPlatform/GenericApplication.h"
#include "HAL/PlatformMisc.h"
#include "HAL/PlatformProcess.h"
#include "Misc/App.h"
#include "Misc/DateTime.h"
#include "Misc/EngineVersion.h"
#include "Misc/FileHelper.h"
#include "Misc/Paths.h"
#include "RenderTimer.h"
#include "RHIStats.h"
#include "Serialization/JsonSerializer.h"
#include "Widgets/Input/SButton.h"
#include "Widgets/Layout/SBorder.h"
#include "Widgets/SBoxPanel.h"
#include "Widgets/Text/STextBlock.h"

DEFINE_LOG_CATEGORY_STATIC(LogE11, Log, All);

namespace
{
	constexpr int32 MaxGlobos = 7;

	const TCHAR* NosAnimados[] = {
		TEXT("roda_de_pas"), TEXT("agitador"), TEXT("catraca_rotativa"), TEXT("pino_trava"),
		TEXT("pistao_catraca_corpo"), TEXT("pistao_catraca_haste"), TEXT("pistao_catraca_mola"),
	};

	TSharedPtr<FJsonObject> ConstantesPeca(const TSharedPtr<FJsonObject>& Cena, const FString& No)
	{
		const TSharedPtr<FJsonObject>* Animacao = nullptr;
		const TArray<TSharedPtr<FJsonValue>>* Pecas = nullptr;
		if (!Cena.IsValid() || !Cena->TryGetObjectField(TEXT("animacao"), Animacao) ||
			!(*Animacao)->TryGetArrayField(TEXT("pecas"), Pecas))
		{
			return nullptr;
		}
		for (const TSharedPtr<FJsonValue>& V : *Pecas)
		{
			const TSharedPtr<FJsonObject> P = V->AsObject();
			const TSharedPtr<FJsonValue> Campo = P->TryGetField(TEXT("no"));
			bool bCasa = false;
			if (Campo.IsValid() && Campo->Type == EJson::Array)
			{
				for (const TSharedPtr<FJsonValue>& Item : Campo->AsArray()) bCasa |= Item->AsString() == No;
			}
			else if (Campo.IsValid())
			{
				bCasa = Campo->AsString() == No;
			}
			if (bCasa)
			{
				const TSharedPtr<FJsonObject>* C = nullptr;
				return P->TryGetObjectField(TEXT("constantes"), C) ? *C : nullptr;
			}
		}
		return nullptr;
	}

	/** Menor rotação que leva De em Para (vetores unitários), em eixos do glTF. */
	FQuat Arco(const FVector& De, const FVector& Para)
	{
		const double C = FVector::DotProduct(De, Para);
		if (C < -0.999999)
		{
			const FVector Eixo = FVector::CrossProduct(De, FMath::Abs(De.X) < 0.9 ? FVector::XAxisVector : FVector::YAxisVector).GetSafeNormal();
			return FQuat(Eixo.X, Eixo.Y, Eixo.Z, 0.0);
		}
		const FVector V = FVector::CrossProduct(De, Para);
		return FQuat(V.X, V.Y, V.Z, 1.0 + C).GetNormalized();
	}

	void Cvar(const TCHAR* Nome, int32 Valor)
	{
		if (IConsoleVariable* C = IConsoleManager::Get().FindConsoleVariable(Nome))
		{
			C->Set(Valor, ECVF_SetByCode);
		}
	}

	void Cvar(const TCHAR* Nome, float Valor)
	{
		if (IConsoleVariable* C = IConsoleManager::Get().FindConsoleVariable(Nome))
		{
			C->Set(Valor, ECVF_SetByCode);
		}
	}
}

AE11Principal::AE11Principal()
{
	PrimaryActorTick.bCanEverTick = true;
	PrimaryActorTick.TickGroup = TG_PrePhysics;
	Raiz = CreateDefaultSubobject<USceneComponent>(TEXT("Raiz"));
	RootComponent = Raiz;
	Camera = CreateDefaultSubobject<UCameraComponent>(TEXT("Camera"));
	Camera->SetupAttachment(Raiz);
	Camera->bConstrainAspectRatio = false;
	PosProcesso = CreateDefaultSubobject<UPostProcessComponent>(TEXT("PosProcesso"));
	PosProcesso->SetupAttachment(Raiz);
	PosProcesso->bUnbound = true;
}

void AE11Principal::BeginPlay()
{
	Super::BeginPlay();

	Marcar(TEXT("engine_pronta"));
	Cena = E11::LerJson(TEXT("cena.json"));
	PainelJson = E11::LerJson(TEXT("painel.json"));
	GloboCfg = E11::LerJson(TEXT("globo_stresa.json"));
	Bola = E11::LerJson(TEXT("bola/bola.json"));
	NosGlobo = E11::LerNos(TEXT("globo_nos.json"));
	MalhasGlobo = E11::LerJson(TEXT("globo_malhas.json"));
	const TSharedPtr<FJsonObject>* Exposicao = nullptr;
	if (Cena.IsValid() && Cena->TryGetObjectField(TEXT("exposicao"), Exposicao))
	{
		FatorExposicao = E11::Num(*Exposicao, TEXT("fator_linear"), FatorExposicao);
	}

	const TCHAR* Linha = FCommandLine::Get();
	FParse::Value(Linha, TEXT("globos="), NGlobos);
	NGlobos = FMath::Clamp(NGlobos, 1, MaxGlobos);
	FParse::Value(Linha, TEXT("captura="), CapturaArquivo);
	FParse::Value(Linha, TEXT("captura_em="), CapturaEmS);
	FParse::Value(Linha, TEXT("emissivo="), GanhoEmissivo);
	FString CameraInicial = TEXT("geral_3_4");
	FParse::Value(Linha, TEXT("camera="), CameraInicial);

	// Estúdio na origem, sem transformação (cena.json: modelos.posicao).
	Estudio = NewObject<USceneComponent>(this, TEXT("Estudio"));
	Estudio->SetupAttachment(Raiz);
	Estudio->RegisterComponent();
	MontarHierarquia(E11::LerNos(TEXT("estudio_nos.json")), E11::LerJson(TEXT("estudio_malhas.json")), Estudio, nullptr, nullptr);

	MontarLuzes();
	MontarPosProcesso();
	MontarBolas();
	Marcar(TEXT("modelos_carregados"));
	SincronizarGlobos(NGlobos);
	Marcar(TEXT("fisica_pronta"));
	DefinirCamera(CameraInicial);
	if (FParse::Param(Linha, TEXT("iniciar")) || CapturaEmS > 0.0) Iniciar();

	// Painel [G]: as chaves que esta engine já liga, na ordem do contrato. -tema=claro|escuro e -feixes para as
	// capturas (não gravam); -painel abre o painel na largada.
	// Tudo o que o Unreal tem de vídeo entra no painel (decisão de 19/12/2026); o que não é comum aos presets
	// entra desligado. Fora: tvs_mesa e camera_mesa (onda 3), deband (fica no padrão da engine) e o que não tem
	// equivalente no 5.9 (sdfgi, ssil, gi_surface_cache, nitidez_cas e brilho do contrato, que aqui têm chave
	// própria: Nitidez e Ganho). Opções conferidas: tonemapping só Filmic e ACES (Scene.h, ETonemappingMethod); MSAA
	// só no renderizador forward, e o projeto é diferido; SMAA não existe.
	Config.Carregar(PainelJson, {
		TEXT("estudio"), TEXT("vsync"), TEXT("tema"), TEXT("luz_area"), TEXT("area_forca"), TEXT("holofotes_forca"),
		TEXT("feixes_volumetricos"), TEXT("sombras"), TEXT("filtro_sombras"), TEXT("sombras_contato"), TEXT("neon"),
		TEXT("neon_forca"), TEXT("cor_led_principal"), TEXT("cor_led_secundaria"), TEXT("ibl"), TEXT("ibl_forca"),
		TEXT("rugosidade_piso"), TEXT("ssr"), TEXT("ssao"), TEXT("aa"), TEXT("tonemapping"), TEXT("bloom"),
		TEXT("bloom_forca"), TEXT("dof"), TEXT("motion_blur"), TEXT("vinheta"), TEXT("aberracao"), TEXT("exposicao"),
		TEXT("saturacao"), TEXT("contraste"), TEXT("escala"), TEXT("escalonador"), TEXT("ssr_alta_qualidade"),
		TEXT("lens_flare"), TEXT("film_grain") },
		{ { TEXT("aa"), { TEXT("off"), TEXT("fxaa"), TEXT("taa") } },
		  { TEXT("tonemapping"), { TEXT("aces"), TEXT("filmic") } } });
	// Filtro das sombras no Unreal: raios do SMRT nas sombras virtuais e r.ShadowQuality nos mapas de sombra.
	Config.DefinirOpcoes(TEXT("filtro_sombras"), {
		{ TEXT("suave"), TEXT("Suave") }, { TEXT("medio"), TEXT("Médio") }, { TEXT("duro"), TEXT("Duro") } });
	{
		auto Liga = [this](const TCHAR* Id, const TCHAR* Rotulo, const TCHAR* Grupo)
		{
			FE11Item I; I.Id = Id; I.Rotulo = Rotulo; I.Grupo = Grupo; I.Tipo = TEXT("liga");
			Config.AdicionarExclusiva(I, TEXT("0"));
		};
		auto Valor = [this](const TCHAR* Id, const TCHAR* Rotulo, double Min, double Max, double Passo, double Padrao)
		{
			FE11Item I; I.Id = Id; I.Rotulo = Rotulo; I.Grupo = TEXT("exclusivo"); I.Tipo = TEXT("valor");
			I.Min = Min; I.Max = Max; I.Passo = Passo;
			Config.AdicionarExclusiva(I, FString::SanitizeFloat(Padrao));
		};
		auto Escolha = [this](const TCHAR* Id, const TCHAR* Rotulo, const TCHAR* Grupo,
			const TArray<TPair<FString, FString>>& Opcoes, const TCHAR* Padrao)
		{
			FE11Item I; I.Id = Id; I.Rotulo = Rotulo; I.Grupo = Grupo; I.Tipo = TEXT("escolha"); I.Opcoes = Opcoes;
			Config.AdicionarExclusiva(I, Padrao);
		};
		Liga(TEXT("sombras_virtuais"), TEXT("Sombras Virtuais"), TEXT("exclusivo"));
		Liga(TEXT("ssgi"), TEXT("GI em Tela (SSGI)"), TEXT("exclusivo"));
		Liga(TEXT("bloom_convolucao"), TEXT("Bloom Convolução"), TEXT("exclusivo"));
		Liga(TEXT("exposicao_local"), TEXT("Exposição Local"), TEXT("exclusivo"));
		Liga(TEXT("exposicao_auto"), TEXT("Exposição Auto"), TEXT("exclusivo"));
		Valor(TEXT("nitidez"), TEXT("Nitidez"), 0.0, 2.0, 0.1, 0.0);
		Valor(TEXT("ganho"), TEXT("Ganho de Cor"), 0.5, 1.5, 0.02, 1.0);
		Valor(TEXT("gama"), TEXT("Gama"), 0.5, 1.5, 0.02, 1.0);
		Valor(TEXT("temperatura"), TEXT("Temperatura (K)"), 3000.0, 10000.0, 100.0, 6500.0);
		Escolha(TEXT("limite_fps"), TEXT("Limite FPS"), TEXT("exclusivo"),
			{ { TEXT("0"), TEXT("Sem") }, { TEXT("30"), TEXT("30") }, { TEXT("60"), TEXT("60") }, { TEXT("120"), TEXT("120") } }, TEXT("0"));
		// Grupos de escalabilidade do Unreal (o menu de vídeo dele). Épico é o que o projeto usa hoje.
		Config.AdicionarGrupo(TEXT("qualidade"), TEXT("QUALIDADE (ESCALABILIDADE)"));
		const TArray<TPair<FString, FString>> Niveis = { { TEXT("0"), TEXT("Baixo") }, { TEXT("1"), TEXT("Médio") },
			{ TEXT("2"), TEXT("Alto") }, { TEXT("3"), TEXT("Épico") }, { TEXT("4"), TEXT("Cinemático") } };
		Escolha(TEXT("q_distancia"), TEXT("Distância de Visão"), TEXT("qualidade"), Niveis, TEXT("3"));
		Escolha(TEXT("q_aa"), TEXT("Anti-aliasing"), TEXT("qualidade"), Niveis, TEXT("3"));
		Escolha(TEXT("q_sombras"), TEXT("Sombras"), TEXT("qualidade"), Niveis, TEXT("3"));
		Escolha(TEXT("q_gi"), TEXT("Iluminação Global"), TEXT("qualidade"), Niveis, TEXT("3"));
		Escolha(TEXT("q_reflexos"), TEXT("Reflexos"), TEXT("qualidade"), Niveis, TEXT("3"));
		Escolha(TEXT("q_pos"), TEXT("Pós-processamento"), TEXT("qualidade"), Niveis, TEXT("3"));
		Escolha(TEXT("q_texturas"), TEXT("Texturas"), TEXT("qualidade"), Niveis, TEXT("3"));
		Escolha(TEXT("q_efeitos"), TEXT("Efeitos"), TEXT("qualidade"), Niveis, TEXT("3"));
		Escolha(TEXT("q_sombreamento"), TEXT("Sombreamento"), TEXT("qualidade"), Niveis, TEXT("3"));
	}
	// Rugosidade do piso: o padrão é a do piso escuro do Bevy (tema.materiais.piso) nos dois temas.
	for (const auto& Par : MateriaisFisicos)
	{
		float Rugosidade = 0.f;
		if (Par.Key.EndsWith(TEXT("|piso")) && Par.Value->GetScalarParameterValue(FHashedMaterialParameterInfo(TEXT("RoughnessFactor")), Rugosidade))
		{
			Config.FixarPadrao(TEXT("rugosidade_piso"), Rugosidade);
			break;
		}
	}
	// -preset=minima|media|alta: aplica sem gravar (capturas e diagnóstico).
	FString PresetArg;
	if (FParse::Value(Linha, TEXT("preset="), PresetArg)) Config.PresetSemGravar(PresetArg);
	FString TemaArg;
	if (FParse::Value(Linha, TEXT("tema="), TemaArg)) Config.Definir(TEXT("tema"), TemaArg);
	if (FParse::Param(Linha, TEXT("feixes"))) Config.Definir(TEXT("feixes_volumetricos"), TEXT("1"));
	// -cfg=id:valor,id:valor: qualquer chave do painel, sem gravar (diagnóstico; os valores são do tema escolhido).
	FString CfgArg;
	if (FParse::Value(Linha, TEXT("cfg="), CfgArg, false))
	{
		TArray<FString> Pares;
		CfgArg.ParseIntoArray(Pares, TEXT(","));
		for (const FString& Par : Pares)
		{
			FString Id, Valor;
			if (Par.Split(TEXT(":"), &Id, &Valor)) Config.Definir(Id, Valor);
		}
	}
	AplicarConfig();
	MontarPainel();
	MostrarPainel(FParse::Param(Linha, TEXT("painel")));

	// Medida: o roteiro do contrato (painel.json -> medida).
	const TSharedPtr<FJsonObject>* MedidaJson = nullptr;
	if (PainelJson.IsValid() && PainelJson->TryGetObjectField(TEXT("medida"), MedidaJson))
	{
		RoteiroS = E11::Num(*MedidaJson, TEXT("roteiro_s"), RoteiroS);
		TrocaCameraS = E11::Num(*MedidaJson, TEXT("troca_de_camera_s"), TrocaCameraS);
		const TArray<TSharedPtr<FJsonValue>>* Cams = nullptr;
		if ((*MedidaJson)->TryGetArrayField(TEXT("cameras"), Cams)) for (const auto& C : *Cams) RoteiroCameras.Add(C->AsString());
	}
	if (RoteiroCameras.Num() == 0) RoteiroCameras.Add(TEXT("geral_3_4"));
	MontarHudMedida();
	// -medir começa depois de 120 quadros (Tick): logo na abertura o desenho ainda carrega e os tempos de CPU
	// do quadro trazem segundos de carga (medido: 2,2 s de pico com quadros de 35 ms).
	bMedirESair = FParse::Param(Linha, TEXT("medir"));

	if (APlayerController* PC = UGameplayStatics::GetPlayerController(this, 0))
	{
		PC->SetViewTarget(this);
	}
	UE_LOG(LogE11, Display, TEXT("E11: cena pronta, %d globo(s), RHI %s, tema %s, bias %.3f EV, emissivo x%.2f, %d materiais"), NGlobos,
		GDynamicRHI ? GDynamicRHI->GetName() : TEXT("?"), *Config.Tema(), PosProcesso->Settings.AutoExposureBias, GanhoEmissivo,
		MateriaisFisicos.Num());
}

void AE11Principal::EndPlay(const EEndPlayReason::Type Motivo)
{
	if (PainelHost.IsValid() && GEngine && GEngine->GameViewport)
	{
		GEngine->GameViewport->RemoveViewportWidgetContent(PainelHost.ToSharedRef());
	}
	if (HudMedida.IsValid() && GEngine && GEngine->GameViewport)
	{
		GEngine->GameViewport->RemoveViewportWidgetContent(HudMedida.ToSharedRef());
	}
	nn_encerrar_todos();
	Super::EndPlay(Motivo);
}

void AE11Principal::MontarHierarquia(const TArray<E11::FNoGltf>& Nos, const TSharedPtr<FJsonObject>& Malhas,
	USceneComponent* Pai, TMap<FString, USceneComponent*>* Saida, TMap<FString, E11::FNoGltf>* Originais)
{
	TMap<FString, USceneComponent*> PorNome;
	// Os nós vêm na ordem do glTF; um filho pode vir antes do pai, então primeiro cria todos e depois anexa.
	for (const E11::FNoGltf& N : Nos)
	{
		USceneComponent* C = nullptr;
		FString CaminhoMalha;
		if (!N.Malha.IsEmpty() && Malhas.IsValid() && Malhas->TryGetStringField(N.Malha, CaminhoMalha))
		{
			UStaticMeshComponent* M = NewObject<UStaticMeshComponent>(this);
			M->SetStaticMesh(LoadObject<UStaticMesh>(nullptr, *CaminhoMalha));
			M->SetMobility(EComponentMobility::Movable);
			M->SetCollisionEnabled(ECollisionEnabled::NoCollision);
			const FString Papel = PapelDaMalha(N.Nome, N.Pai);
			for (int32 I = 0; I < M->GetNumMaterials(); ++I)
			{
				M->SetMaterial(I, MaterialFisico(M->GetMaterial(I), Papel));
			}
			C = M;
		}
		else
		{
			C = NewObject<USceneComponent>(this);
		}
		C->SetMobility(EComponentMobility::Movable);
		PorNome.Add(N.Nome, C);
	}
	for (const E11::FNoGltf& N : Nos)
	{
		USceneComponent* C = PorNome[N.Nome];
		USceneComponent* const* P = N.Pai.IsEmpty() ? nullptr : PorNome.Find(N.Pai);
		C->SetupAttachment(P ? *P : Pai);
		C->SetRelativeTransform(FTransform(E11::Rot(N.R), E11::Pos(N.T), E11::Escala(N.S)));
		if (Saida) Saida->Add(N.Nome, C);
		if (Originais) Originais->Add(N.Nome, N);
	}
	for (const E11::FNoGltf& N : Nos)
	{
		PorNome[N.Nome]->RegisterComponent();
	}
}

FString AE11Principal::PapelDaMalha(const FString& Nome, const FString& Pai) const
{
	// cena.json -> tema.regras: pelo nome do nó ou, se não casar, do nó pai; a primeira regra que casar vale.
	// "exceto_se_<prefixo>_contem" e "exceto_se_<prefixo>_termina_com" excluem nomes que começam pelo prefixo.
	const TSharedPtr<FJsonObject>* Tema = nullptr;
	const TArray<TSharedPtr<FJsonValue>>* Regras = nullptr;
	if (!Cena.IsValid() || !Cena->TryGetObjectField(TEXT("tema"), Tema) || !(*Tema)->TryGetArrayField(TEXT("regras"), Regras))
	{
		return FString();
	}
	auto DoNome = [Regras](const FString& N) -> FString
	{
		if (N.IsEmpty()) return FString();
		for (const TSharedPtr<FJsonValue>& V : *Regras)
		{
			const TSharedPtr<FJsonObject> R = V->AsObject();
			bool bCasa = false;
			const TArray<TSharedPtr<FJsonValue>>* Lista = nullptr;
			if (R->TryGetArrayField(TEXT("igual_a"), Lista))
			{
				for (const TSharedPtr<FJsonValue>& X : *Lista) bCasa |= N == X->AsString();
			}
			if (!bCasa && R->TryGetArrayField(TEXT("comeca_com"), Lista))
			{
				for (const TSharedPtr<FJsonValue>& X : *Lista) bCasa |= N.StartsWith(X->AsString(), ESearchCase::CaseSensitive);
			}
			if (!bCasa) continue;
			bool bExcluida = false;
			for (const auto& Campo : R->Values)
			{
				FString Resto;
				if (!FString(*Campo.Key).Split(TEXT("exceto_se_"), nullptr, &Resto) || Campo.Value->Type != EJson::Array) continue;
				const bool bContem = Resto.EndsWith(TEXT("_contem"));
				const bool bTermina = Resto.EndsWith(TEXT("_termina_com"));
				const FString Prefixo = Resto.LeftChop(bContem ? 7 : (bTermina ? 12 : 0));
				if (!N.StartsWith(Prefixo, ESearchCase::CaseSensitive)) continue;
				for (const TSharedPtr<FJsonValue>& X : Campo.Value->AsArray())
				{
					bExcluida |= bContem ? N.Contains(X->AsString(), ESearchCase::CaseSensitive)
						: (bTermina && N.EndsWith(X->AsString(), ESearchCase::CaseSensitive));
				}
			}
			if (!bExcluida) return R->GetStringField(TEXT("papel"));
		}
		return FString();
	};
	const FString P = DoNome(Nome);
	return P.IsEmpty() ? DoNome(Pai) : P;
}

UMaterialInterface* AE11Principal::MaterialFisico(UMaterialInterface* Original, const FString& Papel)
{
	// Cores numa versão só, a do Bevy no modo escuro (cena.json -> tema.materiais: piso, pódio, parede, teto,
	// ripado e arco), nos dois temas. Decisão do mantenedor de 19/12/2026: claro e escuro mudam só a luz; o glTF
	// traz as cores do modo claro do Bevy (pódio branco, piso claro), que é o erro a não repetir. LEDs, neon,
	// telão e softbox têm cor e força próprias no painel. O emissivo vai dividido pelo fator de exposição: no Bevy
	// ele não sofre a exposição (cena.json -> exposicao.emissivo), aqui sofre. Um material dinâmico por
	// (material, papel): o mesmo material segue compartilhado e o papel agrupa LEDs e neon para o painel.
	if (!Original) return nullptr;
	const FString Chave = Original->GetPathName() + TEXT("|") + Papel;
	if (TObjectPtr<UMaterialInstanceDynamic>* Existente = MateriaisFisicos.Find(Chave)) return *Existente;
	UMaterialInstanceDynamic* M = UMaterialInstanceDynamic::Create(Original, this);
	static const TSet<FString> PapeisDeCor = { TEXT("piso"), TEXT("podio_topo"), TEXT("podio_base"), TEXT("parede"),
		TEXT("teto"), TEXT("ripado"), TEXT("arco") };
	const TSharedPtr<FJsonObject>* Tema = nullptr;
	const TSharedPtr<FJsonObject>* Materiais = nullptr;
	const TSharedPtr<FJsonObject>* DoPapel = nullptr;
	if (PapeisDeCor.Contains(Papel) && Cena.IsValid() && Cena->TryGetObjectField(TEXT("tema"), Tema)
		&& (*Tema)->TryGetObjectField(TEXT("materiais"), Materiais) && (*Materiais)->TryGetObjectField(Papel, DoPapel))
	{
		const TSharedPtr<FJsonObject>* Cor = nullptr;
		if ((*DoPapel)->TryGetObjectField(TEXT("cor_base"), Cor))
		{
			const FVector C = E11::Vec3(*Cor, TEXT("linear"), FVector::OneVector);
			M->SetVectorParameterValue(TEXT("BaseColorFactor"), FLinearColor(C.X, C.Y, C.Z, 1.f));
		}
		double V = 0.0;
		if ((*DoPapel)->TryGetNumberField(TEXT("rugosidade"), V)) M->SetScalarParameterValue(TEXT("RoughnessFactor"), V);
		if ((*DoPapel)->TryGetNumberField(TEXT("metalico"), V)) M->SetScalarParameterValue(TEXT("MetallicFactor"), V);
		if ((*DoPapel)->TryGetNumberField(TEXT("clearcoat"), V)) M->SetScalarParameterValue(TEXT("ClearCoatFactor"), V);
		if ((*DoPapel)->TryGetNumberField(TEXT("clearcoat_rugosidade"), V)) M->SetScalarParameterValue(TEXT("ClearCoatRoughnessFactor"), V);
	}
	float Forca = 1.f;
	Original->GetScalarParameterValue(FHashedMaterialParameterInfo(TEXT("EmissiveStrength")), Forca);
	M->SetScalarParameterValue(TEXT("EmissiveStrength"), Forca * GanhoEmissivo / FatorExposicao);
	MateriaisFisicos.Add(Chave, M);
	EmissivoBase.Add(Chave, Forca * GanhoEmissivo / FatorExposicao);
	return M;
}

void AE11Principal::MontarLuzes()
{
	// cena.json -> luzes, intensidades do Bevy: spot e ponto em candela (lumens / 4pi, sem concentrar no cone),
	// área em nits (emissor lambertiano de um lado). Feixes de show (papel "show") só com a neblina volumétrica:
	// ficam para a chave feixes_volumetricos.
	const TArray<TSharedPtr<FJsonValue>>* LuzesJson = nullptr;
	if (!Cena.IsValid() || !Cena->TryGetArrayField(TEXT("luzes"), LuzesJson)) return;
	for (const TSharedPtr<FJsonValue>& V : *LuzesJson)
	{
		const TSharedPtr<FJsonObject> L = V->AsObject();
		const FString Tipo = L->GetStringField(TEXT("tipo"));
		const FString Papel = L->GetStringField(TEXT("papel"));
		const TSharedPtr<FJsonObject> Intensidade = L->GetObjectField(TEXT("intensidade"));
		const FVector Cor = E11::Vec3(L->GetObjectField(TEXT("cor")), TEXT("linear"), FVector::OneVector);
		const FVector Posicao = E11::Pos(E11::Vec3(L, TEXT("posicao")));
		const FVector Direcao = E11::Dir(E11::Vec3(L, TEXT("direcao"), FVector(0, -1, 0))).GetSafeNormal();
		ULocalLightComponent* Luz = nullptr;
		if (Tipo == TEXT("spot"))
		{
			USpotLightComponent* S = NewObject<USpotLightComponent>(this, *L->GetStringField(TEXT("nome")));
			S->SetIntensityUnits(ELightUnits::Candelas);
			S->SetIntensity(E11::Num(Intensidade, TEXT("candela")));
			S->SetInnerConeAngle(FMath::RadiansToDegrees(E11::Num(L, TEXT("angulo_interno_rad"))));
			S->SetOuterConeAngle(FMath::RadiansToDegrees(E11::Num(L, TEXT("angulo_externo_rad"))));
			S->SetSourceRadius(E11::Num(L, TEXT("raio_fonte_m")) * 100.0);
			Luz = S;
		}
		else if (Tipo == TEXT("ponto"))
		{
			UPointLightComponent* P = NewObject<UPointLightComponent>(this, *L->GetStringField(TEXT("nome")));
			P->SetIntensityUnits(ELightUnits::Candelas);
			P->SetIntensity(E11::Num(Intensidade, TEXT("candela")));
			P->SetSourceRadius(E11::Num(L, TEXT("raio_fonte_m")) * 100.0);
			Luz = P;
		}
		else if (Tipo == TEXT("area_retangular"))
		{
			URectLightComponent* R = NewObject<URectLightComponent>(this, *L->GetStringField(TEXT("nome")));
			R->SetIntensityUnits(ELightUnits::Nits);
			R->SetIntensity(E11::Num(Intensidade, TEXT("nits_lambertiana_um_lado")));
			R->SetSourceWidth(E11::Num(L, TEXT("largura_m")) * 100.0);
			R->SetSourceHeight(E11::Num(L, TEXT("altura_m")) * 100.0);
			Luz = R;
		}
		if (!Luz) continue;
		Luz->SetupAttachment(Estudio);
		Luz->SetMobility(EComponentMobility::Movable);
		Luz->SetAttenuationRadius(E11::Num(L, TEXT("alcance_m"), 10.0) * 100.0);
		Luz->SetLightColor(FLinearColor(Cor.X, Cor.Y, Cor.Z));
		bool bSombra = false;
		L->TryGetBoolField(TEXT("sombra"), bSombra);
		Luz->SetCastShadows(bSombra);
		Luz->SetWorldLocationAndRotation(Posicao, FRotationMatrix::MakeFromX(Direcao).ToQuat());
		// Liga, força e sombra ficam com o painel (AplicarConfig): o show só acende com a neblina, como no app.
		Luz->RegisterComponent();
		LuzesCena.Add(Luz);
		FE11Luz Dados;
		Dados.Luz = Luz;
		Dados.Nome = L->GetStringField(TEXT("nome"));
		Dados.Papel = Papel;
		Dados.Base = Luz->Intensity;
		Dados.bSombra = bSombra;
		Luzes.Add(Dados);
	}

	// IBL: o HDR do estúdio como cubemap do SkyLight; a intensidade do Bevy (160) multiplica o HDR, como aqui.
	Ceu = NewObject<USkyLightComponent>(this, TEXT("Ibl"));
	Ceu->SetupAttachment(Raiz);
	Ceu->SetMobility(EComponentMobility::Movable);
	Ceu->SourceType = SLS_SpecifiedCubemap;
	Ceu->SetCubemap(LoadObject<UTextureCube>(nullptr, TEXT("/Game/Gerado/Ibl/estudio_tv_ibl.estudio_tv_ibl")));
	const TSharedPtr<FJsonObject>* Ambiente = nullptr;
	CeuBase = Cena->TryGetObjectField(TEXT("ambiente"), Ambiente) ? E11::Num(*Ambiente, TEXT("intensidade"), 160.0) : 160.0;
	Ceu->SetIntensity(CeuBase);
	// O céu não espalha na neblina (no app, ambient_intensity 0 no VolumetricFog).
	Ceu->SetVolumetricScatteringIntensity(0.0f);
	Ceu->RegisterComponent();
	Ceu->RecaptureSky();

	// Feixes de show: o Bevy usa um FogVolume em caixa; aqui a neblina de altura com a volumétrica, que é o que
	// o Unreal tem para a luz aparecer no ar. Densidade e cor do cena.json; a força relativa fica no tema.
	const TSharedPtr<FJsonObject>* Nevoa = nullptr;
	Neblina = NewObject<UExponentialHeightFogComponent>(this, TEXT("Neblina"));
	Neblina->SetupAttachment(Raiz);
	Neblina->SetMobility(EComponentMobility::Movable);
	if (Cena->TryGetObjectField(TEXT("neblina"), Nevoa))
	{
		// Extinção do Bevy por metro = densidade x (absorção + espalhamento); a do Unreal por cm = FogDensity / 1000
		// (SceneCore.cpp, FExponentialHeightFogSceneInfo), então FogDensity = extinção x 10. Albedo = espalhamento
		// sobre a extinção, na cor da neblina.
		const double Densidade = E11::Num(*Nevoa, TEXT("densidade"), 0.03);
		const double Absorcao = E11::Num(*Nevoa, TEXT("absorcao"), 0.008);
		const double Espalhamento = E11::Num(*Nevoa, TEXT("espalhamento"), 0.42);
		NeblinaBase = Densidade * (Absorcao + Espalhamento) * 10.0;
		NeblinaLuz = E11::Num(*Nevoa, TEXT("intensidade_luz"), NeblinaLuz);
		const FVector Cor = E11::Vec3((*Nevoa)->GetObjectField(TEXT("cor")), TEXT("linear"), FVector::OneVector)
			* (Espalhamento / FMath::Max(Absorcao + Espalhamento, 1e-6));
		Neblina->SetVolumetricFogAlbedo(FLinearColor(Cor.X, Cor.Y, Cor.Z).ToFColor(true));
		Neblina->SetVolumetricFogScatteringDistribution(E11::Num(*Nevoa, TEXT("assimetria"), 0.35));
	}
	// Só a parte volumétrica: a neblina de distância (inscattering) não deve lavar o estúdio.
	Neblina->SetFogInscatteringColor(FLinearColor::Black);
	Neblina->SetVolumetricFog(true);
	// O volume do app é uniforme (caixa): sem queda com a altura.
	Neblina->SetFogHeightFalloff(0.0f);
	Neblina->RegisterComponent();

	// Modo só chão (Estúdio desligado), como o app (src/sorteio/mod.rs): chão fosco de 10 x 8 m em y = -0,02 e duas
	// direcionais apontadas para o globo, 9000 lx (a principal, com sombra) e 4000 lx.
	ChaoSimples = NewObject<UStaticMeshComponent>(this, TEXT("ChaoSimples"));
	ChaoSimples->SetupAttachment(Raiz);
	ChaoSimples->SetStaticMesh(LoadObject<UStaticMesh>(nullptr, TEXT("/Engine/BasicShapes/Plane.Plane")));
	ChaoSimples->SetCollisionEnabled(ECollisionEnabled::NoCollision);
	ChaoSimples->SetRelativeLocation(E11::Pos(0.0, -0.02, 0.0));
	ChaoSimples->SetRelativeScale3D(FVector(10.0, 8.0, 1.0));
	if (UMaterialInterface* Base = LoadObject<UMaterialInterface>(nullptr, TEXT("/Engine/BasicShapes/BasicShapeMaterial.BasicShapeMaterial")))
	{
		UMaterialInstanceDynamic* M = UMaterialInstanceDynamic::Create(Base, this);
		M->SetVectorParameterValue(TEXT("Color"), FLinearColor(FColor(77, 82, 92)));
		M->SetScalarParameterValue(TEXT("Roughness"), 0.9f);
		ChaoSimples->SetMaterial(0, M);
	}
	ChaoSimples->SetVisibility(false);
	ChaoSimples->RegisterComponent();
	// Fundo cinza (clear_color 0,22/0,24/0,28 do app): neblina opaca que começa a 1 km, então só pinta o fundo.
	// A cor vai dividida pelo fator de exposição, como o emissivo: aqui a exposição física a escurece.
	FParse::Value(FCommandLine::Get(), TEXT("fundo_ganho="), FundoGanho);
	FundoCinza = NewObject<UExponentialHeightFogComponent>(this, TEXT("FundoCinza"));
	FundoCinza->SetupAttachment(Raiz);
	FundoCinza->SetFogDensity(0.05f);
	FundoCinza->SetFogHeightFalloff(0.0f);
	FundoCinza->SetStartDistance(100000.0f);
	FundoCinza->SetFogMaxOpacity(1.0f);
	const FLinearColor Cinza = FLinearColor(FColor(56, 61, 71));
	FundoCinza->SetFogInscatteringColor(Cinza * (FundoGanho / FatorExposicao));
	FundoCinza->SetVolumetricFog(false);
	FundoCinza->SetVisibility(false);
	FundoCinza->RegisterComponent();
	const FVector AlvoChao = E11::Pos(PosicaoGloboGltf(0).X, 1.0, 0.0);
	for (const FVector& Origem : { FVector(-3.0, 5.0, 4.0), FVector(3.0, 4.0, -2.0) })
	{
		UDirectionalLightComponent* D = NewObject<UDirectionalLightComponent>(this);
		D->SetupAttachment(Raiz);
		D->SetMobility(EComponentMobility::Movable);
		D->SetWorldRotation((AlvoChao - E11::Pos(Origem)).Rotation());
		D->SetIntensity(Direcionais.Num() == 0 ? 9000.0f : 4000.0f);
		D->SetCastShadows(Direcionais.Num() == 0);
		// Uma só manda no sombreamento forward e no sol da atmosfera: a principal (sem isto o Unreal avisa na tela
		// que as duas disputam).
		D->SetForwardShadingPriority(Direcionais.Num() == 0 ? 1 : 0);
		D->SetAtmosphereSunLight(Direcionais.Num() == 0);
		D->SetVolumetricScatteringIntensity(0.0f);
		D->SetVisibility(false);
		D->RegisterComponent();
		Direcionais.Add(D);
	}
}

void AE11Principal::MontarPosProcesso()
{
	// Base comum a todos os presets. Exposição: no modo manual sem câmera física o ponto branco é 1 e a
	// luminância sai multiplicada por 2^bias (PostProcessEyeAdaptation.cpp, CalculateManualAutoExposure);
	// bias = log2(fator) reproduz o fator 1 / (1,2 * 2^EV100) do Bevy (cena.json -> exposicao).
	FPostProcessSettings& S = PosProcesso->Settings;
	S.bOverride_AutoExposureMethod = true;
	S.AutoExposureMethod = AEM_Manual;
	S.bOverride_AutoExposureApplyPhysicalCameraExposure = true;
	S.AutoExposureApplyPhysicalCameraExposure = false;
	S.bOverride_AutoExposureBias = true;
	// -ev_extra=<ev>: deslocamento só para diagnóstico e calibração (não entra em preset).
	// O bias sai em AplicarConfig: log2(fator) + a chave Exposição (por tema) + -ev_extra.
	S.AutoExposureBias = FMath::Log2(FatorExposicao);
	S.bOverride_TonemappingMethod = true;
	S.TonemappingMethod = ETonemappingMethod::StandardACES;
	S.bOverride_BloomIntensity = true;
	S.BloomIntensity = 0.0f;
	S.bOverride_DynamicGlobalIlluminationMethod = true;
	S.DynamicGlobalIlluminationMethod = EDynamicGlobalIlluminationMethod::None;
	S.bOverride_ReflectionMethod = true;
	S.ReflectionMethod = EReflectionMethod::ScreenSpace;

	// Os valores das chaves do painel saem em AplicarConfig; aqui só os overrides.
	S.bOverride_AmbientOcclusionIntensity = true;
	S.bOverride_ScreenSpaceReflectionIntensity = true;
	S.ScreenSpaceReflectionIntensity = 100.0f;
	S.bOverride_DepthOfFieldFstop = true;
	S.bOverride_DepthOfFieldFocalDistance = true;
	S.bOverride_MotionBlurAmount = true;
	S.bOverride_VignetteIntensity = true;
	S.bOverride_SceneFringeIntensity = true;
	S.bOverride_ColorSaturation = true;
	S.bOverride_ColorContrast = true;
	S.bOverride_ScreenSpaceReflectionQuality = true;
	S.bOverride_LensFlareIntensity = true;
	S.bOverride_LensFlareThreshold = true;
	S.bOverride_FilmGrainIntensity = true;
	S.bOverride_BloomMethod = true;
	S.bOverride_LocalExposureHighlightContrastScale = true;
	S.bOverride_LocalExposureShadowContrastScale = true;
	S.bOverride_Sharpen = true;
	S.bOverride_ColorGain = true;
	S.bOverride_ColorGamma = true;
	S.bOverride_WhiteTemp = true;

	// ACES 1.3, o mais perto do "ACES Fitted" do Bevy (o 2.0 é o padrão do 5.9). O AA sai da chave do painel.
	if (IConsoleVariable* C = IConsoleManager::Get().FindConsoleVariable(TEXT("r.HDR.Aces.Version"))) C->Set(1, ECVF_SetByCode);
}

void AE11Principal::MontarBolas()
{
	Bolas = NewObject<UInstancedStaticMeshComponent>(this, TEXT("Bolas"));
	Bolas->SetupAttachment(Raiz);
	Bolas->SetMobility(EComponentMobility::Movable);
	UStaticMesh* Esfera = LoadObject<UStaticMesh>(nullptr, TEXT("/Game/Gerado/Bola/esfera_bola.esfera_bola"));
	Bolas->SetStaticMesh(Esfera);
	Bolas->SetMaterial(0, LoadObject<UMaterialInterface>(nullptr, TEXT("/Game/Gerado/Bola/M_BolaSDF.M_BolaSDF")));
	Bolas->SetCollisionEnabled(ECollisionEnabled::NoCollision);
	Bolas->NumCustomDataFloats = 4;
	Bolas->RegisterComponent();

	// A esfera do OBJ chega com a unidade que o Interchange escolher; o raio vem de bola.json (2,5 cm).
	const double RaioCm = E11::Num(Bola, TEXT("raio_m"), 0.025) * 100.0;
	const double RaioMalha = Esfera ? Esfera->GetBounds().SphereRadius : RaioCm;
	EscalaEsfera = RaioMalha > 0.0 ? RaioCm / RaioMalha : 1.0;

	// Paleta por final do número (bola.json -> cores_da_bola.paleta_por_final), em sRGB; o shader converte.
	FVector Paleta[10];
	const TSharedPtr<FJsonObject>* Cores = nullptr;
	const TSharedPtr<FJsonObject>* PorFinal = nullptr;
	const bool bPaleta = Bola->TryGetObjectField(TEXT("cores_da_bola"), Cores) && (*Cores)->TryGetObjectField(TEXT("paleta_por_final"), PorFinal);
	for (int32 I = 0; I < 10; ++I)
	{
		Paleta[I] = bPaleta ? E11::Vec3(*PorFinal, FString::FromInt(I), FVector::OneVector) : FVector::OneVector;
	}
	TransformBolas.Init(FTransform(FQuat::Identity, FVector::ZeroVector, FVector(EscalaEsfera)), MaxGlobos * E11::BolasPorGlobo);
	Bolas->AddInstances(TransformBolas, false, true);
	for (int32 I = 0; I < TransformBolas.Num(); ++I)
	{
		const int32 Numero = I % E11::BolasPorGlobo + 1;
		const FVector& C = Paleta[Numero % 10];
		Bolas->SetCustomData(I, { static_cast<float>(C.X), static_cast<float>(C.Y), static_cast<float>(C.Z), static_cast<float>(Numero) });
	}
}

FVector AE11Principal::PosicaoGloboGltf(int32 Slot) const
{
	const double Metade = (NGlobos - 1) * 0.5;
	return FVector((Slot - Metade) * E11::EspacamentoGlobosM, 0.0, 0.0);
}

void AE11Principal::SincronizarGlobos(int32 N)
{
	NGlobos = FMath::Clamp(N, 1, MaxGlobos);
	while (Globos.Num() < NGlobos)
	{
		FE11Globo G;
		G.Slot = Globos.Num();
		G.Raiz = NewObject<USceneComponent>(this, *FString::Printf(TEXT("Globo%d"), G.Slot + 1));
		G.Raiz->SetupAttachment(Raiz);
		G.Raiz->SetMobility(EComponentMobility::Movable);
		G.Raiz->RegisterComponent();
		TMap<FString, USceneComponent*> Todos;
		TMap<FString, E11::FNoGltf> Originais;
		MontarHierarquia(NosGlobo, MalhasGlobo, G.Raiz, &Todos, &Originais);
		for (const TCHAR* Nome : NosAnimados)
		{
			if (USceneComponent** C = Todos.Find(Nome)) G.Pecas.Add(Nome, *C);
			if (E11::FNoGltf* O = Originais.Find(Nome)) G.Originais.Add(Nome, *O);
		}
		Globos.Add(MoveTemp(G));
	}
	for (FE11Globo& G : Globos)
	{
		const bool bAtivo = G.Slot < NGlobos;
		G.Raiz->SetVisibility(bAtivo, true);
		G.Raiz->SetRelativeLocation(E11::Pos(PosicaoGloboGltf(G.Slot)));
		G.QuadroAplicadoT = -1.0;
		if (bAtivo && nn_estado_slot(G.Slot) == 0)
		{
			nn_iniciar_slot(G.Slot, E11::SementeDoSlot(G.Slot), 0.0);
		}
		else if (!bAtivo)
		{
			nn_encerrar_slot(G.Slot);
		}
	}
	// Bolas dos globos fora de uso: escala zero (o número de instâncias fica fixo, sem realocar).
	for (int32 I = NGlobos * E11::BolasPorGlobo; I < TransformBolas.Num(); ++I)
	{
		TransformBolas[I].SetScale3D(FVector::ZeroVector);
	}
	Bolas->BatchUpdateInstancesTransforms(0, TransformBolas, false, true, true);
}

void AE11Principal::AplicarPecas(FE11Globo& G, const double* Q)
{
	// A mesma cinemática da Unity (CenaDados.AplicarPosesPecas) e da Godot (cena.gd), resolvida nos eixos do
	// glTF e convertida no fim. Índices do quadro v1: [2] roda, [3] agitador, [4] catraca, [6] pino.
	const TSharedPtr<FJsonObject> Pino = ConstantesPeca(Cena, TEXT("pino_trava"));
	const TSharedPtr<FJsonObject> Pistao = ConstantesPeca(Cena, TEXT("pistao_catraca_corpo"));
	const FVector Pivo = E11::Vec3(Pistao, TEXT("pivo"));
	const FVector Ancora = E11::Vec3(Pistao, TEXT("ancora"));
	const FVector PinoFechado = E11::Vec3(Pistao, TEXT("pino_fechado"));
	const FQuat QCatraca(FVector::XAxisVector, Q[4]);
	const FVector PinoAtual = Pivo + QCatraca.RotateVector(PinoFechado - Pivo);
	const FVector Repouso = PinoFechado - Ancora;
	const FVector Atual = PinoAtual - Ancora;
	const FVector Eixo = Atual.GetSafeNormal();
	const FQuat Giro = Arco(Repouso.GetSafeNormal(), Eixo);

	for (auto& Par : G.Pecas)
	{
		const E11::FNoGltf* O = G.Originais.Find(Par.Key);
		if (!O) continue;
		FVector T = O->T;
		FQuat R = O->R;
		FVector S = O->S;
		const FString& Nome = Par.Key;
		if (Nome == TEXT("roda_de_pas")) R = FQuat(FVector::ZAxisVector, Q[2]);
		else if (Nome == TEXT("agitador")) R = FQuat(FVector::ZAxisVector, Q[3]);
		else if (Nome == TEXT("catraca_rotativa")) R = QCatraca;
		else if (Nome == TEXT("pino_trava") && Pino.IsValid())
		{
			const double Curso = E11::Num(Pino, TEXT("curso_m"), 1.0);
			const double Frac = FMath::Min(0.0, FMath::Max(-1.0, Q[6] / Curso));
			S = FVector(O->S.X, E11::Num(Pino, TEXT("escala"), 1.0), O->S.Z);
			T = E11::Vec3(Pino, TEXT("origem")) + FVector(0.0, E11::Num(Pino, TEXT("deslocamento_m")) + Frac * Curso, 0.0);
		}
		else if (Nome == TEXT("pistao_catraca_corpo")) R = Giro * O->R;
		else if (Nome == TEXT("pistao_catraca_haste"))
		{
			T = PinoAtual;
			R = Giro * O->R;
		}
		else if (Nome == TEXT("pistao_catraca_mola"))
		{
			const FVector OrigMola = E11::Vec3(Pistao, TEXT("origem_mola"));
			T = Ancora + Eixo * (OrigMola - Ancora).Size();
			R = Giro * O->R;
			S = FVector(1.0, 1.0 + (Atual.Size() - Repouso.Size()) / E11::Num(Pistao, TEXT("repouso_mola_m"), 1.0), 1.0);
		}
		Par.Value->SetRelativeTransform(FTransform(E11::Rot(R), E11::Pos(T), E11::Escala(S)));
	}
}

void AE11Principal::AplicarBolas(const FE11Globo& G, const double* Q)
{
	const FVector Desloc = PosicaoGloboGltf(G.Slot);
	const FVector Escala(EscalaEsfera);
	for (int32 K = 0; K < E11::BolasPorGlobo; ++K)
	{
		const double* B = Q + E11::QuadroBolas + K * E11::PorBola;
		TransformBolas[G.Slot * E11::BolasPorGlobo + K] = FTransform(
			E11::Rot(B[3], B[4], B[5], B[6]).GetNormalized(), E11::Pos(B[0] + Desloc.X, B[1], B[2]), Escala);
	}
}

void AE11Principal::AplicarPreset(const FString& Id)
{
	Config.AplicarPreset(Id);
	AplicarConfig();
}

void AE11Principal::CameraDoGrupo(const TArray<FString>& Grupo, int32 Passo)
{
	if (Grupo.Num() == 0) return;
	if (GrupoCameras != Grupo)
	{
		GrupoCameras = Grupo;
		IndiceCameraGrupo = 0;
	}
	else
	{
		IndiceCameraGrupo = (IndiceCameraGrupo + Passo + Grupo.Num()) % Grupo.Num();
	}
	DefinirCamera(Grupo[IndiceCameraGrupo]);
}

void AE11Principal::Iniciar()
{
	if (bTocando) return;
	bTocando = true;
	TempoS = 0.0;
}

void AE11Principal::Reiniciar()
{
	if (bMedindo) ResultadoMedida = TEXT("rodada descartada (R)");
	bMedindo = false;
	bTocando = false;
	TempoS = 0.0;
	for (int32 Slot = 0; Slot < NGlobos; ++Slot)
	{
		nn_reiniciar_slot(Slot);
		Globos[Slot].QuadroAplicadoT = -1.0;
	}
}

void AE11Principal::LerTeclas()
{
	APlayerController* PC = UGameplayStatics::GetPlayerController(this, 0);
	if (!PC) return;
	// Atalhos do contrato (painel.json -> acoes): Espaço mede, R reinicia, 1/2/3 aplicam os presets; fora da
	// rodada, F1 vai às câmeras do globo 1, 0 à visão geral e X (Shift+X volta) troca dentro do grupo.
	if (PC->WasInputKeyJustPressed(EKeys::SpaceBar)) Medir();
	if (PC->WasInputKeyJustPressed(EKeys::R)) Reiniciar();
	const FKey TeclasPreset[] = { EKeys::One, EKeys::Two, EKeys::Three };
	const TArray<TPair<FString, FString>> Presets = Config.Presets();
	for (int32 I = 0; I < 3 && I < Presets.Num(); ++I)
	{
		if (PC->WasInputKeyJustPressed(TeclasPreset[I])) AplicarPreset(Presets[I].Key);
	}
	if (!bMedindo)
	{
		static const TArray<FString> Globo1 = { TEXT("globo1_frontal"), TEXT("globo1_catraca") };
		static const TArray<FString> Geral = { TEXT("geral_3_4"), TEXT("geral_frente"), TEXT("geral_movel") };
		if (PC->WasInputKeyJustPressed(EKeys::F1)) CameraDoGrupo(Globo1, 0);
		if (PC->WasInputKeyJustPressed(EKeys::Zero)) CameraDoGrupo(Geral, 0);
		if (PC->WasInputKeyJustPressed(EKeys::X))
		{
			const bool bShift = PC->IsInputKeyDown(EKeys::LeftShift) || PC->IsInputKeyDown(EKeys::RightShift);
			CameraDoGrupo(GrupoCameras.Num() ? GrupoCameras : Geral, bShift ? -1 : 1);
		}
	}
	if (PC->WasInputKeyJustPressed(EKeys::G)) MostrarPainel(!bPainelVisivel);
	if (PC->WasInputKeyJustPressed(EKeys::Escape)) PC->ConsoleCommand(TEXT("quit"));
}

void AE11Principal::MontarPainel()
{
	if (!GEngine || !GEngine->GameViewport) return;
	Painel = SNew(SE11Painel, [this](const FString&) { AplicarConfig(); }).Config(&Config);
	PainelHost = SNew(SBox).HAlign(HAlign_Left).VAlign(VAlign_Top).Padding(FMargin(16.f))[Painel.ToSharedRef()];
	GEngine->GameViewport->AddViewportWidgetContent(PainelHost.ToSharedRef(), 10);
}

void AE11Principal::MostrarPainel(bool bMostrar)
{
	bPainelVisivel = bMostrar;
	if (PainelHost.IsValid()) PainelHost->SetVisibility(bMostrar ? EVisibility::SelfHitTestInvisible : EVisibility::Collapsed);
	APlayerController* PC = UGameplayStatics::GetPlayerController(this, 0);
	if (!PC) return;
	// Com o painel aberto o mouse aparece para os botões; as teclas seguem indo para o jogo (botões sem foco).
	PC->SetShowMouseCursor(bMostrar);
	if (bMostrar)
	{
		FInputModeGameAndUI Modo;
		Modo.SetHideCursorDuringCapture(false);
		Modo.SetLockMouseToViewportBehavior(EMouseLockMode::DoNotLock);
		PC->SetInputMode(Modo);
	}
	else
	{
		PC->SetInputMode(FInputModeGameOnly());
	}
}

namespace
{
	/**
	 * Base do Unreal por tema, em múltiplos da cena (cena.json). O print aprovado em 19/12/2026 (tudo em 1×) é o
	 * meio-termo: o claro põe mais luz de preenchimento, o escuro tira preenchimento e deixa os feixes de show
	 * aparecerem. Ponto de partida para o mantenedor calibrar no painel; vai para painel.json -> calibracao.unreal
	 * na onda final. Material não muda com o tema (decisão de 19/12/2026): só luz.
	 */
	struct FBaseTema
	{
		double Ibl, Essencial, Area, Show, Banho, Neon, Neblina, Telao;
		/** Cor das áreas de preenchimento (softbox direito e telão): no claro, branca; no escuro, a do LED. */
		bool bAreaColorida;
	};

	FBaseTema BaseTema(const FString& Tema)
	{
		return Tema == TEXT("claro")
			? FBaseTema{ 1.25, 1.0, 0.22, 0.6, 0.6, 0.5, 0.6, 1.0, false }
			: FBaseTema{ 0.2, 0.5, 0.12, 1.0, 0.3, 1.0, 4.0, 0.3, true };
	}

	/** Cores dos LEDs em linear, as do Bevy (graficos_ui.rs, CorLed::linear_rgb). */
	FLinearColor CorLed(const FString& Id)
	{
		if (Id == TEXT("ouro")) return FLinearColor(1.0f, 0.56f, 0.12f);
		if (Id == TEXT("magenta")) return FLinearColor(1.0f, 0.12f, 0.54f);
		if (Id == TEXT("esmeralda")) return FLinearColor(0.06f, 0.92f, 0.46f);
		if (Id == TEXT("azul_royal")) return FLinearColor(0.12f, 0.36f, 1.0f);
		if (Id == TEXT("vermelho")) return FLinearColor(1.0f, 0.14f, 0.12f);
		if (Id == TEXT("branco")) return FLinearColor(0.95f, 0.97f, 1.0f);
		return FLinearColor(0.06f, 0.80f, 1.0f);
	}
}

void AE11Principal::AplicarConfig()
{
	if (bMedindo) bMudouNaRodada = true;
	const FBaseTema B = BaseTema(Config.Tema());
	const bool bFeixes = Config.Liga(TEXT("feixes_volumetricos"));
	const bool bArea = Config.Liga(TEXT("luz_area"));
	const bool bNeon = Config.Liga(TEXT("neon"));
	const bool bEstudio = Config.Liga(TEXT("estudio"));
	const FLinearColor Cor1 = CorLed(Config.Escolha(TEXT("cor_led_principal")));
	const FLinearColor Cor2 = CorLed(Config.Escolha(TEXT("cor_led_secundaria")));

	// Diagnóstico da calibração: -luzes=key,rim (só essas) ou -luzes=nenhuma; -sem_ceu desliga o IBL.
	FString SoLuzes;
	const bool bFiltro = FParse::Value(FCommandLine::Get(), TEXT("luzes="), SoLuzes, false);
	TArray<FString> Mantidas;
	SoLuzes.ParseIntoArray(Mantidas, TEXT(","));

	for (const FE11Luz& L : Luzes)
	{
		bool bAcesa = true;
		double Forca = 1.0;
		if (L.Papel == TEXT("area"))
		{
			bAcesa = bArea;
			Forca = B.Area * Config.Valor(TEXT("area_forca"));
			// Cores do Bevy no claro (graficos_ui.rs); no escuro, a do LED principal, como o cena.json.
			if (L.Nome == TEXT("softbox_dir")) L.Luz->SetLightColor(B.bAreaColorida ? Cor1 : FLinearColor(0.88f, 0.95f, 1.0f));
			if (L.Nome == TEXT("telao")) L.Luz->SetLightColor(B.bAreaColorida ? Cor1 : FLinearColor(0.65f, 0.85f, 1.0f));
		}
		else if (L.Nome == TEXT("neon_globo"))
		{
			// Como no app: o neon do tampo é o resto do feixe, só com o neon e os feixes.
			bAcesa = bNeon && bFeixes;
			Forca = B.Neon * Config.Valor(TEXT("neon_forca"));
			L.Luz->SetLightColor(Cor1);
		}
		else if (L.Papel == TEXT("show"))
		{
			bAcesa = bFeixes;
			Forca = (L.Nome.StartsWith(TEXT("banho")) ? B.Banho : B.Show) * Config.Valor(TEXT("holofotes_forca"));
			const bool bEsq = L.Nome.EndsWith(TEXT("_esq"));
			// Feixes e banhos com as cores dos LEDs (show_esq e banho_dir na principal, como no app).
			L.Luz->SetLightColor((L.Nome.StartsWith(TEXT("show")) == bEsq) ? Cor1 : Cor2);
		}
		else
		{
			Forca = B.Essencial * Config.Valor(TEXT("holofotes_forca"));
			if (L.bSombra) L.Luz->SetCastShadows(Config.Liga(TEXT("sombras")));
		}
		// Sombras de contato: o traço em tela de cada luz com sombra (0,05 da tela; 0 desliga).
		if (L.bSombra)
		{
			L.Luz->ContactShadowLength = Config.Liga(TEXT("sombras_contato")) ? 0.05f : 0.0f;
			L.Luz->MarkRenderStateDirty();
		}
		// Só os dois holofotes de show entram na neblina, como no app (VolumetricLight só neles): com todas as
		// luzes espalhando, o ar vira uma névoa clara e os feixes somem. Força no ar: intensidade_luz do cena.json.
		const bool bFeixeDeShow = L.Nome == TEXT("show_esq") || L.Nome == TEXT("show_dir");
		L.Luz->SetVolumetricScatteringIntensity(bFeixeDeShow ? NeblinaLuz : 0.0f);
		if (bFiltro && !Mantidas.Contains(L.Nome)) bAcesa = false;
		if (!bEstudio) bAcesa = false;
		L.Luz->SetIntensity(L.Base * Forca);
		L.Luz->SetVisibility(bAcesa);
	}

	if (Ceu)
	{
		Ceu->SetIntensity(CeuBase * B.Ibl * Config.Valor(TEXT("ibl_forca")));
		Ceu->SetVisibility(Config.Liga(TEXT("ibl")) && !FParse::Param(FCommandLine::Get(), TEXT("sem_ceu")));
	}
	if (Neblina)
	{
		// -neblina=<densidade>: só para a calibração dos feixes.
		double Densidade = NeblinaBase;
		FParse::Value(FCommandLine::Get(), TEXT("neblina="), Densidade);
		Neblina->SetFogDensity(Densidade * B.Neblina);
		Neblina->SetVisibility(bFeixes && bEstudio);
	}

	// Emissivos que o painel controla: softboxes (área), frisos do globo (neon) e as cores dos LEDs.
	for (const auto& Par : MateriaisFisicos)
	{
		FString Papel;
		Par.Key.Split(TEXT("|"), nullptr, &Papel, ESearchCase::CaseSensitive, ESearchDir::FromEnd);
		const float* Base = EmissivoBase.Find(Par.Key);
		UMaterialInstanceDynamic* M = Par.Value;
		if (!Base || !M) continue;
		if (Papel == TEXT("softbox_luz"))
		{
			M->SetScalarParameterValue(TEXT("EmissiveStrength"), *Base * (bArea ? B.Area * Config.Valor(TEXT("area_forca")) : 0.1));
		}
		else if (Papel == TEXT("piso"))
		{
			// Como o app: o verniz acompanha a rugosidade (graficos_ui.rs, PapelMaterialCena::Piso).
			const double R = Config.Valor(TEXT("rugosidade_piso"));
			M->SetScalarParameterValue(TEXT("RoughnessFactor"), R);
			M->SetScalarParameterValue(TEXT("ClearCoatRoughnessFactor"), FMath::Clamp(R * 0.55, 0.03, 0.25));
		}
		else if (Papel == TEXT("telao_led"))
		{
			// O telão é uma tela que emite: no escuro ele baixa, como a luz da sala (não é a cor do material).
			M->SetScalarParameterValue(TEXT("EmissiveStrength"), *Base * B.Telao);
		}
		else if (Papel.StartsWith(TEXT("neon_globo")))
		{
			M->SetScalarParameterValue(TEXT("EmissiveStrength"), bNeon ? *Base * B.Neon * Config.Valor(TEXT("neon_forca")) : 0.0);
		}
		if (Papel.EndsWith(TEXT("primario")) || Papel.EndsWith(TEXT("secundario")))
		{
			const FLinearColor Cor = Papel.EndsWith(TEXT("primario")) ? Cor1 : Cor2;
			M->SetVectorParameterValue(TEXT("EmissiveFactor"), Cor);
			// O difusor do LED tem a cor da luz: aceso sob a luz da cena, ele já parece ligado sem o emissivo. Com o
			// neon desligado o friso fica como um LED apagado, escuro (só o neon; os LEDs do estúdio seguem acesos).
			const bool bApagado = Papel.StartsWith(TEXT("neon_globo")) && !bNeon;
			M->SetVectorParameterValue(TEXT("BaseColorFactor"), bApagado ? Cor * 0.08f : Cor);
		}
	}

	double EvExtra = 0.0;
	FParse::Value(FCommandLine::Get(), TEXT("ev_extra="), EvExtra);
	FPostProcessSettings& S = PosProcesso->Settings;
	// Na exposição automática o histograma leva a cena, quase toda escura, ao cinza médio e estoura o globo; −5,5 EV
	// deixa o brilho médio perto do da manual (medido: 0 EV estoura 68% da tela, −6 EV dá média 84 contra 96).
	const double EvBase = Config.Liga(TEXT("exposicao_auto")) ? -5.5 : FMath::Log2(FatorExposicao);
	S.AutoExposureBias = EvBase + Config.Valor(TEXT("exposicao")) + EvExtra;

	// Pós e reflexos. Forças "ligado" no padrão do Unreal (bloom 0,675, SSAO 0,5); o resto, ponto de partida no olho.
	S.ReflectionMethod = Config.Liga(TEXT("ssr")) ? EReflectionMethod::ScreenSpace : EReflectionMethod::None;
	S.AmbientOcclusionIntensity = Config.Liga(TEXT("ssao")) ? 0.5f : 0.0f;
	S.TonemappingMethod = Config.Escolha(TEXT("tonemapping")) == TEXT("filmic") ? ETonemappingMethod::Filmic : ETonemappingMethod::StandardACES;
	S.BloomIntensity = Config.Liga(TEXT("bloom")) ? 0.675f * Config.Valor(TEXT("bloom_forca")) : 0.0f;
	S.DepthOfFieldFstop = 2.8f;
	S.DepthOfFieldFocalDistance = 0.0f; // o foco sai em AtualizarCamera (0 desliga o DOF)
	S.MotionBlurAmount = Config.Liga(TEXT("motion_blur")) ? 0.5f : 0.0f;
	S.VignetteIntensity = Config.Liga(TEXT("vinheta")) ? 0.4f : 0.0f;
	S.SceneFringeIntensity = Config.Liga(TEXT("aberracao")) ? 1.5f : 0.0f;
	const float Saturacao = Config.Valor(TEXT("saturacao"));
	const float Contraste = Config.Valor(TEXT("contraste"));
	S.ColorSaturation = FVector4(Saturacao, Saturacao, Saturacao, 1.0f);
	S.ColorContrast = FVector4(Contraste, Contraste, Contraste, 1.0f);
	S.ScreenSpaceReflectionQuality = Config.Liga(TEXT("ssr_alta_qualidade")) ? 100.0f : 50.0f;
	// O flare sai do bloom (intensidade × BloomIntensity) e só dos pixels acima do limiar; o padrão 8 quase não
	// pega nada nesta cena, e 1 pega os LEDs e o neon.
	S.LensFlareIntensity = Config.Liga(TEXT("lens_flare")) ? 1.0f : 0.0f;
	S.LensFlareThreshold = 1.0f;
	S.FilmGrainIntensity = Config.Liga(TEXT("film_grain")) ? 0.3f : 0.0f;
	S.BloomMethod = Config.Liga(TEXT("bloom_convolucao")) ? BM_FFT : BM_SOG;
	S.DynamicGlobalIlluminationMethod = Config.Liga(TEXT("ssgi")) ? EDynamicGlobalIlluminationMethod::ScreenSpace : EDynamicGlobalIlluminationMethod::None;
	const float ContrasteLocal = Config.Liga(TEXT("exposicao_local")) ? 0.8f : 1.0f;
	S.LocalExposureHighlightContrastScale = ContrasteLocal;
	S.LocalExposureShadowContrastScale = ContrasteLocal;
	// Exposição automática: o r.DefaultFeature.AutoExposure=False do projeto trava a faixa em 1 (SceneView.cpp,
	// StartFinalPostprocessSettings); com a chave ligada, a faixa volta ao padrão da engine (EV100 de -10 a 20).
	const bool bExposicaoAuto = Config.Liga(TEXT("exposicao_auto"));
	S.AutoExposureMethod = bExposicaoAuto ? AEM_Histogram : AEM_Manual;
	S.bOverride_AutoExposureMinBrightness = bExposicaoAuto;
	S.bOverride_AutoExposureMaxBrightness = bExposicaoAuto;
	S.AutoExposureMinBrightness = -10.0f;
	S.AutoExposureMaxBrightness = 20.0f;
	S.Sharpen = Config.Valor(TEXT("nitidez"));
	const float Ganho = Config.Valor(TEXT("ganho"));
	const float Gama = Config.Valor(TEXT("gama"));
	S.ColorGain = FVector4(Ganho, Ganho, Ganho, 1.0f);
	S.ColorGamma = FVector4(Gama, Gama, Gama, 1.0f);
	S.WhiteTemp = Config.Valor(TEXT("temperatura"));
	AtualizarCamera(0.f);

	// Estúdio desligado: some o estúdio com as luzes dele e a neblina, e entram o chão e as direcionais do app.
	Estudio->SetVisibility(bEstudio, true);
	if (ChaoSimples) ChaoSimples->SetVisibility(!bEstudio);
	if (FundoCinza) FundoCinza->SetVisibility(!bEstudio);
	for (UDirectionalLightComponent* D : Direcionais)
	{
		D->SetVisibility(!bEstudio);
		if (D == Direcionais[0]) D->SetCastShadows(Config.Liga(TEXT("sombras")));
	}

	// Escalabilidade primeiro: os grupos sg.* reescrevem cvars (sombras, neblina, AA) que as chaves abaixo ajustam.
	const TPair<const TCHAR*, const TCHAR*> Grupos[] = {
		{ TEXT("q_distancia"), TEXT("sg.ViewDistanceQuality") }, { TEXT("q_aa"), TEXT("sg.AntiAliasingQuality") },
		{ TEXT("q_sombras"), TEXT("sg.ShadowQuality") }, { TEXT("q_gi"), TEXT("sg.GlobalIlluminationQuality") },
		{ TEXT("q_reflexos"), TEXT("sg.ReflectionQuality") }, { TEXT("q_pos"), TEXT("sg.PostProcessQuality") },
		{ TEXT("q_texturas"), TEXT("sg.TextureQuality") }, { TEXT("q_efeitos"), TEXT("sg.EffectsQuality") },
		{ TEXT("q_sombreamento"), TEXT("sg.ShadingQuality") } };
	for (const auto& G : Grupos) Cvar(G.Value, FCString::Atoi(*Config.Escolha(G.Key)));
	Cvar(TEXT("r.Shadow.Virtual.Enable"), Config.Liga(TEXT("sombras_virtuais")) ? 1 : 0);
	const FString Filtro = Config.Escolha(TEXT("filtro_sombras"));
	const int32 Raios = Filtro == TEXT("duro") ? 0 : Filtro == TEXT("medio") ? 4 : 8;
	Cvar(TEXT("r.Shadow.Virtual.SMRT.RayCountLocal"), Raios);
	Cvar(TEXT("r.Shadow.Virtual.SMRT.RayCountDirectional"), Raios);
	Cvar(TEXT("r.ShadowQuality"), Filtro == TEXT("duro") ? 1 : Filtro == TEXT("medio") ? 3 : 5);
	Cvar(TEXT("r.SSR.Temporal"), Config.Liga(TEXT("ssr_alta_qualidade")) ? 1 : 0);
	Cvar(TEXT("t.MaxFPS"), FCString::Atoi(*Config.Escolha(TEXT("limite_fps"))));

	// AA, escalonador (TSR) e resolução. Com o TSR ligado ele é o AA; a resolução de entrada é a escala vezes a
	// do escalonador (Qualidade 67%, Desempenho 50%).
	const FString Escalonador = Config.Escolha(TEXT("escalonador"));
	const FString Aa = Config.Escolha(TEXT("aa"));
	const int32 Metodo = Escalonador != TEXT("nativo") ? 4 : Aa == TEXT("taa") ? 2 : Aa == TEXT("fxaa") ? 1 : 0;
	Cvar(TEXT("r.AntiAliasingMethod"), Metodo);
	const float FatorEscalonador = Escalonador == TEXT("qualidade") ? 0.667f : Escalonador == TEXT("desempenho") ? 0.5f : 1.0f;
	Cvar(TEXT("r.ScreenPercentage"), 100.0f * FCString::Atof(*Config.Escolha(TEXT("escala"))) * FatorEscalonador);
	Cvar(TEXT("r.VSync"), Config.Liga(TEXT("vsync")) ? 1 : 0);
}

void AE11Principal::DefinirCamera(const FString& Nome)
{
	// Os mesmos enquadramentos da Unity (PrincipalSorteio.DefinirCameraPorNome) e da Godot, em eixos do glTF.
	Vista = Nome;
	CamMovelT = -1.0;
	const double Meia = (NGlobos - 1) * 0.5 * E11::EspacamentoGlobosM;
	CamFovV = NGlobos <= 4 ? 45.0 : (NGlobos == 5 ? 51.0 : (NGlobos == 6 ? 55.0 : 58.0));
	const FVector G0 = PosicaoGloboGltf(0);
	if (Nome == TEXT("geral_frente"))
	{
		static const double Tab[7][5] = {
			{0.00, 1.12, -0.30, -0.26, 3.85}, {0.28, 1.02, 0, 0, 3.05}, {0.36, 1.02, 0, 0, 3.90}, {0.46, 1.02, 0, 0, 4.70},
			{0.56, 1.02, 0, 0, 5.25}, {0.68, 1.02, 0, 0, 5.56}, {0.90, 1.02, 0, 0, 5.50} };
		static const double Pitch[7] = { 0.10, 0.07, 0.07, 0.06, 0.06, 0.06, 0.04 };
		const double* L = Tab[NGlobos - 1];
		CamAlvo = FVector(L[0], L[1], L[2]); CamYaw = L[3]; CamPitch = Pitch[NGlobos - 1]; CamDistancia = L[4];
	}
	else if (Nome == TEXT("globo1_frontal"))
	{
		CamAlvo = FVector(G0.X, 0.84, 0.05); CamYaw = 0.0; CamPitch = 0.04; CamDistancia = 2.40; CamFovV = 45.0;
	}
	else if (Nome == TEXT("globo1_catraca"))
	{
		CamAlvo = FVector(G0.X, 0.80, 0.14); CamYaw = 1.40; CamPitch = 0.06; CamDistancia = 0.72; CamFovV = 40.0;
	}
	else if (Nome == TEXT("geral_movel"))
	{
		CamMovelT = 0.0;
		CamFovV = 45.0;
	}
	else
	{
		Vista = TEXT("geral_3_4");
		if (NGlobos <= 1)
		{
			CamAlvo = FVector(0.0, 0.98, 0.05); CamYaw = -0.35; CamPitch = 0.10; CamDistancia = 2.15;
		}
		else
		{
			CamAlvo = FVector(0.28 * NGlobos * 0.25, 1.00, 0.0); CamYaw = -0.45; CamPitch = 0.12;
			CamDistancia = FMath::Clamp(2.15 + Meia * 1.35, 2.6, 5.55);
		}
	}
	AtualizarCamera(0.f);
}

void AE11Principal::AtualizarCamera(float Dt)
{
	if (CamMovelT >= 0.0)
	{
		// geral_movel: passa em frente aos globos, indo e voltando a cada 20 s (TASK-RF-062).
		CamMovelT += Dt;
		const double MeiaLinha = FMath::Max(0.6, (NGlobos - 1) * 0.5 * E11::EspacamentoGlobosM);
		const double Fase = CamMovelT / 20.0 * UE_TWO_PI;
		CamAlvo = FVector(-MeiaLinha * FMath::Cos(Fase), 0.84, 0.0);
		CamYaw = -0.25 * FMath::Sin(Fase); CamPitch = 0.04; CamDistancia = 2.40;
	}
	const double Cp = FMath::Cos(CamPitch);
	FVector P = CamAlvo + FVector(FMath::Sin(CamYaw) * Cp, FMath::Sin(CamPitch), FMath::Cos(CamYaw) * Cp) * CamDistancia;
	const double RaioXz = FMath::Sqrt(P.X * P.X + P.Z * P.Z);
	if (RaioXz > 5.65)
	{
		P.X *= 5.65 / RaioXz;
		P.Z *= 5.65 / RaioXz;
	}
	P.Y = FMath::Clamp(P.Y, 0.08, 3.65);
	const FVector Olho = E11::Pos(P);
	Camera->SetWorldLocationAndRotation(Olho, (E11::Pos(CamAlvo) - Olho).Rotation());

	// O contrato dá o FOV vertical; o Unreal usa o horizontal da janela.
	FVector2D Tela(16, 9);
	if (GEngine && GEngine->GameViewport) GEngine->GameViewport->GetViewportSize(Tela);
	const double Aspecto = Tela.Y > 0 ? Tela.X / Tela.Y : 16.0 / 9.0;
	Camera->SetFieldOfView(FMath::RadiansToDegrees(2.0 * FMath::Atan(FMath::Tan(FMath::DegreesToRadians(CamFovV) * 0.5) * Aspecto)));
	// Foco (DOF): no alvo da câmera, o globo, a cada quadro; 0 desliga.
	PosProcesso->Settings.DepthOfFieldFocalDistance = Config.Liga(TEXT("dof")) ? (E11::Pos(CamAlvo) - Camera->GetComponentLocation()).Size() : 0.0f;
}

void AE11Principal::Tick(float Dt)
{
	Super::Tick(Dt);
	if (!MarcasMs.Contains(TEXT("primeiro_quadro"))) Marcar(TEXT("primeiro_quadro"));
	const double Agora = FPlatformTime::Seconds();
	const double DtRealMs = UltimoSegundos > 0.0 ? (Agora - UltimoSegundos) * 1000.0 : -1.0;
	UltimoSegundos = Agora;
	LerTeclas();
	const double TempoAntes = TempoS;
	if (bTocando) TempoS += Dt;
	if (bMedindo)
	{
		// Roteiro: troca de câmera a cada troca_de_camera_s, na ordem do contrato, em volta.
		const int32 Indice = FMath::FloorToInt(TempoS / TrocaCameraS) % RoteiroCameras.Num();
		if (Vista != RoteiroCameras[Indice]) DefinirCamera(RoteiroCameras[Indice]);
	}
	AtualizarCamera(Dt);

	bool bMudou = false;
	for (FE11Globo& G : Globos)
	{
		if (G.Slot >= NGlobos) continue;
		const double AntesFfi = FPlatformTime::Seconds();
		const double* Q = nn_quadro_em_slot(G.Slot, TempoS);
		if (bMedindo) Ffi.Add((FPlatformTime::Seconds() - AntesFfi) * 1e6);
		if (!Q || nn_quadro_len_slot(G.Slot) < static_cast<uint32>(E11::QuadroBolas + E11::BolasPorGlobo * E11::PorBola)) continue;
		if (!bTocando && FMath::Abs(G.QuadroAplicadoT - Q[0]) < 1e-9) continue;
		AplicarPecas(G, Q);
		AplicarBolas(G, Q);
		G.QuadroAplicadoT = Q[0];
		bMudou = true;
	}
	if (bMudou)
	{
		// Sem teleporte: a instância guarda a pose anterior e gera vetor de movimento (motion blur e TAA nas bolas).
		Bolas->BatchUpdateInstancesTransforms(0, TransformBolas, false, true, false);
	}

	if (bMedindo && DtRealMs >= 0.0) QuadroMedida(DtRealMs, TempoS - TempoAntes);
	if (bMedindo && TempoS >= RoteiroS) TerminarMedida();

	++Quadros;
	if (bMedirESair && !bMedindo && Quadros == 120) Medir();
	if (!CapturaArquivo.IsEmpty() && SairEmQuadros < 0 && Quadros > 60 && TempoS >= CapturaEmS)
	{
		FScreenshotRequest::RequestScreenshot(CapturaArquivo, bPainelVisivel, false);
		UE_LOG(LogE11, Display, TEXT("E11: captura em %s (t = %.2f s, %s)"), *CapturaArquivo, TempoS, *Vista);
		SairEmQuadros = Quadros + 10;
	}
	if (SairEmQuadros > 0 && Quadros >= SairEmQuadros)
	{
		if (APlayerController* PC = UGameplayStatics::GetPlayerController(this, 0)) PC->ConsoleCommand(TEXT("quit"));
	}
}

// ---------------------------------------------------------------------------------------------------------------
// Medida (Medir, Espaço): a rodada no registro v1, como a Godot (medida.gd) e o Bevy. Só grava quando o mantenedor
// aperta Medir; o arquivo vai a Saved/E11Medidas/ e, pelo node benchmark/registro.mjs gravar, a
// benchmark/resultados/unreal/desktop/ (o mesmo caminho do Bevy, sem servidor).
// ---------------------------------------------------------------------------------------------------------------

void AE11Principal::Marcar(const TCHAR* Marca)
{
	if (!MarcasMs.Contains(Marca)) MarcasMs.Add(Marca, E11Medida::Arred((FPlatformTime::Seconds() - GStartTime) * 1000.0, 0.1));
}

void AE11Principal::Medir()
{
	Reiniciar();
	for (TArray<double>* V : { &Intervalos, &Ffi, &PassosQuadro, &CpuMs, &CpuJogoMs, &CpuDesenhoMs, &GpuMs, &DrawCalls, &Primitivas }) V->Reset();
	PorCamera.Reset();
	bMudouNaRodada = false;
	InicioIso = FDateTime::UtcNow().ToString(TEXT("%Y-%m-%dT%H:%M:%SZ"));
	bMedindo = true;
	bTocando = true;
	TempoS = 0.0;
	DefinirCamera(RoteiroCameras[0]);
	ResultadoMedida = TEXT("medindo…");
}

void AE11Principal::QuadroMedida(double DtRealMs, double DtSimS)
{
	Intervalos.Add(DtRealMs);
	PorCamera.FindOrAdd(Vista).Add(DtRealMs);
	const double PassoHz = GloboCfg.IsValid() ? E11::Num(GloboCfg->GetObjectField(TEXT("simulacao")), TEXT("hz"), 240.0) : 240.0;
	PassosQuadro.Add(DtSimS * PassoHz);
	// Tempos do quadro anterior, como o stat unit: a CPU é a thread mais lenta (jogo ou desenho).
	CpuMs.Add(FPlatformTime::ToMilliseconds(FMath::Max(GGameThreadTime, GRenderThreadTime)));
	CpuJogoMs.Add(FPlatformTime::ToMilliseconds(GGameThreadTime));
	CpuDesenhoMs.Add(FPlatformTime::ToMilliseconds(GRenderThreadTime));
	GpuMs.Add(FPlatformTime::ToMilliseconds(RHIGetGPUFrameCycles(0)));
	DrawCalls.Add(GNumDrawCallsRHI[0]);
	Primitivas.Add(GNumPrimitivesDrawnRHI[0]);
	ResultadoMedida = FString::Printf(TEXT("medindo %.0f de %.0f s · %s"), TempoS, RoteiroS, *Vista);
}

TSharedRef<FJsonObject> AE11Principal::ConfiguracaoMedida(TSharedRef<FJsonObject> Ausentes) const
{
	TSharedRef<FJsonObject> C = MakeShared<FJsonObject>();
	C->SetNumberField(TEXT("versao_contrato"), PainelJson.IsValid() ? PainelJson->GetNumberField(TEXT("versao")) : 4);
	C->SetStringField(TEXT("preset"), Config.PresetOrigem());
	C->SetBoolField(TEXT("personalizado"), Config.Personalizado());
	TSharedRef<FJsonObject> Pedidos = MakeShared<FJsonObject>();
	for (const FE11Item& I : Config.Itens()) Pedidos->SetField(I.Id, Config.ValorJson(I.Id));
	C->SetObjectField(TEXT("efeitos_pedidos"), Pedidos);
	// O painel guarda o valor aplicado (o "melhor" já é o TAA; opção que a engine não tem cai na primeira dela).
	C->SetObjectField(TEXT("efeitos_efetivos"), Pedidos);
	TSharedRef<FJsonObject> Indisponiveis = MakeShared<FJsonObject>();
	static const TMap<FString, FString> Motivos = {
		{ TEXT("tvs_mesa"), TEXT("a imagem das TVs entra na onda 3 desta tarefa") },
		{ TEXT("camera_mesa"), TEXT("a câmera da mesa (CAM 2) entra na onda 3 desta tarefa") },
		{ TEXT("deband"), TEXT("fica no padrão do Unreal, sem chave (decisão do mantenedor de 19/12/2026)") },
		{ TEXT("nitidez_cas"), TEXT("o Sharpen do Unreal é uma máscara de borda no tonemapper, não o CAS; tem chave própria (nitidez)") },
		{ TEXT("brilho"), TEXT("o ColorGain do Unreal age antes do tonemapper; tem chave própria (ganho)") },
	};
	if (PainelJson.IsValid())
	{
		for (const TSharedPtr<FJsonValue>& V : PainelJson->GetArrayField(TEXT("configuracoes")))
		{
			const TSharedPtr<FJsonObject> Item = V->AsObject();
			const FString Id = Item->GetStringField(TEXT("id"));
			if (Config.Item(Id)) continue;
			bool bTem = true;
			const TSharedPtr<FJsonObject>* Tem = nullptr;
			if (Item->TryGetObjectField(TEXT("tem"), Tem)) (*Tem)->TryGetBoolField(TEXT("unreal"), bTem);
			const FString* Motivo = Motivos.Find(Id);
			Indisponiveis->SetStringField(Id, !bTem ? TEXT("o contrato marca que o Unreal não tem (tem.unreal)")
				: Motivo ? *Motivo : TEXT("sem equivalente no Unreal 5.9"));
		}
	}
	C->SetObjectField(TEXT("indisponiveis"), Indisponiveis);
	const IConsoleVariable* Percentual = IConsoleManager::Get().FindConsoleVariable(TEXT("r.ScreenPercentage"));
	C->SetNumberField(TEXT("escala_resolucao"), E11Medida::Arred(Percentual ? Percentual->GetFloat() / 100.0 : 1.0, 0.001));
	C->SetBoolField(TEXT("vsync"), Config.Liga(TEXT("vsync")));
	TSharedRef<FJsonObject> Carga = MakeShared<FJsonObject>();
	Carga->SetNumberField(TEXT("globos"), NGlobos);
	Carga->SetBoolField(TEXT("tvs"), false);
	Carga->SetBoolField(TEXT("placar"), false);
	Carga->SetBoolField(TEXT("som"), false);
	C->SetObjectField(TEXT("carga"), Carga);
	return C;
}

static FString LerSys(const char* Caminho)
{
	// O /sys e o /proc informam tamanho 4096 ou 0: o LoadFileToString do Unreal confia no tamanho e falha.
	FString Texto;
	if (FILE* F = fopen(Caminho, "r"))
	{
		char Buf[512];
		while (fgets(Buf, sizeof(Buf), F)) Texto += UTF8_TO_TCHAR(Buf);
		fclose(F);
	}
	return Texto.TrimStartAndEnd();
}

/** "Ubuntu 26.04.1 LTS (Linux 7.0.0-48-generic)", como o Bevy grava. */
static FString NomeDoSistema()
{
	FString Nome;
	TArray<FString> Linhas;
	LerSys("/etc/os-release").ParseIntoArrayLines(Linhas);
	for (const FString& L : Linhas)
	{
		if (L.StartsWith(TEXT("PRETTY_NAME="))) Nome = L.RightChop(12).TrimQuotes();
	}
	const FString Kernel = LerSys("/proc/sys/kernel/osrelease");
	if (Nome.IsEmpty()) return FPlatformMisc::GetOSVersion();
	return Kernel.IsEmpty() ? Nome : FString::Printf(TEXT("%s (Linux %s)"), *Nome, *Kernel);
}

void AE11Principal::TerminarMedida()
{
	bMedindo = false;
	TSharedRef<FJsonObject> Ausentes = MakeShared<FJsonObject>();
	auto Nulo = [&Ausentes](const FString& Caminho, const FString& Motivo)
	{
		Ausentes->SetStringField(Caminho, Motivo);
		return MakeShared<FJsonValueNull>();
	};
	auto Numeros = [](std::initializer_list<double> L)
	{
		TArray<TSharedPtr<FJsonValue>> A;
		for (double X : L) A.Add(MakeShared<FJsonValueNumber>(X));
		return A;
	};

	// Identificação.
	TSharedRef<FJsonObject> Id = MakeShared<FJsonObject>();
	Id->SetStringField(TEXT("engine"), TEXT("unreal"));
	Id->SetStringField(TEXT("versao_engine"), FEngineVersion::Current().ToString(EVersionComponent::Patch));
	Id->SetStringField(TEXT("linguagem"), TEXT("C++"));
	Id->SetStringField(TEXT("renderizador"), FString::Printf(TEXT("deferred (%s SM6)"), GDynamicRHI ? GDynamicRHI->GetName() : TEXT("?")));
	Id->SetStringField(TEXT("plataforma"), TEXT("desktop"));
	Id->SetField(TEXT("navegador"), MakeShared<FJsonValueNull>());
	Id->SetStringField(TEXT("tarefa"), TEXT("TASK-SPIKE-028"));
	Id->SetStringField(TEXT("inicio"), InicioIso);

	// Aparelho.
	TSharedRef<FJsonObject> Ap = MakeShared<FJsonObject>();
	const FString Placa = (LerSys("/sys/class/dmi/id/board_vendor") + TEXT(" ") + LerSys("/sys/class/dmi/id/board_name")).TrimStartAndEnd();
	Ap->SetField(TEXT("modelo"), Placa.IsEmpty() ? StaticCastSharedRef<FJsonValue>(Nulo(TEXT("aparelho.modelo"), TEXT("o sistema não deixou ler /sys/class/dmi/id")))
		: StaticCastSharedRef<FJsonValue>(MakeShared<FJsonValueString>(Placa)));
	Ap->SetStringField(TEXT("so"), NomeDoSistema());
	Ap->SetStringField(TEXT("cpu"), FPlatformMisc::GetCPUBrand().TrimStartAndEnd());
	Ap->SetNumberField(TEXT("nucleos"), FPlatformMisc::NumberOfCoresIncludingHyperthreads());
	Ap->SetNumberField(TEXT("ram_gb"), FPlatformMemory::GetConstants().TotalPhysicalGB);
	Ap->SetStringField(TEXT("gpu"), GRHIAdapterName);
	Ap->SetStringField(TEXT("driver"), GRHIAdapterUserDriverVersion);
	FDisplayMetrics Tela;
	FDisplayMetrics::RebuildDisplayMetrics(Tela);
	if (Tela.PrimaryDisplayWidth > 0) Ap->SetArrayField(TEXT("tela"), Numeros({ double(Tela.PrimaryDisplayWidth), double(Tela.PrimaryDisplayHeight) }));
	else Ap->SetField(TEXT("tela"), Nulo(TEXT("aparelho.tela"), TEXT("o Unreal não informou o tamanho do monitor principal")));
	Ap->SetField(TEXT("densidade_dpi"), Nulo(TEXT("aparelho.densidade_dpi"), TEXT("o Unreal no Linux só informa o fator de escala, não o tamanho físico da tela")));
	Ap->SetField(TEXT("atualizacao_hz"), Nulo(TEXT("aparelho.atualizacao_hz"), TEXT("o Unreal 5.9 não informa a taxa do monitor no Linux (SDL)")));
	FVector2D Janela(0, 0);
	if (GEngine && GEngine->GameViewport) GEngine->GameViewport->GetViewportSize(Janela);
	Ap->SetStringField(TEXT("orientacao"), Janela.Y > Janela.X ? TEXT("retrato") : TEXT("paisagem"));
	const IConsoleVariable* Percentual = IConsoleManager::Get().FindConsoleVariable(TEXT("r.ScreenPercentage"));
	const double Escala = Percentual ? Percentual->GetFloat() / 100.0 : 1.0;
	Ap->SetArrayField(TEXT("resolucao_desenho"), Numeros({ double(FMath::Max(1, FMath::RoundToInt(Janela.X * Escala))), double(FMath::Max(1, FMath::RoundToInt(Janela.Y * Escala))) }));
	Ap->SetField(TEXT("termico"), MakeShared<FJsonValueNull>());

	// Carregamento.
	TSharedRef<FJsonObject> Carga = MakeShared<FJsonObject>();
	TSharedRef<FJsonObject> Marcas = MakeShared<FJsonObject>();
	for (const TCHAR* M : { TEXT("engine_pronta"), TEXT("modelos_carregados"), TEXT("fisica_pronta"), TEXT("primeiro_quadro") })
	{
		if (const double* V = MarcasMs.Find(M)) Marcas->SetNumberField(M, *V);
		else Marcas->SetField(M, Nulo(FString(TEXT("carregamento.marcas_ms.")) + M, TEXT("a marca não foi registrada nesta sessão")));
	}
	Carga->SetObjectField(TEXT("marcas_ms"), Marcas);
	Carga->SetField(TEXT("pacote_bytes"), Nulo(TEXT("carregamento.pacote_bytes"), WITH_EDITOR
		? TEXT("rodando pelo editor (-game), sem pacote exportado") : TEXT("o pacote exportado ainda não é medido (onda 4)")));

	// Quadros.
	TSharedRef<FJsonObject> Qd = MakeShared<FJsonObject>();
	Qd->SetNumberField(TEXT("roteiro_s"), RoteiroS);
	Qd->SetObjectField(TEXT("total"), E11Medida::Estatisticas(Intervalos));
	TSharedRef<FJsonObject> Cams = MakeShared<FJsonObject>();
	for (const auto& Par : PorCamera) Cams->SetObjectField(Par.Key, E11Medida::Estatisticas(Par.Value));
	Qd->SetObjectField(TEXT("por_camera"), Cams);
	TArray<TSharedPtr<FJsonValue>> Serie;
	for (double X : Intervalos) Serie.Add(MakeShared<FJsonValueNumber>(E11Medida::Arred(X, 0.01)));
	Qd->SetArrayField(TEXT("serie_ms"), Serie);

	// Física: o nucleo_nativo calcula numa thread por globo; daqui saem custo, r, esperas e o digest.
	const TSharedPtr<FJsonObject> Sim = GloboCfg.IsValid() ? GloboCfg->GetObjectField(TEXT("simulacao")) : nullptr;
	const double PassoHz = Sim.IsValid() ? E11::Num(Sim, TEXT("hz"), 240.0) : 240.0;
	const int32 Subpassos = Sim.IsValid() ? static_cast<int32>(E11::Num(Sim, TEXT("subpassos"), 4.0)) : 4;
	const E11::FMetricasFisica M0 = E11::MetricasSlot(0);
	double CustoParede = 0.0, CustoSoma = 0.0;
	int64 Esperas = 0;
	TArray<TSharedPtr<FJsonValue>> GlobosReg;
	bool bDigestsOk = true;
	for (int32 K = 0; K < NGlobos; ++K)
	{
		const E11::FMetricasFisica Mk = E11::MetricasSlot(K);
		CustoParede = FMath::Max(CustoParede, Mk.CustoS);
		CustoSoma += Mk.CustoS;
		Esperas += Mk.Esperas;
		TSharedRef<FJsonObject> G = MakeShared<FJsonObject>();
		G->SetNumberField(TEXT("semente"), static_cast<double>(E11::SementeDoSlot(K)));
		G->SetField(TEXT("rpm"), MakeShared<FJsonValueNull>());
		const FString Digest = E11::DigestHex(nn_digest_final_slot(K));
		const FString Esperado = E11::DigestHex(nn_referencia_esperado(K));
		if (Digest.IsEmpty()) G->SetField(TEXT("digest"), Nulo(FString::Printf(TEXT("fisica.globos.%d.digest"), K), TEXT("a física ainda não tinha terminado o sorteio ao fim do roteiro")));
		else G->SetStringField(TEXT("digest"), Digest);
		if (Esperado.IsEmpty()) G->SetField(TEXT("digest_esperado"), Nulo(FString::Printf(TEXT("fisica.globos.%d.digest_esperado"), K), TEXT("o núcleo não tem caso de referência para este globo")));
		else G->SetStringField(TEXT("digest_esperado"), Esperado);
		bDigestsOk &= !Digest.IsEmpty() && Digest == Esperado;
		TArray<TSharedPtr<FJsonValue>> Sorteados;
		if (const double* Q = nn_quadro_em_slot(K, TempoS))
		{
			for (int32 I = 0; I < FMath::Clamp(static_cast<int32>(Q[7]), 0, 6); ++I) Sorteados.Add(MakeShared<FJsonValueNumber>(static_cast<int32>(Q[8 + I])));
		}
		G->SetArrayField(TEXT("numeros"), Sorteados);
		GlobosReg.Add(MakeShared<FJsonValueObject>(G));
	}
	const int64 Passos = FMath::RoundToInt64(M0.CalculadoS * PassoHz);
	TSharedRef<FJsonObject> Fis = MakeShared<FJsonObject>();
	Fis->SetNumberField(TEXT("passo_hz"), PassoHz);
	Fis->SetNumberField(TEXT("subpassos"), Subpassos);
	Fis->SetArrayField(TEXT("globos"), GlobosReg);
	Fis->SetNumberField(TEXT("passos"), static_cast<double>(Passos));
	Fis->SetNumberField(TEXT("subpassos_total"), static_cast<double>(Passos * Subpassos));
	if (Passos > 0)
	{
		TSharedRef<FJsonObject> Mp = MakeShared<FJsonObject>();
		Mp->SetNumberField(TEXT("medio"), E11Medida::Arred(CustoParede * 1000.0 / Passos, 0.0001));
		Mp->SetField(TEXT("pico"), Nulo(TEXT("fisica.ms_por_passo.pico"), TEXT("a física roda numa thread própria por globo e o nucleo_nativo só soma o custo: sai a média sem pico")));
		Fis->SetObjectField(TEXT("ms_por_passo"), Mp);
	}
	else Fis->SetField(TEXT("ms_por_passo"), Nulo(TEXT("fisica.ms_por_passo"), TEXT("nenhum passo calculado")));
	Fis->SetField(TEXT("passos_por_quadro"), E11Medida::MediaPico(PassosQuadro, 0.01));
	Fis->SetNumberField(TEXT("calculado_s"), E11Medida::Arred(M0.CalculadoS, 0.001));
	Fis->SetNumberField(TEXT("custo_s"), E11Medida::Arred(CustoParede, 0.001));
	Fis->SetNumberField(TEXT("r"), E11Medida::Arred(CustoParede / FMath::Max(0.001, M0.CalculadoS), 0.0001));
	Fis->SetNumberField(TEXT("esperas"), static_cast<double>(Esperas));

	// Ponte: o custo do nn_quadro_em_slot, medido em volta da chamada.
	TSharedRef<FJsonObject> Ponte = MakeShared<FJsonObject>();
	Ponte->SetStringField(TEXT("tipo"), TEXT("ffi"));
	Ponte->SetNumberField(TEXT("chamadas"), Ffi.Num());
	const TSharedPtr<FJsonValue> FfiMp = E11Medida::MediaPico(Ffi, 0.01);
	if (FfiMp->Type == EJson::Object)
	{
		Ponte->SetNumberField(TEXT("us_medio"), FfiMp->AsObject()->GetNumberField(TEXT("medio")));
		Ponte->SetNumberField(TEXT("us_pior"), FfiMp->AsObject()->GetNumberField(TEXT("pico")));
	}
	else
	{
		Ponte->SetField(TEXT("us_medio"), Nulo(TEXT("ponte.us_medio"), TEXT("nenhuma chamada medida")));
		Ponte->SetField(TEXT("us_pior"), Nulo(TEXT("ponte.us_pior"), TEXT("nenhuma chamada medida")));
	}

	// Render.
	TSharedRef<FJsonObject> Rd = MakeShared<FJsonObject>();
	Rd->SetField(TEXT("cpu_ms"), E11Medida::MediaPico(CpuMs, 0.01));
	bool bGpu = false;
	for (double X : GpuMs) bGpu |= X > 0.0;
	Rd->SetField(TEXT("gpu_ms"), bGpu ? E11Medida::MediaPico(GpuMs, 0.01)
		: StaticCastSharedRef<FJsonValue>(Nulo(TEXT("render.gpu_ms"), TEXT("o RHI não mediu o tempo de GPU (RHIGetGPUFrameCycles = 0)"))));
	bool bDraw = false;
	for (double X : DrawCalls) bDraw |= X > 0.0;
	Rd->SetField(TEXT("draw_calls"), bDraw ? E11Medida::MediaPico(DrawCalls, 0.1)
		: StaticCastSharedRef<FJsonValue>(Nulo(TEXT("render.draw_calls"), TEXT("o RHI não contou draw calls nesta configuração (GNumDrawCallsRHI = 0)"))));
	Rd->SetField(TEXT("triangulos"), bDraw ? E11Medida::MediaPico(Primitivas, 1.0)
		: StaticCastSharedRef<FJsonValue>(Nulo(TEXT("render.triangulos"), TEXT("o RHI não contou primitivas nesta configuração (GNumPrimitivesDrawnRHI = 0)"))));

	// Memória.
	TSharedRef<FJsonObject> Mem = MakeShared<FJsonObject>();
	const double Pico = E11Medida::PicoProcessoMb();
	if (Pico > 0.0) Mem->SetNumberField(TEXT("pico_processo_mb"), Pico);
	else Mem->SetField(TEXT("pico_processo_mb"), Nulo(TEXT("memoria.pico_processo_mb"), TEXT("o Unreal não informou o pico de memória física")));
	Mem->SetField(TEXT("video_mb"), Nulo(TEXT("memoria.video_mb"), TEXT("o RHI Vulkan do Unreal 5.9 não informa a memória de vídeo em uso de forma comparável")));
	Mem->SetField(TEXT("js_heap_mb"), Nulo(TEXT("memoria.js_heap_mb"), TEXT("só existe na web")));

	TSharedRef<FJsonObject> Extra = MakeShared<FJsonObject>();
	Extra->SetBoolField(TEXT("mudou_durante_a_rodada"), bMudouNaRodada);
	Extra->SetField(TEXT("cpu_jogo_ms"), E11Medida::MediaPico(CpuJogoMs, 0.01));
	Extra->SetField(TEXT("cpu_desenho_ms"), E11Medida::MediaPico(CpuDesenhoMs, 0.01));
	Extra->SetNumberField(TEXT("custo_cpu_soma_s"), E11Medida::Arred(CustoSoma, 0.001));
	Extra->SetStringField(TEXT("cpu_ms_e"), TEXT("a thread mais lenta do quadro anterior, jogo ou desenho (GGameThreadTime e GRenderThreadTime, como o stat unit)"));
	Extra->SetStringField(TEXT("gpu_ms_e"), TEXT("RHIGetGPUFrameCycles: o tempo de GPU do quadro anterior"));
	Extra->SetStringField(TEXT("draw_calls_e"), TEXT("GNumDrawCallsRHI e GNumPrimitivesDrawnRHI do quadro anterior, todos os passos (sombras inclusive)"));
	Extra->SetStringField(TEXT("passo_e"), TEXT("passos_por_quadro = tempo simulado do quadro × passo_hz, como o Bevy"));
	Extra->SetStringField(TEXT("efeitos_e"), TEXT("efeitos_pedidos e efeitos_efetivos são o mesmo mapa: o painel do Unreal guarda o valor aplicado; inclui as chaves só do Unreal"));
	Extra->SetStringField(TEXT("casos_de_referencia"), TEXT("o globo k roda o caso k de crates/nucleo_bolas/src/referencia.rs"));

	TSharedRef<FJsonObject> R = MakeShared<FJsonObject>();
	R->SetNumberField(TEXT("versao_esquema"), 1);
	R->SetObjectField(TEXT("identificacao"), Id);
	R->SetObjectField(TEXT("aparelho"), Ap);
	R->SetObjectField(TEXT("configuracao"), ConfiguracaoMedida(Ausentes));
	R->SetObjectField(TEXT("carregamento"), Carga);
	R->SetObjectField(TEXT("quadros"), Qd);
	R->SetObjectField(TEXT("fisica"), Fis);
	R->SetObjectField(TEXT("ponte"), Ponte);
	R->SetObjectField(TEXT("render"), Rd);
	R->SetObjectField(TEXT("memoria"), Mem);
	R->SetObjectField(TEXT("ausentes"), Ausentes);
	R->SetObjectField(TEXT("extra"), Extra);

	const TSharedPtr<FJsonObject> Total = Qd->GetObjectField(TEXT("total"));
	ResultadoMedida = FString::Printf(TEXT("%s · %.1f FPS (1%% baixo %.1f, pior %.2f ms) · r %.3f · digest %s"),
		*Config.RotuloPreset(), Total->GetNumberField(TEXT("fps_medio")), Total->GetNumberField(TEXT("fps_1pct_baixo")),
		Total->GetNumberField(TEXT("pior_quadro_ms")), Fis->GetNumberField(TEXT("r")), bDigestsOk ? TEXT("ok") : TEXT("DIFERENTE"));
	const FString Nome = FString::Printf(TEXT("%s--unreal-desktop-%s%s.json"), *InicioIso.Replace(TEXT(":"), TEXT("-")),
		*Config.PresetOrigem(), Config.Personalizado() ? TEXT("-personalizado") : TEXT(""));
	ResultadoMedida += TEXT("\n") + GravarMedida(R, Nome);
	UE_LOG(LogE11, Display, TEXT("E11: medida: %s"), *ResultadoMedida);
	if (bMedirESair)
	{
		if (APlayerController* PC = UGameplayStatics::GetPlayerController(this, 0)) PC->ConsoleCommand(TEXT("quit"));
	}
}

FString AE11Principal::GravarMedida(const TSharedRef<FJsonObject>& Registro, const FString& Nome)
{
	FString Texto;
	FJsonSerializer::Serialize(Registro, TJsonWriterFactory<>::Create(&Texto));
	const FString Local = FPaths::ConvertRelativePathToFull(FPaths::ProjectSavedDir() / TEXT("E11Medidas") / Nome);
	if (!FFileHelper::SaveStringToFile(Texto, *Local, FFileHelper::EEncodingOptions::ForceUTF8WithoutBOM))
	{
		return TEXT("não consegui gravar ") + Local;
	}
	// Sem servidor, como o Bevy: o registro.mjs valida, grava em benchmark/resultados/ e refaz o índice.
	// -medida_resultados=<pasta> desvia para outra pasta (BENCHMARK_RESULTADOS), para testar sem tocar nos resultados.
	const FString Registro_mjs = FPaths::ConvertRelativePathToFull(FPaths::ProjectDir() / TEXT("../../../registro.mjs"));
	if (!FPaths::FileExists(Registro_mjs)) return TEXT("ficou em ") + Local + TEXT(" (registro.mjs não encontrado)");
	FString Pasta;
	if (FParse::Value(FCommandLine::Get(), TEXT("medida_resultados="), Pasta)) FPlatformMisc::SetEnvironmentVar(TEXT("BENCHMARK_RESULTADOS"), *Pasta);
	int32 Codigo = -1;
	FString Saida, Erro;
	FPlatformProcess::ExecProcess(TEXT("/usr/bin/env"), *FString::Printf(TEXT("node \"%s\" gravar \"%s\""), *Registro_mjs, *Local), &Codigo, &Saida, &Erro);
	if (Codigo == 0) return TEXT("gravada em ") + Saida.TrimStartAndEnd();
	return FString::Printf(TEXT("recusada pelo registro (%d): %s\nficou em %s"), Codigo, *(Erro + Saida).Left(400).TrimStartAndEnd(), *Local);
}

void AE11Principal::MontarHudMedida()
{
	if (!GEngine || !GEngine->GameViewport) return;
	// O cartão do benchmark do Bevy: título, situação da rodada e os botões Medir e Reiniciar (sem foco).
	auto Botao = [](const TCHAR* Texto, TFunction<void()> Faz)
	{
		return SNew(SButton).IsFocusable(false).ButtonColorAndOpacity(FLinearColor(0.08f, 0.12f, 0.22f))
			.OnClicked(FOnClicked::CreateLambda([Faz] { Faz(); return FReply::Handled(); }))
			[SNew(STextBlock).Text(FText::FromString(Texto)).ColorAndOpacity(FLinearColor::White)];
	};
	HudMedida = SNew(SBox).HAlign(HAlign_Center).VAlign(VAlign_Top).Padding(FMargin(0.f, 16.f))
	[
		SNew(SBorder).BorderImage(FCoreStyle::Get().GetBrush("WhiteBrush"))
		.BorderBackgroundColor(FLinearColor(0.012f, 0.018f, 0.04f, 0.86f)).Padding(12.f)
		[
			SNew(SVerticalBox)
			+ SVerticalBox::Slot().AutoHeight()
			[
				SNew(STextBlock).Text(FText::FromString(TEXT("BENCHMARK DE ENGINES"))).ColorAndOpacity(FLinearColor(1.f, 0.55f, 0.1f))
			]
			+ SVerticalBox::Slot().AutoHeight().Padding(0, 4)
			[
				SNew(STextBlock).ColorAndOpacity(FLinearColor::White)
				.Text(TAttribute<FText>::CreateLambda([this]
				{
					return FText::FromString(FString::Printf(TEXT("%d globo(s) · %s\n%s"), NGlobos, *Config.RotuloPreset(), *ResultadoMedida));
				}))
			]
			+ SVerticalBox::Slot().AutoHeight().Padding(0, 4, 0, 0)
			[
				SNew(SHorizontalBox)
				+ SHorizontalBox::Slot().AutoWidth().Padding(0, 0, 8, 0)[Botao(TEXT("Medir [Espaço]"), [this] { Medir(); })]
				+ SHorizontalBox::Slot().AutoWidth()[Botao(TEXT("Reiniciar [R]"), [this] { Reiniciar(); })]
			]
		]
	];
	GEngine->GameViewport->AddViewportWidgetContent(HudMedida.ToSharedRef(), 9);
}
