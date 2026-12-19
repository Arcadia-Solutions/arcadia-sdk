namespace Arcadia.ApiClient;

public sealed record AddTitleGroupToSeries200Response
{
    [JsonPropertyName("data")]
    public required TitleGroup Data { get; init; }

    [JsonPropertyName("side_effects")]
    public required List<SideEffect> SideEffects { get; init; }
}
