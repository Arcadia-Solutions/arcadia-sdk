namespace Arcadia.ApiClient;

public sealed record AdventCalendarDoorOpeningAttempt
{
    [JsonPropertyName("passphrase")]
    public string? Passphrase { get; init; }
}
