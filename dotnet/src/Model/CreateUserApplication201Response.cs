namespace Arcadia.ApiClient;

public sealed record CreateUserApplication201Response
{
    [JsonPropertyName("data")]
    public required UserApplication Data { get; init; }

    [JsonPropertyName("side_effects")]
    public required List<SideEffect> SideEffects { get; init; }
}
