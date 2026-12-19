namespace Arcadia.ApiClient;

[JsonConverter(typeof(JsonStringEnumConverter<TitleGroupRatingSearchOrderByColumn>))]
public enum TitleGroupRatingSearchOrderByColumn
{
    [JsonStringEnumMemberName("created_at")]
    CreatedAt,
    [JsonStringEnumMemberName("rating")]
    Rating,
}
