namespace Arcadia.ApiClient;

public sealed partial class ArcadiaClient
{
    /// <summary>Creates the conversation with its first message</summary>
    public Task<CreateConversation201Response> CreateConversationAsync(UserCreatedConversation userCreatedConversation, CancellationToken cancellationToken = default) =>
        SendJsonAsync<CreateConversation201Response>(new("POST", "/api/conversations")
        {
            Body = userCreatedConversation,
        }, cancellationToken);

    public Task<CreateConversationMessage201Response> CreateConversationMessageAsync(UserCreatedConversationMessage userCreatedConversationMessage, CancellationToken cancellationToken = default) =>
        SendJsonAsync<CreateConversationMessage201Response>(new("POST", "/api/conversations/messages")
        {
            Body = userCreatedConversationMessage,
        }, cancellationToken);

    public Task<CreateMassConversation200Response> CreateMassConversationAsync(MassMessageRequest massMessageRequest, CancellationToken cancellationToken = default) =>
        SendJsonAsync<CreateMassConversation200Response>(new("POST", "/api/conversations/mass")
        {
            Body = massMessageRequest,
        }, cancellationToken);

    public Task DeleteConversationsAsync(DeleteConversationsForm deleteConversationsForm, CancellationToken cancellationToken = default) =>
        SendWithoutResultAsync(new("DELETE", "/api/conversations")
        {
            Body = deleteConversationsForm,
        }, cancellationToken);

    public Task<GetConversation200Response> GetConversationAsync(long id, CancellationToken cancellationToken = default) =>
        SendJsonAsync<GetConversation200Response>(new("GET", "/api/conversations")
        {
            Query =
            [
                ("id", id),
            ],
        }, cancellationToken);

    public Task UpdateConversationsReadStatusAsync(UpdateConversationsReadStatusForm updateConversationsReadStatusForm, CancellationToken cancellationToken = default) =>
        SendWithoutResultAsync(new("PUT", "/api/conversations/read-status")
        {
            Body = updateConversationsReadStatusForm,
        }, cancellationToken);
}
