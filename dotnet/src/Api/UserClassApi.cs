namespace Arcadia.ApiClient;

public sealed partial class ArcadiaClient
{
    public Task<CreateUserClass201Response> CreateUserClassAsync(UserCreatedUserClass userCreatedUserClass, CancellationToken cancellationToken = default) =>
        SendJsonAsync<CreateUserClass201Response>(new("POST", "/api/user-classes")
        {
            Body = userCreatedUserClass,
        }, cancellationToken);

    public Task DeleteUserClassAsync(string name, DeleteUserClass deleteUserClass, CancellationToken cancellationToken = default) =>
        SendWithoutResultAsync(new("DELETE", "/api/user-classes/{name}")
        {
            PathParameters = [("name", name)],
            Body = deleteUserClass,
        }, cancellationToken);

    public Task<CreateUserClass201Response> EditUserClassAsync(string name, EditedUserClass editedUserClass, CancellationToken cancellationToken = default) =>
        SendJsonAsync<CreateUserClass201Response>(new("PUT", "/api/user-classes/{name}")
        {
            PathParameters = [("name", name)],
            Body = editedUserClass,
        }, cancellationToken);

    public Task<GetAllUserClasses200Response> GetAllUserClassesAsync(CancellationToken cancellationToken = default) =>
        SendJsonAsync<GetAllUserClasses200Response>(new("GET", "/api/user-classes"), cancellationToken);
}
