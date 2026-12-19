namespace Arcadia.ApiClient;

public sealed partial class ArcadiaClient
{
    public Task<EditDonation200Response> CreateDonationAsync(UserCreatedDonation userCreatedDonation, CancellationToken cancellationToken = default) =>
        SendJsonAsync<EditDonation200Response>(new("POST", "/api/donations")
        {
            Body = userCreatedDonation,
        }, cancellationToken);

    public Task DeleteDonationAsync(DeletedDonation deletedDonation, CancellationToken cancellationToken = default) =>
        SendWithoutResultAsync(new("DELETE", "/api/donations")
        {
            Body = deletedDonation,
        }, cancellationToken);

    public Task<EditDonation200Response> EditDonationAsync(EditedDonation editedDonation, CancellationToken cancellationToken = default) =>
        SendJsonAsync<EditDonation200Response>(new("PUT", "/api/donations")
        {
            Body = editedDonation,
        }, cancellationToken);

    public Task<SearchDonations200Response> SearchDonationsAsync(int page, int pageSize, int? donatedById = null, int? createdById = null, double? minAmount = null, double? maxAmount = null, string? donatedAtStart = null, string? donatedAtEnd = null, DonationOrderBy? orderByColumn = null, OrderByDirection? orderByDirection = null, CancellationToken cancellationToken = default) =>
        SendJsonAsync<SearchDonations200Response>(new("GET", "/api/donations")
        {
            Query =
            [
                ("page", page),
                ("page_size", pageSize),
                ("donated_by_id", donatedById),
                ("created_by_id", createdById),
                ("min_amount", minAmount),
                ("max_amount", maxAmount),
                ("donated_at_start", donatedAtStart),
                ("donated_at_end", donatedAtEnd),
                ("order_by_column", orderByColumn),
                ("order_by_direction", orderByDirection),
            ],
        }, cancellationToken);
}
