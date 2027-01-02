namespace Arcadia.ApiClient;

public sealed partial class ArcadiaClient
{
    public Task ConfirmEmailAsync(UserConfirmedEmail userConfirmedEmail, CancellationToken cancellationToken = default) =>
        SendWithoutResultAsync(new("POST", "/api/auth/confirm-email")
        {
            Body = userConfirmedEmail,
        }, cancellationToken);

    public Task<IRCAuthCallback200Response> IRCAuthCallbackAsync(IrcAuthRequest ircAuthRequest, CancellationToken cancellationToken = default) =>
        SendJsonAsync<IRCAuthCallback200Response>(new("POST", "/api/auth/irc")
        {
            Body = ircAuthRequest,
        }, cancellationToken);

    public Task<Login200Response> LoginAsync(Login login, CancellationToken cancellationToken = default) =>
        SendJsonAsync<Login200Response>(new("POST", "/api/auth/login")
        {
            Body = login,
        }, cancellationToken);

    public Task LogoutAsync(CancellationToken cancellationToken = default) =>
        SendWithoutResultAsync(new("POST", "/api/auth/logout"), cancellationToken);

    public Task<Login200Response> RefreshTokenAsync(RefreshToken refreshToken, CancellationToken cancellationToken = default) =>
        SendJsonAsync<Login200Response>(new("POST", "/api/auth/refresh-token")
        {
            Body = refreshToken,
        }, cancellationToken);

    public Task<Register201Response> RegisterAsync(Register register, CancellationToken cancellationToken = default) =>
        SendJsonAsync<Register201Response>(new("POST", "/api/auth/register")
        {
            Body = register,
        }, cancellationToken);

    public Task RequestPasswordResetAsync(UserRequestedPasswordReset userRequestedPasswordReset, CancellationToken cancellationToken = default) =>
        SendWithoutResultAsync(new("POST", "/api/auth/request-password-reset")
        {
            Body = userRequestedPasswordReset,
        }, cancellationToken);

    public Task ResetPasswordAsync(UserResetPassword userResetPassword, CancellationToken cancellationToken = default) =>
        SendWithoutResultAsync(new("POST", "/api/auth/reset-password")
        {
            Body = userResetPassword,
        }, cancellationToken);
}
