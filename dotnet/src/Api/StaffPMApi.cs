namespace Arcadia.ApiClient;

public sealed partial class ArcadiaClient
{
    public Task<CreateStaffPM201Response> CreateStaffPMAsync(UserCreatedStaffPm userCreatedStaffPm, CancellationToken cancellationToken = default) =>
        SendJsonAsync<CreateStaffPM201Response>(new("POST", "/api/staff-pms")
        {
            Body = userCreatedStaffPm,
        }, cancellationToken);

    public Task<CreateStaffPMMessage201Response> CreateStaffPMMessageAsync(UserCreatedStaffPmMessage userCreatedStaffPmMessage, CancellationToken cancellationToken = default) =>
        SendJsonAsync<CreateStaffPMMessage201Response>(new("POST", "/api/staff-pms/messages")
        {
            Body = userCreatedStaffPmMessage,
        }, cancellationToken);

    public Task<GetStaffPM200Response> GetStaffPMAsync(long id, CancellationToken cancellationToken = default) =>
        SendJsonAsync<GetStaffPM200Response>(new("GET", "/api/staff-pms/{id}")
        {
            PathParameters = [("id", id)],
        }, cancellationToken);

    public Task<ListStaffPMs200Response> ListStaffPMsAsync(CancellationToken cancellationToken = default) =>
        SendJsonAsync<ListStaffPMs200Response>(new("GET", "/api/staff-pms"), cancellationToken);

    public Task<CreateStaffPM201Response> ResolveStaffPMAsync(long id, CancellationToken cancellationToken = default) =>
        SendJsonAsync<CreateStaffPM201Response>(new("PUT", "/api/staff-pms/{id}/resolve")
        {
            PathParameters = [("id", id)],
        }, cancellationToken);

    public Task<CreateStaffPM201Response> UnresolveStaffPMAsync(long id, CancellationToken cancellationToken = default) =>
        SendJsonAsync<CreateStaffPM201Response>(new("PUT", "/api/staff-pms/{id}/unresolve")
        {
            PathParameters = [("id", id)],
        }, cancellationToken);
}
