// E11 · TASK-SPIKE-028: a interface do sorteio em Slate (sem asset de UMG), como a do Bevy e a da Godot: barra
// superior, placar (1 globo embaixo; vários, uma coluna de cartões G1..G7), atalhos [K], info [I] e desempenho [F].
#pragma once

#include "CoreMinimal.h"
#include "Widgets/SCompoundWidget.h"

struct FSlateBrush;

/** O que o placar mostra de um globo (src/sorteio/placar_tv.rs). */
struct FE11GloboUi
{
	int32 Estado = 0;
	/** Bolas já na caixa coletora (y < 0,689 m), na ordem do sorteio. */
	TArray<int32> Confirmadas;
	/** Bola sorteada ainda na catraca ou na calha (0 se não há). */
	int32 EmExibicao = 0;
	uint64 Semente = 0;
};

/** Estado da interface: o AE11Principal preenche a cada quadro e a interface só lê. */
struct FE11EstadoUi
{
	int32 NGlobos = 1;
	int32 GloboFocado = 0;
	TArray<FE11GloboUi> Globos;
	/** Cor de cada final de número (bola.json -> cores_da_bola.paleta_por_final), em linear. */
	TArray<FLinearColor> Paleta;
	FString Preset, Vista, Tema;
	bool bTocando = false, bPausado = false, bMedindo = false;
	double EscalaTempo = 1.0, TempoS = 0.0;
	double Fps = 0.0, QuadroMs = 0.0, CpuMs = 0.0, GpuMs = 0.0, DrawCalls = 0.0, Triangulos = 0.0;
	/** Linhas do Info [I] (engine, RHI, GPU, CPU, resolução). */
	FString Info;
	bool bMusica = true;
	double VolumeDb = -10.0;
	bool bPlacar = true, bAtalhos = false, bInfo = false, bDesempenho = false;
};

class SE11Interface : public SCompoundWidget
{
public:
	SLATE_BEGIN_ARGS(SE11Interface) {}
		SLATE_ARGUMENT(TSharedPtr<FE11EstadoUi>, Estado)
		/** Ações dos botões: "atalhos", "painel", "info", "desempenho", "musica", "foco:<k>". */
		SLATE_ARGUMENT(TFunction<void(const FString&)>, Acao)
	SLATE_END_ARGS()

	void Construct(const FArguments& Args);

private:
	TSharedRef<SWidget> BarraSuperior();
	TSharedRef<SWidget> Placar1Globo();
	TSharedRef<SWidget> ColunaGlobos();
	TSharedRef<SWidget> CartaoAtalhos();
	TSharedRef<SWidget> CartaoInfo();
	TSharedRef<SWidget> CartaoDesempenho();
	/** Esfera 2D do placar: vazia mostra o índice do slot; cheia, a cor do final e o número centralizado. */
	TSharedRef<SWidget> Esfera(TFunction<int32()> Numero, int32 Indice, float Tamanho);
	const FSlateBrush* Circulo(float Tamanho);
	const FSlateBrush* Cantos(float Raio);

	TSharedPtr<FE11EstadoUi> E;
	TFunction<void(const FString&)> Acao;
	TMap<int32, TSharedPtr<FSlateBrush>> Brushes;
};
