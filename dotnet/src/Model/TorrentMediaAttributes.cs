namespace Arcadia.ApiClient;

/// <summary>The columns of the media attributes, as sent by the client</summary>
public sealed record TorrentMediaAttributes
{
    [JsonPropertyName("languages")]
    public required List<Language> Languages { get; init; }

    [JsonPropertyName("subtitle_languages")]
    public required List<Language> SubtitleLanguages { get; init; }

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
}
