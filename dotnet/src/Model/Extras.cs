namespace Arcadia.ApiClient;

[JsonConverter(typeof(JsonStringEnumConverter<Extras>))]
public enum Extras
{
    [JsonStringEnumMemberName("booklet")]
    Booklet,
    [JsonStringEnumMemberName("manual")]
    Manual,
    [JsonStringEnumMemberName("behind_the_scenes")]
    BehindTheScenes,
    [JsonStringEnumMemberName("deleted_scenes")]
    DeletedScenes,
    [JsonStringEnumMemberName("featurette")]
    Featurette,
    [JsonStringEnumMemberName("trailer")]
    Trailer,
    [JsonStringEnumMemberName("other")]
    Other,
}
