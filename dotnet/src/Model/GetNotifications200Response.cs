namespace Arcadia.ApiClient;

public sealed record GetNotifications200Response
{
    [JsonPropertyName("data")]
    public required Notifications Data { get; init; }

    [JsonPropertyName("side_effects")]
    public required List<SideEffect> SideEffects { get; init; }
}
