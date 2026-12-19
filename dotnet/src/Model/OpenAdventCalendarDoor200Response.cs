namespace Arcadia.ApiClient;

public sealed record OpenAdventCalendarDoor200Response
{
    [JsonPropertyName("data")]
    public required AdventCalendarDoorOpeningResult Data { get; init; }

    [JsonPropertyName("side_effects")]
    public required List<SideEffect> SideEffects { get; init; }
}
