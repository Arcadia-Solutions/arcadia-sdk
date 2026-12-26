namespace Arcadia.ApiClient;

public sealed partial class ArcadiaClient
{
    public Task<CreateConversation200Response> CreateConversationAsync(UserCreatedConversation userCreatedConversation, CancellationToken cancellationToken = default) =>
        SendJsonAsync<CreateConversation200Response>(new("POST", "/api/conversations")
        {
            Body = userCreatedConversation,
        }, cancellationToken);

    public Task<CreateConversationMessage200Response> CreateConversationMessageAsync(UserCreatedConversationMessage userCreatedConversationMessage, CancellationToken cancellationToken = default) =>
        SendJsonAsync<CreateConversationMessage200Response>(new("POST", "/api/conversations/messages")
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
