namespace Arcadia.ApiClient;

public sealed partial class ArcadiaClient
{
    public Task<CreateUserApplication201Response> CreateUserApplicationAsync(UserCreatedUserApplication userCreatedUserApplication, CancellationToken cancellationToken = default) =>
        SendJsonAsync<CreateUserApplication201Response>(new("POST", "/api/auth/apply")
        {
            Body = userCreatedUserApplication,
        }, cancellationToken);

    public Task<GetUserApplications200Response> GetUserApplicationsAsync(long? pageSize = null, long? page = null, string? status = null, CancellationToken cancellationToken = default) =>
        SendJsonAsync<GetUserApplications200Response>(new("GET", "/api/user-applications")
        {
            Query =
            [
                ("page_size", pageSize),
                ("page", page),
                ("status", status),
            ],
        }, cancellationToken);

    public Task<CreateUserApplication201Response> UpdateUserApplicationStatusAsync(UpdateUserApplication updateUserApplication, CancellationToken cancellationToken = default) =>
        SendJsonAsync<CreateUserApplication201Response>(new("PUT", "/api/user-applications")
        {
            Body = updateUserApplication,
        }, cancellationToken);
}
