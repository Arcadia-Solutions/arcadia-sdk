namespace Arcadia.ApiClient;

public sealed partial class ArcadiaClient
{
    public Task<CreateArtistAffiliation200Response> CreateArtistAffiliationAsync(List<UserCreatedAffiliatedArtist> userCreatedAffiliatedArtist, CancellationToken cancellationToken = default) =>
        SendJsonAsync<CreateArtistAffiliation200Response>(new("POST", "/api/affiliated-artists")
        {
            Body = userCreatedAffiliatedArtist,
        }, cancellationToken);

    public Task DeleteArtistAffiliationAsync(RemoveAffiliatedArtistsForm removeAffiliatedArtistsForm, CancellationToken cancellationToken = default) =>
        SendWithoutResultAsync(new("DELETE", "/api/affiliated-artists")
        {
            Body = removeAffiliatedArtistsForm,
        }, cancellationToken);
}
