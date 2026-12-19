namespace Arcadia.ApiClient;

public sealed record TitleGroupsPerReleaseYearDataPoint
{
    [JsonPropertyName("count")]
    public required long Count { get; init; }

    /// <summary>null when the title group has no release date</summary>
    [JsonPropertyName("year")]
    public int? Year { get; init; }
}
