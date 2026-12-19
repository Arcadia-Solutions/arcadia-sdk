namespace Arcadia.ApiClient;

/// <summary>The media attributes of a torrent, depending on its media kind</summary>
public sealed record TorrentMedia
{
    [JsonPropertyName("media_kind")]
    public required TorrentMediaMediaKind MediaKind { get; init; }

    [JsonPropertyName("audio_bitrate")]
    public int? AudioBitrate { get; init; }

    [JsonPropertyName("audio_bitrate_sampling")]
    public AudioBitrateSampling? AudioBitrateSampling { get; init; }

    [JsonPropertyName("audio_channels")]
    public AudioChannels? AudioChannels { get; init; }

    [JsonPropertyName("audio_codec")]
    public AudioCodec? AudioCodec { get; init; }

    [JsonPropertyName("duration")]
    public int? Duration { get; init; }

    [JsonPropertyName("languages")]
    public List<Language>? Languages { get; init; }

    [JsonPropertyName("subtitle_languages")]
    public List<Language>? SubtitleLanguages { get; init; }

    [JsonPropertyName("video_codec")]
    public VideoCodec? VideoCodec { get; init; }

    [JsonPropertyName("video_resolution")]
    public VideoResolution? VideoResolution { get; init; }

    [JsonPropertyName("video_resolution_other_x")]
    public int? VideoResolutionOtherX { get; init; }

    [JsonPropertyName("video_resolution_other_y")]
    public int? VideoResolutionOtherY { get; init; }

    [JsonPropertyName("version")]
    public string? VarVersion { get; init; }
}

[JsonConverter(typeof(JsonStringEnumConverter<TorrentMediaMediaKind>))]
public enum TorrentMediaMediaKind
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
