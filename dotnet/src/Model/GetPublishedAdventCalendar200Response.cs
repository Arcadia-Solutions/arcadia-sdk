namespace Arcadia.ApiClient;

public sealed record GetPublishedAdventCalendar200Response
{
    [JsonPropertyName("data")]
    public required PublishedAdventCalendar Data { get; init; }

    [JsonPropertyName("side_effects")]
    public required List<SideEffect> SideEffects { get; init; }
}
