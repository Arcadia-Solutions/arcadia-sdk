namespace Arcadia.ApiClient;

[JsonConverter(typeof(JsonStringEnumConverter<BonusPointsLogOrderByColumn>))]
public enum BonusPointsLogOrderByColumn
{
    [JsonStringEnumMemberName("created_at")]
    CreatedAt,
    [JsonStringEnumMemberName("amount")]
    Amount,
    [JsonStringEnumMemberName("action")]
    Action,
}
