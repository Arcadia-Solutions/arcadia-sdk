namespace Arcadia.ApiClient;

public sealed record CreateUserClass201Response
{
    [JsonPropertyName("data")]
    public required UserClass Data { get; init; }

    [JsonPropertyName("side_effects")]
    public required List<SideEffect> SideEffects { get; init; }
}
