namespace Arcadia.ApiClient;

public sealed record DeleteForumSubCategoryQuery
{
    [JsonPropertyName("id")]
    public required int Id { get; init; }
}
