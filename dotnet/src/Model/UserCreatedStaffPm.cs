namespace Arcadia.ApiClient;

public sealed record UserCreatedStaffPm
{
    [JsonPropertyName("first_message")]
    public required UserCreatedStaffPmMessage FirstMessage { get; init; }

    [JsonPropertyName("subject")]
    public required string Subject { get; init; }
}
