namespace Arcadia.ApiClient;

public sealed record CheckMissingRegistrationIpsResponse
{
    [JsonPropertyName("checked_users_amount")]
    public required long CheckedUsersAmount { get; init; }
}
