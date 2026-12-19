namespace Arcadia.ApiClient;

[JsonConverter(typeof(JsonStringEnumConverter<EntityRole>))]
public enum EntityRole
{
    [JsonStringEnumMemberName("producer")]
    Producer,
    [JsonStringEnumMemberName("developer")]
    Developer,
    [JsonStringEnumMemberName("designer")]
    Designer,
    [JsonStringEnumMemberName("label")]
    Label,
    [JsonStringEnumMemberName("network")]
    Network,
}
