namespace Arcadia.ApiClient;

public sealed record ListAdventCalendars200Response
{
    [JsonPropertyName("data")]
    public required List<AdventCalendarLite> Data { get; init; }

    [JsonPropertyName("side_effects")]
    public required List<SideEffect> SideEffects { get; init; }
}
