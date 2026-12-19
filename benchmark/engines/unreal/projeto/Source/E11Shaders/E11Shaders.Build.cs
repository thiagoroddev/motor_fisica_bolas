using UnrealBuildTool;

// Mapeia /E11 para projeto/Shaders, para o nó Custom do material da bola incluir "/E11/BolaSDF.ush".
// Módulo à parte porque o mapeamento tem de existir antes da compilação de shaders (PostConfigInit), e o
// módulo do jogo carrega depois.
public class E11Shaders : ModuleRules
{
	public E11Shaders(ReadOnlyTargetRules Target) : base(Target)
	{
		PCHUsage = PCHUsageMode.UseExplicitOrSharedPCHs;
		PrivateDependencyModuleNames.AddRange(new[] { "Core", "Projects", "RenderCore" });
	}
}
