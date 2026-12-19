namespace Arcadia.ApiClient;

public sealed record GetAllUserClasses200Response
{
    [JsonPropertyName("data")]
    public required List<UserClass> Data { get; init; }

    [JsonPropertyName("side_effects")]
    public required List<SideEffect> SideEffects { get; init; }
}
