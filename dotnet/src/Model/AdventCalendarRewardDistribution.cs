namespace Arcadia.ApiClient;

[JsonConverter(typeof(JsonStringEnumConverter<AdventCalendarRewardDistribution>))]
public enum AdventCalendarRewardDistribution
{
    [JsonStringEnumMemberName("linear")]
    Linear,
    [JsonStringEnumMemberName("gaussian")]
    Gaussian,
    [JsonStringEnumMemberName("logarithmic")]
    Logarithmic,
}
