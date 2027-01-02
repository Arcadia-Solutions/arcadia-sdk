namespace Arcadia.ApiClient;

public sealed partial class ArcadiaClient
{
    /// <summary>Returns the artists in the same order as the ones sent. An artist that already exists is returned as it is, which can be seen with its `created_at` attribute.</summary>
    public Task<CreateArtists201Response> CreateArtistsAsync(List<UserCreatedArtist> userCreatedArtist, CancellationToken cancellationToken = default) =>
        SendJsonAsync<CreateArtists201Response>(new("POST", "/api/artists")
        {
            Body = userCreatedArtist,
        }, cancellationToken);

    public Task DeleteArtistAsync(long artistId, CancellationToken cancellationToken = default) =>
        SendWithoutResultAsync(new("DELETE", "/api/artists")
        {
            Query =
            [
                ("artist_id", artistId),
            ],
        }, cancellationToken);

    public Task<EditArtist200Response> EditArtistAsync(EditedArtist editedArtist, CancellationToken cancellationToken = default) =>
        SendJsonAsync<EditArtist200Response>(new("PUT", "/api/artists")
        {
            Body = editedArtist,
        }, cancellationToken);

    public Task<GetArtist200Response> GetArtistAsync(long id, CancellationToken cancellationToken = default) =>
        SendJsonAsync<GetArtist200Response>(new("GET", "/api/artists")
        {
            Query =
            [
                ("id", id),
            ],
        }, cancellationToken);

    /// <summary>The artists whose title groups were snatched the most in the period, cached when they are not filtered by tags</summary>
    public Task<GetTopArtists200Response> GetTopArtistsAsync(TopPeriod period, TagMatchMode tagMatchMode, List<string>? tags = null, CancellationToken cancellationToken = default) =>
        SendJsonAsync<GetTopArtists200Response>(new("GET", "/api/artists/top")
        {
            Query =
            [
                ("period", period),
                ("tag_match_mode", tagMatchMode),
                ("tags[]", tags),
            ],
        }, cancellationToken);

    /// <summary>The artists whose title groups were snatched the most between the two dates</summary>
    public Task<GetTopArtists200Response> GetTopArtistsOfCustomPeriodAsync(DateOnly from, DateOnly to, TagMatchMode tagMatchMode, List<string>? tags = null, CancellationToken cancellationToken = default) =>
        SendJsonAsync<GetTopArtists200Response>(new("GET", "/api/artists/top/custom-period")
        {
            Query =
            [
                ("from", from),
                ("to", to),
                ("tag_match_mode", tagMatchMode),
                ("tags[]", tags),
            ],
        }, cancellationToken);
}
