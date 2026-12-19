namespace Arcadia.ApiClient;

[JsonConverter(typeof(JsonStringEnumConverter<InvitationSearchOrderByColumn>))]
public enum InvitationSearchOrderByColumn
{
    [JsonStringEnumMemberName("created_at")]
    CreatedAt,
    [JsonStringEnumMemberName("receiver_username")]
    ReceiverUsername,
    [JsonStringEnumMemberName("receiver_email")]
    ReceiverEmail,
    [JsonStringEnumMemberName("inviter_username")]
    InviterUsername,
    [JsonStringEnumMemberName("inviter_notes")]
    InviterNotes,
    [JsonStringEnumMemberName("expires_at")]
    ExpiresAt,
}
