namespace Arcadia.ApiClient;

public sealed record ReorderUserBadges
{
    [JsonPropertyName("badges")]
    public required List<ReorderUserBadgeEntry> Badges { get; init; }
}
