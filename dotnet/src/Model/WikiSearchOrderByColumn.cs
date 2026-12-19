namespace Arcadia.ApiClient;

[JsonConverter(typeof(JsonStringEnumConverter<WikiSearchOrderByColumn>))]
public enum WikiSearchOrderByColumn
{
    [JsonStringEnumMemberName("title")]
    Title,
    [JsonStringEnumMemberName("created_at")]
    CreatedAt,
    [JsonStringEnumMemberName("updated_at")]
    UpdatedAt,
}
