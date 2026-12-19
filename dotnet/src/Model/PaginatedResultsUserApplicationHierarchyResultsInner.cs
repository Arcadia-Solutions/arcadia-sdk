namespace Arcadia.ApiClient;

public sealed record PaginatedResultsUserApplicationHierarchyResultsInner
{
    [JsonPropertyName("applied_from_ip")]
    public required string AppliedFromIp { get; init; }

    [JsonPropertyName("body")]
    public required string Body { get; init; }

    [JsonPropertyName("created_at")]
    public required DateTimeOffset CreatedAt { get; init; }

    [JsonPropertyName("email")]
    public required string Email { get; init; }

    [JsonPropertyName("id")]
    public required long Id { get; init; }

    [JsonPropertyName("referral")]
    public required string Referral { get; init; }

    [JsonPropertyName("staff_note")]
    public required string StaffNote { get; init; }

    [JsonPropertyName("status")]
    public required UserApplicationStatus Status { get; init; }

    [JsonPropertyName("user")]
    public UserLite? User { get; init; }
}
