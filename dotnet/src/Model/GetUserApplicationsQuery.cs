namespace Arcadia.ApiClient;

public sealed record GetUserApplicationsQuery
{
    [JsonPropertyName("page")]
    public long? Page { get; init; }

    [JsonPropertyName("page_size")]
    public long? PageSize { get; init; }

    [JsonPropertyName("status")]
    public UserApplicationStatus? Status { get; init; }
}
