namespace Arcadia.ApiClient;

public sealed record GetHomeData200Response
{
    [JsonPropertyName("data")]
    public required HomePage Data { get; init; }

    [JsonPropertyName("side_effects")]
    public required List<SideEffect> SideEffects { get; init; }
}
