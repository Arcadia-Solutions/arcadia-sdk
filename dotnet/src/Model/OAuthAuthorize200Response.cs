namespace Arcadia.ApiClient;

public sealed record OAuthAuthorize200Response
{
    [JsonPropertyName("data")]
    public required OAuthAuthorizeResponse Data { get; init; }

    [JsonPropertyName("side_effects")]
    public required List<SideEffect> SideEffects { get; init; }
}
