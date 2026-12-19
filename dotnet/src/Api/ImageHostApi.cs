namespace Arcadia.ApiClient;

public sealed partial class ArcadiaClient
{
    public Task<UploadImage200Response> UploadImageAsync(FileUpload image, CancellationToken cancellationToken = default) =>
        SendJsonAsync<UploadImage200Response>(new("POST", "/api/image-host/upload")
        {
            Form =
            [
                ("image", image),
            ],
        }, cancellationToken);
}
