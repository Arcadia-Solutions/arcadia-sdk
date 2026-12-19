namespace Arcadia.ApiClient;

public sealed partial class ArcadiaClient
{
    public Task BuyFreeleechTokensAsync(BuyFreeleechTokensRequest buyFreeleechTokensRequest, CancellationToken cancellationToken = default) =>
        SendWithoutResultAsync(new("POST", "/api/shop/buy-freeleech-tokens")
        {
            Body = buyFreeleechTokensRequest,
        }, cancellationToken);

    public Task BuyPromotionAsync(CancellationToken cancellationToken = default) =>
        SendWithoutResultAsync(new("POST", "/api/shop/buy-promotion"), cancellationToken);

    public Task BuyUploadAsync(BuyUploadRequest buyUploadRequest, CancellationToken cancellationToken = default) =>
        SendWithoutResultAsync(new("POST", "/api/shop/buy-upload")
        {
            Body = buyUploadRequest,
        }, cancellationToken);

    public Task<GetShopPricing200Response> GetShopPricingAsync(CancellationToken cancellationToken = default) =>
        SendJsonAsync<GetShopPricing200Response>(new("GET", "/api/shop/pricing"), cancellationToken);
}
