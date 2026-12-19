namespace Arcadia.ApiClient;

public sealed record PaginatedResultsAdventCalendarDoorOpenerResultsInner
{
    [JsonPropertyName("bonus_points")]
    public required long BonusPoints { get; init; }

    [JsonPropertyName("download_removed")]
    public required long DownloadRemoved { get; init; }

    [JsonPropertyName("freeleech_tokens")]
    public required int FreeleechTokens { get; init; }

    [JsonPropertyName("invitations")]
    public required int Invitations { get; init; }

    [JsonPropertyName("opened_at")]
    public required DateTimeOffset OpenedAt { get; init; }

    [JsonPropertyName("upload")]
    public required long Upload { get; init; }

    [JsonPropertyName("user")]
    public required UserLiteAvatar User { get; init; }
}
