namespace Arcadia.ApiClient;

public sealed record CreateTitleGroupComment200Response
{
    [JsonPropertyName("data")]
    public required TitleGroupComment Data { get; init; }

    [JsonPropertyName("side_effects")]
    public required List<SideEffect> SideEffects { get; init; }
}
