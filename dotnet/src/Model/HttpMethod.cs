namespace Arcadia.ApiClient;

[JsonConverter(typeof(JsonStringEnumConverter<HttpMethod>))]
public enum HttpMethod
{
    [JsonStringEnumMemberName("GET")]
    GET,
    [JsonStringEnumMemberName("POST")]
    POST,
    [JsonStringEnumMemberName("PUT")]
    PUT,
    [JsonStringEnumMemberName("PATCH")]
    PATCH,
    [JsonStringEnumMemberName("DELETE")]
    DELETE,
}
