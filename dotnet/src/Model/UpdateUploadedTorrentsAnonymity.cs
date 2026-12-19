namespace Arcadia.ApiClient;

public sealed record UpdateUploadedTorrentsAnonymity
{
    /// <summary>`true` marks every torrent uploaded by the user as anonymous, `false` marks them all as not anonymous.</summary>
    [JsonPropertyName("anonymous")]
    public required bool Anonymous { get; init; }
}
