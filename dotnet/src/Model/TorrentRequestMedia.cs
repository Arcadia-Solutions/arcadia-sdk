namespace Arcadia.ApiClient;

/// <summary>The media attributes requested, depending on the media kind of the request</summary>
public sealed record TorrentRequestMedia
{
    [JsonPropertyName("media_kind")]
    public required TorrentRequestMediaMediaKind MediaKind { get; init; }

    [JsonPropertyName("audio_bitrate_sampling")]
    public List<AudioBitrateSampling>? AudioBitrateSampling { get; init; }

    [JsonPropertyName("audio_channels")]
    public List<AudioChannels>? AudioChannels { get; init; }

    [JsonPropertyName("audio_codec")]
    public List<AudioCodec>? AudioCodec { get; init; }

    [JsonPropertyName("languages")]
    public List<Language>? Languages { get; init; }

    [JsonPropertyName("subtitle_languages")]
    public List<Language>? SubtitleLanguages { get; init; }

    [JsonPropertyName("video_codec")]
    public List<VideoCodec>? VideoCodec { get; init; }

    [JsonPropertyName("video_resolution")]
    public List<VideoResolution>? VideoResolution { get; init; }

    [JsonPropertyName("video_resolution_other_x")]
    public int? VideoResolutionOtherX { get; init; }

    [JsonPropertyName("video_resolution_other_y")]
    public int? VideoResolutionOtherY { get; init; }

    [JsonPropertyName("minimum_log_score")]
    public int? MinimumLogScore { get; init; }
}

[JsonConverter(typeof(JsonStringEnumConverter<TorrentRequestMediaMediaKind>))]
public enum TorrentRequestMediaMediaKind
{
    [JsonStringEnumMemberName("video")]
    Video,
    [JsonStringEnumMemberName("music")]
    Music,
    [JsonStringEnumMemberName("spoken_audio")]
    SpokenAudio,
    [JsonStringEnumMemberName("ebook")]
    Ebook,
    [JsonStringEnumMemberName("software")]
    Software,
}
