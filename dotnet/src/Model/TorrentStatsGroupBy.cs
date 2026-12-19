namespace Arcadia.ApiClient;

[JsonConverter(typeof(JsonStringEnumConverter<TorrentStatsGroupBy>))]
public enum TorrentStatsGroupBy
{
    [JsonStringEnumMemberName("none")]
    None,
    [JsonStringEnumMemberName("video_resolution")]
    VideoResolution,
    [JsonStringEnumMemberName("video_codec")]
    VideoCodec,
    [JsonStringEnumMemberName("audio_codec")]
    AudioCodec,
    [JsonStringEnumMemberName("audio_channels")]
    AudioChannels,
    [JsonStringEnumMemberName("audio_bitrate_sampling")]
    AudioBitrateSampling,
    [JsonStringEnumMemberName("container")]
    Container,
    [JsonStringEnumMemberName("source")]
    Source,
    [JsonStringEnumMemberName("upload_method")]
    UploadMethod,
    [JsonStringEnumMemberName("content_type")]
    ContentType,
    [JsonStringEnumMemberName("category")]
    Category,
    [JsonStringEnumMemberName("platform")]
    Platform,
    [JsonStringEnumMemberName("original_language")]
    OriginalLanguage,
    [JsonStringEnumMemberName("country_from")]
    CountryFrom,
}
