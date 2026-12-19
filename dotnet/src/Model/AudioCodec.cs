namespace Arcadia.ApiClient;

[JsonConverter(typeof(JsonStringEnumConverter<AudioCodec>))]
public enum AudioCodec
{
    [JsonStringEnumMemberName("mp2")]
    Mp2,
    [JsonStringEnumMemberName("mp3")]
    Mp3,
    [JsonStringEnumMemberName("aac")]
    Aac,
    [JsonStringEnumMemberName("ac3")]
    Ac3,
    [JsonStringEnumMemberName("dts")]
    Dts,
    [JsonStringEnumMemberName("flac")]
    Flac,
    [JsonStringEnumMemberName("pcm")]
    Pcm,
    [JsonStringEnumMemberName("true-hd")]
    TrueHd,
    [JsonStringEnumMemberName("opus")]
    Opus,
    [JsonStringEnumMemberName("dsd")]
    Dsd,
    [JsonStringEnumMemberName("cook")]
    Cook,
    [JsonStringEnumMemberName("wma")]
    Wma,
}
