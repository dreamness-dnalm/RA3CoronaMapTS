using Ra3NewWorld.Infrastructure;
using System.Text.Json;

if (args.Length != 4) throw new ArgumentException("MAP_COPY.ra3msln WB_ROOT MOD.skudef OUTPUT_DIR");
if (!File.Exists(Path.Combine(AppContext.BaseDirectory, "RA3GlyphCache.dll")) ||
    !Directory.Exists(args[1]) || !File.Exists(args[2]))
{
    Console.Error.WriteLine("Missing RA3GlyphCache.dll, WB root or mod configuration; resource status unknown.");
    return 1;
}
var map = MapProjectStore.Load(Path.GetFullPath(args[0]));
Console.WriteLine(map.GameEnvironment);
Directory.CreateDirectory(args[3]);
foreach (var layer in new[] { "wb", "mod" })
{
    var resources = new WorldBuilderResources();
    resources.Load(args[1], modConfig: layer == "mod" ? args[2] : null);
    if (!string.IsNullOrWhiteSpace(resources.ModWarning))
    {
        Console.Error.WriteLine($"{layer} ModWarning: {resources.ModWarning}; resource status unknown.");
        return 1;
    }
    var library = new SageModelLibrary(resources, resources.ModelSdkRoot);
    var snapshot = Ra3tsEnvironmentCatalog.Build(map.GameEnvironment, resources, library, null, true, null, null);
    var index = Ra3tsSnapshotExporter.ResourceIndex(map, snapshot);
    Console.WriteLine($"{layer}: {resources.Assets.Count} assets, {library.Assets.Count} library, {index.Resources.Length} indexed");
    var packed = library.Assets.Where(pair => pair.Key.StartsWith("PackedTextureImage:", StringComparison.Ordinal))
        .Select(pair => new Ra3tsResource("textures", pair.Key.Split(':', 2)[1], null,
            "PackedTextureImage:" + pair.Value.Stream.Resource.Source));
    var evidence = new {
        layer, root = args[1], config = layer == "mod" ? args[2] : null, modWarning = resources.ModWarning,
        manifests = resources.Assets.Where(asset => asset.ModManifest).Select(asset => asset.Source).Distinct(),
        resources = index.Resources.Where(row => row.Kind is "textures" or "strings").Concat(packed),
        completeKinds = index.CompleteKinds
    };
    using var output = File.Open(Path.Combine(args[3], layer + ".json"), FileMode.CreateNew);
    JsonSerializer.Serialize(output, evidence, JsonSerializerOptions.Web);
}
return 0;
