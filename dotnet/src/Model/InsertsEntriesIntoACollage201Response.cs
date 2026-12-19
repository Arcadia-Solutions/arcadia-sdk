namespace Arcadia.ApiClient;

public sealed record InsertsEntriesIntoACollage201Response
{
    [JsonPropertyName("data")]
    public required List<TitleGroupCollage> Data { get; init; }

    [JsonPropertyName("side_effects")]
    public required List<SideEffect> SideEffects { get; init; }
}
