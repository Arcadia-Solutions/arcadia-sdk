namespace Arcadia.ApiClient;

public sealed record GetNotificationCounts200Response
{
    [JsonPropertyName("data")]
    public required NotificationCounts Data { get; init; }

    [JsonPropertyName("side_effects")]
    public required List<SideEffect> SideEffects { get; init; }
}
