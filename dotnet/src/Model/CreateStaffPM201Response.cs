namespace Arcadia.ApiClient;

public sealed record CreateStaffPM201Response
{
    [JsonPropertyName("data")]
    public required StaffPm Data { get; init; }

    [JsonPropertyName("side_effects")]
    public required List<SideEffect> SideEffects { get; init; }
}
