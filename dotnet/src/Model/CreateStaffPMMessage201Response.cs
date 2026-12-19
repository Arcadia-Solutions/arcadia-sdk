namespace Arcadia.ApiClient;

public sealed record CreateStaffPMMessage201Response
{
    [JsonPropertyName("data")]
    public required StaffPmMessage Data { get; init; }

    [JsonPropertyName("side_effects")]
    public required List<SideEffect> SideEffects { get; init; }
}
