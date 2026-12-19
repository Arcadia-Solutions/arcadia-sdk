namespace Arcadia.ApiClient;

public sealed record DeleteEmptyTitleGroups200Response
{
    [JsonPropertyName("data")]
    public required DeleteEmptyTitleGroupsResponse Data { get; init; }

    [JsonPropertyName("side_effects")]
    public required List<SideEffect> SideEffects { get; init; }
}
