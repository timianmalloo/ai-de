using System.Reflection;
using System.Runtime.Versioning;

namespace AiDe.Core.Tests;

public sealed class WindowsTestLaneTests
{
    [Fact]
    public void WindowsOnlyTests_UseTheWindowsCiLane()
    {
        var misrouted = typeof(WindowsTestLaneTests).Assembly.GetTypes()
            .SelectMany(type => type.GetMethods(BindingFlags.Public | BindingFlags.Instance
                | BindingFlags.Static | BindingFlags.DeclaredOnly)
                .Where(method => method.IsDefined(typeof(FactAttribute))
                    && (IsWindowsOnly(type) || IsWindowsOnly(method))
                    && !HasWindowsTrait(type) && !HasWindowsTrait(method))
                .Select(method => $"{type.FullName}.{method.Name}"))
            .Order(StringComparer.Ordinal)
            .ToArray();

        Assert.Empty(misrouted);
    }

    private static bool IsWindowsOnly(MemberInfo member) =>
        member.GetCustomAttributes<SupportedOSPlatformAttribute>()
            .Any(attribute => attribute.PlatformName == "windows");

    private static bool HasWindowsTrait(MemberInfo member) =>
        member.GetCustomAttributesData()
            .Any(attribute => attribute.AttributeType == typeof(TraitAttribute)
                && attribute.ConstructorArguments is [{ Value: "Platform" }, { Value: "Windows" }]);
}
