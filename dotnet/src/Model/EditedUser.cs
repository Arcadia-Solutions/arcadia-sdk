namespace Arcadia.ApiClient;

public sealed record EditedUser
{
    [JsonPropertyName("description")]
    public required string Description { get; init; }

    [JsonPropertyName("email")]
    public required string Email { get; init; }

    [JsonPropertyName("avatar")]
    public string? Avatar { get; init; }

    /// <summary>required to change the email, as it is where account recovery is sent</summary>
    [JsonPropertyName("current_password")]
    public string? CurrentPassword { get; init; }
}
