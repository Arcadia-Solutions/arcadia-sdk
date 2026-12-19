namespace Arcadia.ApiClient;

/// <summary>sums of the rewards granted by every opening of a door</summary>
public sealed record AdventCalendarDoorRewardTotals
{
    [JsonPropertyName("bonus_points")]
    public required long BonusPoints { get; init; }

    [JsonPropertyName("download_removed")]
    public required long DownloadRemoved { get; init; }

    [JsonPropertyName("freeleech_tokens")]
    public required long FreeleechTokens { get; init; }

    [JsonPropertyName("invitations")]
    public required long Invitations { get; init; }

    [JsonPropertyName("upload")]
    public required long Upload { get; init; }
}
