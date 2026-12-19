namespace Arcadia.ApiClient;

public sealed record EditEditionGroup200Response
{
    [JsonPropertyName("data")]
    public required EditionGroup Data { get; init; }

    [JsonPropertyName("side_effects")]
    public required List<SideEffect> SideEffects { get; init; }
}
