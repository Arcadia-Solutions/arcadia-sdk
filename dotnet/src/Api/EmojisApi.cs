namespace Arcadia.ApiClient;

public sealed partial class ArcadiaClient
{
    public Task<EditEmoji200Response> CreateEmojiAsync(string name, FileUpload? image = null, string? unicodeCharacter = null, CancellationToken cancellationToken = default) =>
        SendJsonAsync<EditEmoji200Response>(new("POST", "/api/emojis")
        {
            Form =
            [
                ("name", name),
                ("image", image),
                ("unicode_character", unicodeCharacter),
            ],
        }, cancellationToken);

    public Task DeleteEmojiAsync(int id, CancellationToken cancellationToken = default) =>
        SendWithoutResultAsync(new("DELETE", "/api/emojis")
        {
            Query =
            [
                ("id", id),
            ],
        }, cancellationToken);

    public Task<EditEmoji200Response> EditEmojiAsync(int id, string name, FileUpload? image = null, string? unicodeCharacter = null, CancellationToken cancellationToken = default) =>
        SendJsonAsync<EditEmoji200Response>(new("PUT", "/api/emojis")
        {
            Form =
            [
                ("id", id),
                ("name", name),
                ("image", image),
                ("unicode_character", unicodeCharacter),
            ],
        }, cancellationToken);

    public Task<HttpResponseMessage> GetEmojiImageAsync(int emojiId, CancellationToken cancellationToken = default) =>
        SendAsync(new("GET", "/api/emojis/{emoji_id}/image")
        {
            PathParameters = [("emoji_id", emojiId)],
        }, cancellationToken);

    public Task<GetEmojis200Response> GetEmojisAsync(CancellationToken cancellationToken = default) =>
        SendJsonAsync<GetEmojis200Response>(new("GET", "/api/emojis"), cancellationToken);

    public Task<GetEmojisUsage200Response> GetEmojisUsageAsync(CancellationToken cancellationToken = default) =>
        SendJsonAsync<GetEmojisUsage200Response>(new("GET", "/api/emojis/usage"), cancellationToken);

    public Task ReorderEmojisAsync(ReorderEmojis reorderEmojis, CancellationToken cancellationToken = default) =>
        SendWithoutResultAsync(new("PUT", "/api/emojis/reorder")
        {
            Body = reorderEmojis,
        }, cancellationToken);

    public Task SetEmojiEnabledAsync(EmojiEnabledUpdate emojiEnabledUpdate, CancellationToken cancellationToken = default) =>
        SendWithoutResultAsync(new("PUT", "/api/emojis/enabled")
        {
            Body = emojiEnabledUpdate,
        }, cancellationToken);
}
