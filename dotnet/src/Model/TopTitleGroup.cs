namespace Arcadia.ApiClient;

public sealed record TopTitleGroup
{
    /// <summary>in the period of the top</summary>
    [JsonPropertyName("snatches")]
    public required long Snatches { get; init; }

    /// <summary>without its edition groups</summary>
    [JsonPropertyName("title_group")]
    public required TitleGroupHierarchyLite TitleGroup { get; init; }
}
