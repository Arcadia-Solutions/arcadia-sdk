namespace Arcadia.ApiClient;

public sealed partial class ArcadiaClient
{
    public Task<CreateGift200Response> CreateGiftAsync(UserCreatedGift userCreatedGift, CancellationToken cancellationToken = default) =>
        SendJsonAsync<CreateGift200Response>(new("POST", "/api/gifts")
        {
            Body = userCreatedGift,
        }, cancellationToken);

    public Task<CreateMassGift201Response> CreateMassGiftAsync(MassGiftRequest massGiftRequest, CancellationToken cancellationToken = default) =>
        SendJsonAsync<CreateMassGift201Response>(new("POST", "/api/gifts/mass")
        {
            Body = massGiftRequest,
        }, cancellationToken);
}
