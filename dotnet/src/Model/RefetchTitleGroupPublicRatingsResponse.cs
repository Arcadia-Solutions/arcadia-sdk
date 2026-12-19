namespace Arcadia.ApiClient;

public sealed record RefetchTitleGroupPublicRatingsResponse
{
    /// <summary>the links whose provider failed, their stored rating, if any, is kept</summary>
    [JsonPropertyName("failures")]
    public required List<PublicRatingFetchFailure> Failures { get; init; }

    /// <summary>every rating of the title group, including the ones refetched successfully</summary>
    [JsonPropertyName("public_ratings")]
    public required List<PublicRating> PublicRatings { get; init; }
}
