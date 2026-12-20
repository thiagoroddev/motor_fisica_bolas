// E11 · TASK-SPIKE-028: o painel [G] (contrato benchmark/contrato/painel.json) e o estado das chaves.
#pragma once

#include "CoreMinimal.h"
#include "Widgets/SCompoundWidget.h"

/** Uma chave do contrato, como o painel.json a descreve. */
struct FE11Item
{
	FString Id;
	FString Rotulo;
	FString Grupo;
	FString Tipo; // liga, escolha, valor
	TArray<TPair<FString, FString>> Opcoes; // escolha: id -> rótulo, na ordem do contrato
	double Min = 0.0, Max = 1.0, Passo = 0.1;
};

/**
 * Valores das chaves. As de valor (forças, exposição) ficam guardadas por tema, para o mantenedor calibrar
 * o claro e o escuro cada um no seu ponto; liga e escolha valem para os dois. Grava em Saved/E11Painel.json.
 */
class FE11Config
{
public:
	/**
	 * Lê o painel.json e mantém só as chaves com tem.unreal = true que esta engine já liga (Implementadas), na
	 * ordem do contrato. As opções de cada escolha vêm de opcoes (ou opcoes_por_engine.unreal), sem as que
	 * opcoes_tem marca como ausentes no Unreal.
	 */
	void Carregar(const TSharedPtr<class FJsonObject>& Painel, const TArray<FString>& Implementadas);
	/** Padrão próprio do Unreal para os dois temas (ex.: a rugosidade do piso do glTF). */
	void FixarPadrao(const FString& Id, double Valor) { PadraoFixo.Add(Id, Valor); }
	/** A calibração do Unreal num tema (contrato: calibracao.unreal.<tema>: base, ajuste e cena). */
	TSharedPtr<class FJsonObject> Calibracao(const FString& Tema) const;

	const TArray<FE11Item>& Itens() const { return ItensLidos; }
	const TArray<TPair<FString, FString>>& Grupos() const { return GruposLidos; }
	const FE11Item* Item(const FString& Id) const;

	bool Liga(const FString& Id) const;
	FString Escolha(const FString& Id) const;
	double Valor(const FString& Id) const;
	FString Tema() const { return Escolha(TEXT("tema")); }

	void Alternar(const FString& Id);
	void Ciclar(const FString& Id, int32 Passo);
	void Somar(const FString& Id, int32 Passos);
	/**
	 * Aplica um preset do contrato (minima, media, alta): fixa todas as chaves (presets_regras: nada fica como
	 * estava). "padrao" volta ao padrão do Unreal; "melhor" é o aa_melhor.unreal do contrato (TAA). Mexer em qualquer chave depois marca o Personalizado.
	 */
	void AplicarPreset(const FString& Id);
	/** O mesmo, sem gravar (argumento -preset= das capturas). */
	void PresetSemGravar(const FString& Id);
	/** Presets do contrato, na ordem: id -> rótulo. */
	TArray<TPair<FString, FString>> Presets() const;
	FString PresetOrigem() const { const FString* P = Valores.Find(TEXT("_preset")); return P ? *P : TEXT("alta"); }
	bool Personalizado() const { const FString* P = Valores.Find(TEXT("_personalizado")); return P && *P == TEXT("1"); }
	/** "MÉDIA" ou "PERSONALIZ. (MÉDIA)", como o painel do Bevy (FText::ToUpper: o FString não sobe acento). */
	FString RotuloPreset() const;
	/** Valor da chave como o registro v1 grava (bool, número ou texto). */
	TSharedPtr<class FJsonValue> ValorJson(const FString& Id) const;
	/** Para argumentos de linha de comando (captura): muda o valor sem gravar. */
	void Definir(const FString& Id, const FString& Valor) { Valores.Add(Chave(Id), Valor); }

	void Salvar() const;

private:
	FString Chave(const FString& Id) const;
	double Padrao(const FE11Item& I, const FString& Tema) const;
	void MarcarPersonalizado() { Valores.Add(TEXT("_personalizado"), TEXT("1")); }

	TArray<FE11Item> ItensLidos;
	TArray<TPair<FString, FString>> GruposLidos;
	TMap<FString, FString> Valores;
	TMap<FString, double> PadraoFixo;
	TMap<FString, FString> PadraoTexto;
	TSharedPtr<class FJsonObject> Contrato;
};

/** O painel em Slate: grupos do contrato, ON/OFF, opção que cicla e − valor +. Sem asset de UMG. */
class SE11Painel : public SCompoundWidget
{
public:
	SLATE_BEGIN_ARGS(SE11Painel) {}
		SLATE_ARGUMENT(FE11Config*, Config)
	SLATE_END_ARGS()

	void Construct(const FArguments& Args, TFunction<void(const FString&)> InAoMudar);

private:
	TSharedRef<SWidget> Controle(const FE11Item& Item);
	void Mudou(const FString& Id);

	FE11Config* Config = nullptr;
	TFunction<void(const FString&)> AoMudar;
};
