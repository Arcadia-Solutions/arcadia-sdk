namespace Arcadia.ApiClient;

public sealed record UserCreatedStaffNote
{
    [JsonPropertyName("content")]
    public required string Content { get; init; }
}
