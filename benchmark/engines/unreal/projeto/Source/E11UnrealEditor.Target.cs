using UnrealBuildTool;

public class E11UnrealEditorTarget : TargetRules
{
	public E11UnrealEditorTarget(TargetInfo Target) : base(Target)
	{
		Type = TargetType.Editor;
		DefaultBuildSettings = BuildSettingsVersion.Latest;
		IncludeOrderVersion = EngineIncludeOrderVersion.Latest;
		ExtraModuleNames.AddRange(new[] { "E11Unreal", "E11Shaders" });
	}
}
