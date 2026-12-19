namespace Arcadia.ApiClient;

public sealed record UserCreatedTorrentRequest
{
    [JsonPropertyName("audio_bitrate_sampling")]
    public required List<AudioBitrateSampling> AudioBitrateSampling { get; init; }

    [JsonPropertyName("audio_channels")]
    public required List<AudioChannels> AudioChannels { get; init; }

    [JsonPropertyName("audio_codec")]
    public required List<AudioCodec> AudioCodec { get; init; }

    [JsonPropertyName("languages")]
    public required List<Language> Languages { get; init; }

    [JsonPropertyName("subtitle_languages")]
    public required List<Language> SubtitleLanguages { get; init; }

    [JsonPropertyName("video_codec")]
    public required List<VideoCodec> VideoCodec { get; init; }

    [JsonPropertyName("video_resolution")]
    public required List<VideoResolution> VideoResolution { get; init; }

    [JsonPropertyName("container")]
    public required List<string> Container { get; init; }

    [JsonPropertyName("features")]
    public required List<Features> Features { get; init; }

    [JsonPropertyName("initial_vote")]
    public required UserCreatedTorrentRequestVote InitialVote { get; init; }

    [JsonPropertyName("source")]
    public required List<Source> Source { get; init; }

    [JsonPropertyName("title_group_id")]
    public required int TitleGroupId { get; init; }

    /// <summary>lowest score a rip log of the torrent must have (0 to 100), no log is required when missing</summary>
    [JsonPropertyName("minimum_log_score")]
    public int? MinimumLogScore { get; init; }

    [JsonPropertyName("video_resolution_other_x")]
    public int? VideoResolutionOtherX { get; init; }

    [JsonPropertyName("video_resolution_other_y")]
    public int? VideoResolutionOtherY { get; init; }

    /// <summary>required for books and cleared for the other content types, it decides if the request is for an ebook or an audiobook</summary>
    [JsonPropertyName("book_format")]
    public BookFormat? BookFormat { get; init; }

    [JsonPropertyName("description")]
    public string? Description { get; init; }

    [JsonPropertyName("edition_name")]
    public string? EditionName { get; init; }

    [JsonPropertyName("release_group")]
    public string? ReleaseGroup { get; init; }
}
