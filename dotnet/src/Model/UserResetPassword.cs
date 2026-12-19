namespace Arcadia.ApiClient;

public sealed record UserResetPassword
{
    [JsonPropertyName("new_password")]
    public required string NewPassword { get; init; }

    [JsonPropertyName("new_password_verify")]
    public required string NewPasswordVerify { get; init; }

    [JsonPropertyName("token")]
    public required string Token { get; init; }
}
