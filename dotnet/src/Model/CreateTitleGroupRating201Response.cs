namespace Arcadia.ApiClient;

public sealed record CreateTitleGroupRating201Response
{
    [JsonPropertyName("data")]
    public required TitleGroupRating Data { get; init; }

    [JsonPropertyName("side_effects")]
    public required List<SideEffect> SideEffects { get; init; }
}
