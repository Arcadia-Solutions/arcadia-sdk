namespace Arcadia.ApiClient;

public sealed record CreateAdventCalendar200Response
{
    [JsonPropertyName("data")]
    public required AdventCalendar Data { get; init; }

    [JsonPropertyName("side_effects")]
    public required List<SideEffect> SideEffects { get; init; }
}
