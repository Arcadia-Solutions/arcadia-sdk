namespace Arcadia.ApiClient;

/// <summary>Answered to a registration, without the password hash, passkey and other private columns of the user.</summary>
public sealed record RegisteredUser
{
    [JsonPropertyName("email")]
    public required string Email { get; init; }

    /// <summary>whether the user has to follow the link sent to their email before logging in</summary>
    [JsonPropertyName("email_confirmation_required")]
    public required bool EmailConfirmationRequired { get; init; }

    [JsonPropertyName("id")]
    public required int Id { get; init; }

    [JsonPropertyName("username")]
    public required string Username { get; init; }
}
