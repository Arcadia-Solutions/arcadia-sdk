namespace Arcadia.ApiClient;

public sealed record EditedTorrent
{
    [JsonPropertyName("languages")]
    public required List<Language> Languages { get; init; }

    [JsonPropertyName("subtitle_languages")]
    public required List<Language> SubtitleLanguages { get; init; }

    [JsonPropertyName("bonus_points_snatch_cost")]
    public required long BonusPointsSnatchCost { get; init; }

    [JsonPropertyName("container")]
    public required string Container { get; init; }

    [JsonPropertyName("edition_group_id")]
    public required int EditionGroupId { get; init; }

    [JsonPropertyName("extras")]
    public required List<Extras> Extras { get; init; }

    [JsonPropertyName("features")]
    public required List<Features> Features { get; init; }

    [JsonPropertyName("id")]
    public required int Id { get; init; }

    [JsonPropertyName("logs")]
    public required List<string> Logs { get; init; }

    [JsonPropertyName("uploaded_as_anonymous")]
    public required bool UploadedAsAnonymous { get; init; }

    /// <summary>in kb/s</summary>
    [JsonPropertyName("audio_bitrate")]
    public int? AudioBitrate { get; init; }

    [JsonPropertyName("audio_bitrate_sampling")]
    public AudioBitrateSampling? AudioBitrateSampling { get; init; }

    [JsonPropertyName("audio_channels")]
    public AudioChannels? AudioChannels { get; init; }

    [JsonPropertyName("audio_codec")]
    public AudioCodec? AudioCodec { get; init; }

    /// <summary>in seconds</summary>
    [JsonPropertyName("duration")]
    public int? Duration { get; init; }

    [JsonPropertyName("version")]
    public string? VarVersion { get; init; }

    [JsonPropertyName("video_codec")]
    public VideoCodec? VideoCodec { get; init; }

    [JsonPropertyName("video_resolution")]
    public VideoResolution? VideoResolution { get; init; }

    [JsonPropertyName("video_resolution_other_x")]
    public int? VideoResolutionOtherX { get; init; }

    [JsonPropertyName("video_resolution_other_y")]
    public int? VideoResolutionOtherY { get; init; }

    [JsonPropertyName("description")]
    public string? Description { get; init; }

    [JsonPropertyName("extra_text")]
    public string? ExtraText { get; init; }

    [JsonPropertyName("mediainfo")]
    public string? Mediainfo { get; init; }

    [JsonPropertyName("release_group")]
    public string? ReleaseGroup { get; init; }

    [JsonPropertyName("release_name")]
    public string? ReleaseName { get; init; }

    [JsonPropertyName("trumpable")]
    public string? Trumpable { get; init; }
}
