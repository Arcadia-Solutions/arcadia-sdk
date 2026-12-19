namespace Arcadia.ApiClient;

public sealed record CreateGift200Response
{
    [JsonPropertyName("data")]
    public required Gift Data { get; init; }

    [JsonPropertyName("side_effects")]
    public required List<SideEffect> SideEffects { get; init; }
}
