namespace Arcadia.ApiClient;

/// <summary>Doors without an id are created, doors with an id are updated</summary>
public sealed record UserCreatedAdventCalendarDoor
{
    [JsonPropertyName("bonus_points_distribution")]
    public required AdventCalendarRewardDistribution BonusPointsDistribution { get; init; }

    [JsonPropertyName("bonus_points_max")]
    public required long BonusPointsMax { get; init; }

    [JsonPropertyName("bonus_points_min")]
    public required long BonusPointsMin { get; init; }

    [JsonPropertyName("download_removed_distribution")]
    public required AdventCalendarRewardDistribution DownloadRemovedDistribution { get; init; }

    [JsonPropertyName("download_removed_max")]
    public required long DownloadRemovedMax { get; init; }

    [JsonPropertyName("download_removed_min")]
    public required long DownloadRemovedMin { get; init; }

    [JsonPropertyName("duration_minutes")]
    public required int DurationMinutes { get; init; }

    [JsonPropertyName("freeleech_tokens_distribution")]
    public required AdventCalendarRewardDistribution FreeleechTokensDistribution { get; init; }

    [JsonPropertyName("freeleech_tokens_max")]
    public required long FreeleechTokensMax { get; init; }

    [JsonPropertyName("freeleech_tokens_min")]
    public required long FreeleechTokensMin { get; init; }

    [JsonPropertyName("invitations_distribution")]
    public required AdventCalendarRewardDistribution InvitationsDistribution { get; init; }

    [JsonPropertyName("invitations_max")]
    public required long InvitationsMax { get; init; }

    [JsonPropertyName("invitations_min")]
    public required long InvitationsMin { get; init; }

    [JsonPropertyName("name")]
    public required string Name { get; init; }

    [JsonPropertyName("opening_message")]
    public required string OpeningMessage { get; init; }

    [JsonPropertyName("staff_notes")]
    public required string StaffNotes { get; init; }

    [JsonPropertyName("upload_distribution")]
    public required AdventCalendarRewardDistribution UploadDistribution { get; init; }

    [JsonPropertyName("upload_max")]
    public required long UploadMax { get; init; }

    [JsonPropertyName("upload_min")]
    public required long UploadMin { get; init; }

    [JsonPropertyName("image_url")]
    public string? ImageUrl { get; init; }

    /// <summary>shown above the passphrase input while the door can be opened</summary>
    [JsonPropertyName("locked_message")]
    public string? LockedMessage { get; init; }

    [JsonPropertyName("passphrase")]
    public string? Passphrase { get; init; }

    [JsonPropertyName("id")]
    public int? Id { get; init; }
}
