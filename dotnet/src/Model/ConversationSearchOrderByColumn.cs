namespace Arcadia.ApiClient;

[JsonConverter(typeof(JsonStringEnumConverter<ConversationSearchOrderByColumn>))]
public enum ConversationSearchOrderByColumn
{
    [JsonStringEnumMemberName("created_at")]
    CreatedAt,
    [JsonStringEnumMemberName("last_message")]
    LastMessage,
    [JsonStringEnumMemberName("messages_amount")]
    MessagesAmount,
    [JsonStringEnumMemberName("subject")]
    Subject,
}
