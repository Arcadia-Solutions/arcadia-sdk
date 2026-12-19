namespace Arcadia.ApiClient;

public sealed record EditedUserStaffNote
{
    [JsonPropertyName("content")]
    public required string Content { get; init; }
}
