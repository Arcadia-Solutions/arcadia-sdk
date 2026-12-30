namespace Arcadia.ApiClient;

[JsonConverter(typeof(JsonStringEnumConverter<TagMatchMode>))]
public enum TagMatchMode
{
    [JsonStringEnumMemberName("all")]
    All,
    [JsonStringEnumMemberName("any")]
    Any,
}
