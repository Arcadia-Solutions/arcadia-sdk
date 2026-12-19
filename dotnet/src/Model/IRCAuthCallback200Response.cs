namespace Arcadia.ApiClient;

public sealed record IRCAuthCallback200Response
{
    [JsonPropertyName("data")]
    public required IrcAuthResponse Data { get; init; }

    [JsonPropertyName("side_effects")]
    public required List<SideEffect> SideEffects { get; init; }
}
