namespace Arcadia.ApiClient;

public sealed partial class ArcadiaClient
{
    public Task<CreateGift200Response> CreateGiftAsync(UserCreatedGift userCreatedGift, CancellationToken cancellationToken = default) =>
        SendJsonAsync<CreateGift200Response>(new("POST", "/api/gifts")
        {
            Body = userCreatedGift,
        }, cancellationToken);
}
