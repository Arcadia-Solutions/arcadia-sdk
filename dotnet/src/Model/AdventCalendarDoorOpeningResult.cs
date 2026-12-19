namespace Arcadia.ApiClient;

public sealed record AdventCalendarDoorOpeningResult
{
    [JsonPropertyName("bonus_points")]
    public required long BonusPoints { get; init; }

    [JsonPropertyName("download_removed")]
    public required long DownloadRemoved { get; init; }

    [JsonPropertyName("freeleech_tokens")]
    public required int FreeleechTokens { get; init; }

    [JsonPropertyName("invitations")]
    public required int Invitations { get; init; }

    [JsonPropertyName("opening_message")]
    public required string OpeningMessage { get; init; }

    [JsonPropertyName("upload")]
    public required long Upload { get; init; }
}
