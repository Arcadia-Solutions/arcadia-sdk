namespace Arcadia.ApiClient;

public sealed record GetStaffPM200Response
{
    [JsonPropertyName("data")]
    public required StaffPmHierarchy Data { get; init; }

    [JsonPropertyName("side_effects")]
    public required List<SideEffect> SideEffects { get; init; }
}
