namespace Arcadia.ApiClient;

public sealed record DeleteForumCategoryQuery
{
    [JsonPropertyName("id")]
    public required int Id { get; init; }
}
