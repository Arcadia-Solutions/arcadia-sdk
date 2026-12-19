namespace Arcadia.ApiClient;

public sealed record GetAdventCalendarDoorStats200Response
{
    [JsonPropertyName("data")]
    public required AdventCalendarDoorStats Data { get; init; }

    [JsonPropertyName("side_effects")]
    public required List<SideEffect> SideEffects { get; init; }
}
