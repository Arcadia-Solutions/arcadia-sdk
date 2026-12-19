namespace Arcadia.ApiClient;

/// <summary>The direction `thread_sort_by` is applied in. Defaults to `Descending` and is changeable by users with the edit forum sub-category permission.</summary>
[JsonConverter(typeof(JsonStringEnumConverter<ForumThreadSortDirection>))]
public enum ForumThreadSortDirection
{
    [JsonStringEnumMemberName("ascending")]
    Ascending,
    [JsonStringEnumMemberName("descending")]
    Descending,
}
