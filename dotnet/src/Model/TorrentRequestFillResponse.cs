namespace Arcadia.ApiClient;

public sealed record TorrentRequestFillResponse
{
    [JsonPropertyName("filler_is_uploader")]
    public required bool FillerIsUploader { get; init; }
}
