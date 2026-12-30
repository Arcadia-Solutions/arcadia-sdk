namespace Arcadia.ApiClient;

public sealed record UserRequestedPasswordReset
{
    [JsonPropertyName("email")]
    public required string Email { get; init; }
}
