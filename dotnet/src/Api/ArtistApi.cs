namespace Arcadia.ApiClient;

public sealed partial class ArcadiaClient
{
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
