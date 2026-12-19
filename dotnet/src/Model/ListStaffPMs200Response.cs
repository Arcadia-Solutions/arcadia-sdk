namespace Arcadia.ApiClient;

public sealed record ListStaffPMs200Response
{
    [JsonPropertyName("data")]
    public required List<StaffPmOverview> Data { get; init; }

    [JsonPropertyName("side_effects")]
    public required List<SideEffect> SideEffects { get; init; }
}
