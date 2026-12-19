namespace Arcadia.ApiClient;

public sealed record StaffPmMessageHierarchyLite
{
    [JsonPropertyName("created_at")]
    public required DateTimeOffset CreatedAt { get; init; }

    [JsonPropertyName("created_by")]
    public required UserLiteAvatar CreatedBy { get; init; }
}
