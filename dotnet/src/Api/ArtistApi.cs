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
}
