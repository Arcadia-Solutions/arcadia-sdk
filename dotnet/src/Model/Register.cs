namespace Arcadia.ApiClient;

public sealed record Register
{
    [JsonPropertyName("email")]
    public required string Email { get; init; }

    [JsonPropertyName("password")]
    public required string Password { get; init; }

    [JsonPropertyName("password_verify")]
    public required string PasswordVerify { get; init; }

    [JsonPropertyName("username")]
    public required string Username { get; init; }
}
