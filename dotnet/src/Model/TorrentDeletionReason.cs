namespace Arcadia.ApiClient;

[JsonConverter(typeof(JsonStringEnumConverter<TorrentDeletionReason>))]
public enum TorrentDeletionReason
{
    [JsonStringEnumMemberName("trumped")]
    Trumped,
    [JsonStringEnumMemberName("duplicate")]
    Duplicate,
    [JsonStringEnumMemberName("other")]
    Other,
}
