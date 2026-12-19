namespace Arcadia.ApiClient;

[JsonConverter(typeof(JsonStringEnumConverter<UserEditChangeLogSortByColumn>))]
public enum UserEditChangeLogSortByColumn
{
    [JsonStringEnumMemberName("edited_at")]
    EditedAt,
    [JsonStringEnumMemberName("edited_by")]
    EditedBy,
    [JsonStringEnumMemberName("item_type")]
    ItemType,
}
