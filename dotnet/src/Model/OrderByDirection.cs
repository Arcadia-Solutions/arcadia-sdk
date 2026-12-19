namespace Arcadia.ApiClient;

[JsonConverter(typeof(JsonStringEnumConverter<OrderByDirection>))]
public enum OrderByDirection
{
    [JsonStringEnumMemberName("asc")]
    Asc,
    [JsonStringEnumMemberName("desc")]
    Desc,
}
