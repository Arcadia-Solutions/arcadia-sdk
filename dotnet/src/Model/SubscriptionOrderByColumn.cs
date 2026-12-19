namespace Arcadia.ApiClient;

/// <summary>`name` is the name or title of the subscribed item</summary>
[JsonConverter(typeof(JsonStringEnumConverter<SubscriptionOrderByColumn>))]
public enum SubscriptionOrderByColumn
{
    [JsonStringEnumMemberName("name")]
    Name,
    [JsonStringEnumMemberName("subscribed_at")]
    SubscribedAt,
}
