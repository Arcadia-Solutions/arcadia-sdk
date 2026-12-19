namespace Arcadia.ApiClient;

public sealed partial class ArcadiaClient
{
    public Task<EditWikiArticle200Response> CreateWikiArticleAsync(UserCreatedWikiArticle userCreatedWikiArticle, CancellationToken cancellationToken = default) =>
        SendJsonAsync<EditWikiArticle200Response>(new("POST", "/api/wiki/articles")
        {
            Body = userCreatedWikiArticle,
        }, cancellationToken);

    public Task<EditWikiArticle200Response> EditWikiArticleAsync(EditedWikiArticle editedWikiArticle, CancellationToken cancellationToken = default) =>
        SendJsonAsync<EditWikiArticle200Response>(new("PUT", "/api/wiki/articles")
        {
            Body = editedWikiArticle,
        }, cancellationToken);

    public Task<GetWikiArticle200Response> GetWikiArticleAsync(long id, CancellationToken cancellationToken = default) =>
        SendJsonAsync<GetWikiArticle200Response>(new("GET", "/api/wiki/articles")
        {
            Query =
            [
                ("id", id),
            ],
        }, cancellationToken);

    public Task LinkSimilarWikiArticlesAsync(SimilarWikiArticlesLink similarWikiArticlesLink, CancellationToken cancellationToken = default) =>
        SendWithoutResultAsync(new("POST", "/api/wiki/articles/similar")
        {
            Body = similarWikiArticlesLink,
        }, cancellationToken);

    public Task UnlinkSimilarWikiArticlesAsync(SimilarWikiArticlesLink similarWikiArticlesLink, CancellationToken cancellationToken = default) =>
        SendWithoutResultAsync(new("DELETE", "/api/wiki/articles/similar")
        {
            Body = similarWikiArticlesLink,
        }, cancellationToken);
}
