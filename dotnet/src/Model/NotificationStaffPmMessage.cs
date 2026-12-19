namespace Arcadia.ApiClient;

public sealed record NotificationStaffPmMessage
{
    [JsonPropertyName("created_at")]
    public required DateTimeOffset CreatedAt { get; init; }

    [JsonPropertyName("id")]
    public required long Id { get; init; }

    [JsonPropertyName("read_status")]
    public required bool ReadStatus { get; init; }

    [JsonPropertyName("staff_pm_id")]
    public required long StaffPmId { get; init; }

    [JsonPropertyName("staff_pm_message_id")]
    public required long StaffPmMessageId { get; init; }

    [JsonPropertyName("staff_pm_subject")]
    public required string StaffPmSubject { get; init; }
}
