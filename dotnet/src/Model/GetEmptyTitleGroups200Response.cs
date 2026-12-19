namespace Arcadia.ApiClient;

public sealed record GetEmptyTitleGroups200Response
{
    [JsonPropertyName("data")]
    public required EmptyTitleGroupsResponse Data { get; init; }

    [JsonPropertyName("side_effects")]
    public required List<SideEffect> SideEffects { get; init; }
}
