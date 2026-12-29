namespace Arcadia.ApiClient;

public sealed partial class ArcadiaClient
{
    public Task<CreateArtistAffiliation201Response> CreateArtistAffiliationAsync(List<UserCreatedAffiliatedArtist> userCreatedAffiliatedArtist, CancellationToken cancellationToken = default) =>
        SendJsonAsync<CreateArtistAffiliation201Response>(new("POST", "/api/affiliated-artists")
        {
            Body = userCreatedAffiliatedArtist,
        }, cancellationToken);

    public Task DeleteArtistAffiliationAsync(RemoveAffiliatedArtistsForm removeAffiliatedArtistsForm, CancellationToken cancellationToken = default) =>
        SendWithoutResultAsync(new("DELETE", "/api/affiliated-artists")
        {
            Body = removeAffiliatedArtistsForm,
        }, cancellationToken);
}
