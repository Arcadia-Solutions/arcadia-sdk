namespace Arcadia.ApiClient;

[JsonConverter(typeof(JsonStringEnumConverter<CollageSearchOrderByColumn>))]
public enum CollageSearchOrderByColumn
{
    [JsonStringEnumMemberName("category")]
    Category,
    [JsonStringEnumMemberName("name")]
    Name,
    [JsonStringEnumMemberName("entries_amount")]
    EntriesAmount,
    [JsonStringEnumMemberName("created_by")]
    CreatedBy,
    [JsonStringEnumMemberName("created_at")]
    CreatedAt,
    [JsonStringEnumMemberName("last_entry_at")]
    LastEntryAt,
}
