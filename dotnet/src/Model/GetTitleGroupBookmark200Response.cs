namespace Arcadia.ApiClient;

public sealed record GetTitleGroupBookmark200Response
{
    [JsonPropertyName("data")]
    public required TitleGroupBookmark Data { get; init; }

    [JsonPropertyName("side_effects")]
    public required List<SideEffect> SideEffects { get; init; }
}
