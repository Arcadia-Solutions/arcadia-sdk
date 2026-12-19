namespace Arcadia.ApiClient;

/// <summary>The columns of the media attributes, as sent by the client</summary>
public sealed record TorrentRequestMediaAttributes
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

    /// <summary>lowest score a rip log of the torrent must have (0 to 100), no log is required when missing</summary>
    [JsonPropertyName("minimum_log_score")]
    public int? MinimumLogScore { get; init; }

    [JsonPropertyName("video_resolution_other_x")]
    public int? VideoResolutionOtherX { get; init; }

    [JsonPropertyName("video_resolution_other_y")]
    public int? VideoResolutionOtherY { get; init; }
}
