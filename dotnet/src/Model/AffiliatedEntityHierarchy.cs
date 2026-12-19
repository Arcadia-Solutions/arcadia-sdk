namespace Arcadia.ApiClient;

public sealed record AffiliatedEntityHierarchy
{
    [JsonPropertyName("created_at")]
    public required DateTimeOffset CreatedAt { get; init; }

    [JsonPropertyName("created_by_id")]
    public required int CreatedById { get; init; }

    [JsonPropertyName("entity")]
    public required Entity Entity { get; init; }

    [JsonPropertyName("entity_id")]
    public required long EntityId { get; init; }

    [JsonPropertyName("id")]
    public required long Id { get; init; }

    [JsonPropertyName("roles")]
    public required List<EntityRole> Roles { get; init; }

    [JsonPropertyName("title_group_id")]
    public required int TitleGroupId { get; init; }
}
