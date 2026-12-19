namespace Arcadia.ApiClient;

public sealed record UserCreatedUserApplication
{
    [JsonPropertyName("body")]
    public required string Body { get; init; }

    [JsonPropertyName("email")]
    public required string Email { get; init; }

    [JsonPropertyName("referral")]
    public required string Referral { get; init; }
}
