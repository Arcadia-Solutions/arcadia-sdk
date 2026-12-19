namespace Arcadia.ApiClient;

[JsonConverter(typeof(JsonStringEnumConverter<TitleGroupTagSearchOrderByColumn>))]
public enum TitleGroupTagSearchOrderByColumn
{
    [JsonStringEnumMemberName("created_at")]
    CreatedAt,
    [JsonStringEnumMemberName("uses")]
    Uses,
    [JsonStringEnumMemberName("name")]
    Name,
    [JsonStringEnumMemberName("created_by")]
    CreatedBy,
    [JsonStringEnumMemberName("deleted_at")]
    DeletedAt,
    [JsonStringEnumMemberName("deleted_by")]
    DeletedBy,
}
