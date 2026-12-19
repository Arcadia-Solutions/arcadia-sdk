namespace Arcadia.ApiClient;

public sealed record UserCreatedStaffPmMessage
{
    [JsonPropertyName("content")]
    public required string Content { get; init; }

    [JsonPropertyName("staff_pm_id")]
    public required long StaffPmId { get; init; }
}
