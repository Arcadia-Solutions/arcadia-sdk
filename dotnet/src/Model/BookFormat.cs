namespace Arcadia.ApiClient;

[JsonConverter(typeof(JsonStringEnumConverter<BookFormat>))]
public enum BookFormat
{
    [JsonStringEnumMemberName("ebook")]
    Ebook,
    [JsonStringEnumMemberName("audiobook")]
    Audiobook,
}
