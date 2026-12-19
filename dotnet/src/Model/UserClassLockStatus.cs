namespace Arcadia.ApiClient;

public sealed record UserClassLockStatus
{
    [JsonPropertyName("class_locked")]
    public required bool ClassLocked { get; init; }
}
