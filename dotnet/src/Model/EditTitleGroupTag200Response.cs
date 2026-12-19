namespace Arcadia.ApiClient;

public sealed record EditTitleGroupTag200Response
{
    [JsonPropertyName("data")]
    public required TitleGroupTag Data { get; init; }

    [JsonPropertyName("side_effects")]
    public required List<SideEffect> SideEffects { get; init; }
}
