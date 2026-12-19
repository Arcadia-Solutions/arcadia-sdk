namespace Arcadia.ApiClient;

public sealed record CreateAPIKey201Response
{
    [JsonPropertyName("data")]
    public required CreatedAPIKey Data { get; init; }

    [JsonPropertyName("side_effects")]
    public required List<SideEffect> SideEffects { get; init; }
}
