namespace Arcadia.ApiClient;

[JsonConverter(typeof(JsonStringEnumConverter<DonationOrderBy>))]
public enum DonationOrderBy
{
    [JsonStringEnumMemberName("donated_at")]
    DonatedAt,
    [JsonStringEnumMemberName("created_at")]
    CreatedAt,
    [JsonStringEnumMemberName("amount")]
    Amount,
}
