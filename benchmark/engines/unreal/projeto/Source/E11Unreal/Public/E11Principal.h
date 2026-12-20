// E11 · TASK-SPIKE-028: o sorteio no Unreal (cena, globos, bolas instanciadas, câmera, Espaço e R).
#pragma once

#include "CoreMinimal.h"
#include "E11Cena.h"
#include "E11Painel.h"
#include "E11Interface.h"
#include "GameFramework/Actor.h"
#include "E11Principal.generated.h"

class UCameraComponent;
class UExponentialHeightFogComponent;
class UInstancedStaticMeshComponent;
class ULocalLightComponent;
class UMaterialInstanceDynamic;
class UMaterialInterface;
class UPostProcessComponent;
class USkyLightComponent;
class UDirectionalLightComponent;
class USceneComponent;
class UStaticMesh;
class UStaticMeshComponent;
class UAudioComponent;
class USoundBase;
class USceneCaptureComponent2D;
class UTextureRenderTarget2D;

/** Um globo (slot da física): raiz, peças animadas e a pose original de cada uma (eixos do glTF). */
struct FE11Globo
{
	int32 Slot = 0;
	USceneComponent* Raiz = nullptr;
	TMap<FString, USceneComponent*> Pecas;
	TMap<FString, E11::FNoGltf> Originais;
	double QuadroAplicadoT = -1.0;
	/** TV da mesa: a tela (malha tv_mesa_tela), o material do glTF (TV desligada), o unlit e a tela 2D. */
	TArray<UStaticMeshComponent*> Telas;
	UMaterialInterface* MatTvDesligada = nullptr;
	UMaterialInstanceDynamic* MatTv = nullptr;
	UTextureRenderTarget2D* Tv2d = nullptr;
	int32 NumeroTv = -2;
	int32 SorteadoAnt = 0;
	int32 Estado = 0;
	/** Bola na catraca ou na calha (estados 4 a 6) mais a cauda de 0,65 s: a TV mostra a CAM 2. */
	double CaudaS = 0.0;
	bool bCapturando = false;
	bool bAoVivo = false;
	/** CAM 2 da mesa deste globo (como o Bevy: uma por globo; 480 × 300 no G1, 320 × 200 nos outros). */
	USceneCaptureComponent2D* Cam2 = nullptr;
	UTextureRenderTarget2D* Cam2Rt = nullptr;
	bool bCam2Ativa = false;
};

/** Uma luz do cena.json e o que o painel precisa dela: papel, intensidade de base e se faz sombra. */
struct FE11Luz
{
	ULocalLightComponent* Luz = nullptr;
	FString Nome;
	FString Papel; // essencial, area, show
	double Base = 0.0;
	bool bSombra = false;
};

UCLASS()
class AE11Principal : public AActor
{
	GENERATED_BODY()

public:
	AE11Principal();

	virtual void BeginPlay() override;
	virtual void EndPlay(const EEndPlayReason::Type Motivo) override;
	virtual void Tick(float Dt) override;

	/** Espaço (Medir): o sorteio do início, a câmera no roteiro de 70 s e a medida até o fim dele. */
	void Medir();
	/** Anda o sorteio sem medir (capturas e diagnóstico, -iniciar). */
	void Iniciar();
	/** R: volta ao estado inicial e descarta a rodada em curso. */
	void Reiniciar();
	/** Câmeras do contrato v4 pelo nome (geral_3_4, geral_frente, globo1_frontal, globo1_catraca, geral_movel). */
	void DefinirCamera(const FString& Nome);

private:
	void MontarHierarquia(const TArray<E11::FNoGltf>& Nos, const TSharedPtr<FJsonObject>& Malhas,
		USceneComponent* Pai, TMap<FString, USceneComponent*>* Saida, TMap<FString, E11::FNoGltf>* Originais);
	FString PapelDaMalha(const FString& Nome, const FString& Pai) const;
	UMaterialInterface* MaterialFisico(UMaterialInterface* Original, const FString& Papel);
	void MontarLuzes();
	void MontarPosProcesso();
	void MontarBolas();
	void SincronizarGlobos(int32 N);
	void AplicarPecas(FE11Globo& G, const double* Q);
	void AplicarBolas(const FE11Globo& G, const double* Q);
	void AtualizarCamera(float Dt);
	FVector PosicaoGloboGltf(int32 Slot) const;
	void LerTeclas();
	void MontarPainel();
	void MostrarPainel(bool bMostrar);
	/** Leva os valores do painel à cena: luzes por papel, IBL, neblina, emissivos e exposição. */
	void AplicarConfig();
	void AplicarPreset(const FString& Id);
	/** TVs da mesa e CAM 2 (src/sorteio/placar_tv.rs): tela 2D por número e a câmera da mesa na captura ou no [V]. */
	void PrepararTv(FE11Globo& G);
	void DesenharTv2d(FE11Globo& G, int32 Numero);
	void EventosDoGlobo(FE11Globo& G, const double* Q, float Dt);
	void AtualizarCam2(float Dt);
	void AplicarTvs();
	/** Grupo de câmeras em uso (F1: globo 1; 0: visão geral) e o X que troca dentro dele. */
	void CameraDoGrupo(const TArray<FString>& Grupo, int32 Passo);
	/** Q e E: um globo a mais ou a menos, fora da rodada. */
	void MudarGlobos(int32 Delta);
	bool SlotsProntos() const;
	/** Câmera livre fora da rodada: A/D giram, setas movem o alvo, roda aproxima, botão direito orbita. */
	void CameraLivre(APlayerController* PC, float Dt);

	// Medida (E11Principal.cpp, seção Medida; contas em E11Medida.cpp).
	void MontarHudMedida();
	/** Barra superior, placar, atalhos [K], info [I] e desempenho [F] (E11Interface.cpp). */
	void MontarInterface();
	void AtualizarInterface(double DtRealMs);
	void AcaoInterface(const FString& Id);
	/** H e F10: esconde toda a interface; N: o cartão do benchmark. */
	void AplicarVisibilidadeUi();
	/** Trilha em laço e os três efeitos (início, captura, conclusão), como o Bevy; M liga e desliga, - e + volume. */
	void MontarAudio();
	void AplicarAudio();
	void TocarEfeito(USoundBase* Som);
	void QuadroMedida(double DtRealMs, double DtSimS);
	void TerminarMedida();
	FString GravarMedida(const TSharedRef<FJsonObject>& Registro, const FString& Nome);
	void Marcar(const TCHAR* Marca);
	TSharedRef<FJsonObject> ConfiguracaoMedida(TSharedRef<FJsonObject> Ausentes) const;

	UPROPERTY() TObjectPtr<USceneComponent> Raiz;
	UPROPERTY() TObjectPtr<USceneComponent> Estudio;
	UPROPERTY() TObjectPtr<UCameraComponent> Camera;
	UPROPERTY() TObjectPtr<UPostProcessComponent> PosProcesso;
	UPROPERTY() TObjectPtr<UInstancedStaticMeshComponent> Bolas;
	/** Segura os objetos de FE11Globo (render targets e materiais das TVs) contra o coletor. */
	UPROPERTY() TArray<TObjectPtr<UObject>> ObjetosTv;
	bool bCam2Manual = false;
	int32 GloboFocado = 0;

	/** Um material dinâmico por (material do glTF, papel): o mesmo material segue compartilhado. */
	UPROPERTY() TMap<FString, TObjectPtr<UMaterialInstanceDynamic>> MateriaisFisicos;
	/** Ganho do emissivo sobre o do Bevy (1 = a semântica do Bevy); -emissivo=<g> até virar chave do painel. */
	double GanhoEmissivo = 1.0;
	/** Emissivo de base de cada material dinâmico (mesma chave), já dividido pela exposição. */
	TMap<FString, float> EmissivoBase;
	/** Luzes do cena.json; a lista UPROPERTY segura as referências, FE11Luz guarda os dados do painel. */
	UPROPERTY() TArray<TObjectPtr<ULocalLightComponent>> LuzesCena;
	TArray<FE11Luz> Luzes;
	UPROPERTY() TObjectPtr<USkyLightComponent> Ceu;
	double CeuBase = 160.0;
	/** Neblina volumétrica dos feixes de show (cena.json -> neblina). */
	UPROPERTY() TObjectPtr<UExponentialHeightFogComponent> Neblina;
	/** Modo só chão (chave Estúdio desligada): o chão fosco e as duas direcionais do app (src/sorteio/mod.rs). */
	UPROPERTY() TObjectPtr<UStaticMeshComponent> ChaoSimples;
	/** Fundo cinza do modo só chão (o clear_color do app): neblina que só alcança o que está a mais de 1 km. */
	UPROPERTY() TObjectPtr<UExponentialHeightFogComponent> FundoCinza;
	UPROPERTY() TArray<TObjectPtr<UDirectionalLightComponent>> Direcionais;
	double NeblinaBase = 0.1284;
	double NeblinaLuz = 10.5;

	/** Painel [G]: valores das chaves (gravados em Saved/E11Painel.json) e o widget. */
	FE11Config Config;
	TSharedPtr<SE11Painel> Painel;
	TSharedPtr<SWidget> PainelHost;
	bool bPainelVisivel = false;
	/** cena.json -> exposicao.fator_linear: 1 / (1,2 * 2^EV100). */
	double FatorExposicao = 0.001002;
	/** Ganho do fundo cinza do modo só chão: 2 dá (57, 65, 79) na tela contra (56, 61, 71) do app (medido em 19/12/2026). */
	double FundoGanho = 2.0;

	TSharedPtr<FJsonObject> Cena;
	TSharedPtr<FJsonObject> Bola;
	TArray<E11::FNoGltf> NosGlobo;
	TSharedPtr<FJsonObject> MalhasGlobo;
	TArray<FE11Globo> Globos;
	TArray<FTransform> TransformBolas;
	double EscalaEsfera = 1.0;

	int32 NGlobos = 1;
	bool bTocando = false;
	/** Medir e Iniciar esperam todos os slots calcularem o bloco inicial (0,25 s) antes de largar o relógio. */
	bool bPsosLogados = false;
	bool bContandoQuadros = false;
	bool bCapturaParada = false;
	double TempoRealS = 0.0;
	void Sair();
	bool bEsperandoBloco = false;
	bool bPausado = false;
	/** C: câmera lenta (0,25×), fora da rodada. */
	double EscalaTempo = 1.0;
	double TempoS = 0.0;

	// Câmera em órbita (eixos do glTF), como a Unity e a Godot.
	FString Vista = TEXT("geral_3_4");
	FVector CamAlvo = FVector(0, 0.98, 0.05);
	double CamYaw = -0.35, CamPitch = 0.10, CamDistancia = 2.15, CamFovV = 45.0;
	double CamMovelT = -1.0;

	// Captura de tela por argumento (-captura=<png> -captura_em=<s>): para a inspeção das imagens.
	FString CapturaArquivo;
	double CapturaEmS = 0.0;
	int32 Quadros = 0;
	int32 SairEmQuadros = -1;

	// Medida da rodada (registro v1).
	TSharedPtr<FJsonObject> PainelJson;
	TSharedPtr<FJsonObject> GloboCfg;
	bool bMedindo = false;
	/** Alguma chave mudou durante a rodada (vai ao extra do registro). */
	bool bMudouNaRodada = false;
	/** -medir: começa a medir sozinho e fecha ao gravar (diagnóstico, como o --medir da Godot). */
	bool bMedirESair = false;
	double RoteiroS = 70.0, TrocaCameraS = 10.0;
	TArray<FString> RoteiroCameras;
	FString InicioIso;
	double UltimoSegundos = -1.0;
	TArray<double> Intervalos, Ffi, PassosQuadro, CpuMs, CpuJogoMs, CpuDesenhoMs, GpuMs, DrawCalls, Primitivas;
	TMap<FString, TArray<double>> PorCamera;
	double FfiUsQuadro = 0.0;
	TMap<FString, double> MarcasMs;
	FString ResultadoMedida = TEXT("Espaço mede 70 s · R reinicia · 1/2/3 Mínima/Média/Alta");
	TSharedPtr<class SWidget> HudMedida;
	TSharedPtr<FE11EstadoUi> Ui;
	TSharedPtr<SWidget> InterfaceHost;
	bool bUiOculta = false;
	bool bBenchmarkVisivel = true;
	double QuadroSuaveMs = 0.0;
	UPROPERTY() TObjectPtr<UAudioComponent> Musica;
	UPROPERTY() TObjectPtr<USoundBase> SomInicio;
	UPROPERTY() TObjectPtr<USoundBase> SomCaptura;
	UPROPERTY() TObjectPtr<USoundBase> SomConclusao;
	bool bConclusaoTocada = false;
	double VolumeAplicadoDb = 1.0;
	bool bMusicaAplicada = false;
	int32 IndiceCameraGrupo = 0;
	TArray<FString> GrupoCameras;
};
