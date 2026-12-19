namespace Arcadia.ApiClient;

public sealed record GetTitleGroup200Response
{
    [JsonPropertyName("data")]
    public required TitleGroupAndAssociatedData Data { get; init; }

    [JsonPropertyName("side_effects")]
    public required List<SideEffect> SideEffects { get; init; }
}
