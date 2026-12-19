namespace Arcadia.ApiClient;

[JsonConverter(typeof(JsonStringEnumConverter<ArtistSearchOrderByColumn>))]
public enum ArtistSearchOrderByColumn
{
    [JsonStringEnumMemberName("name")]
    Name,
    [JsonStringEnumMemberName("created_at")]
    CreatedAt,
    [JsonStringEnumMemberName("title_groups_amount")]
    TitleGroupsAmount,
}
