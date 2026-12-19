namespace Arcadia.ApiClient;

public sealed record UpdateUserApplication
{
    [JsonPropertyName("status")]
    public required UserApplicationStatus Status { get; init; }

    [JsonPropertyName("user_application_id")]
    public required long UserApplicationId { get; init; }
}
