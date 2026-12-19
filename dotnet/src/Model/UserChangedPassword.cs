namespace Arcadia.ApiClient;

public sealed record UserChangedPassword
{
    [JsonPropertyName("current_password")]
    public required string CurrentPassword { get; init; }

    [JsonPropertyName("new_password")]
    public required string NewPassword { get; init; }

    [JsonPropertyName("new_password_verify")]
    public required string NewPasswordVerify { get; init; }
}
