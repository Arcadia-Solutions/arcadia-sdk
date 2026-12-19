namespace Arcadia.ApiClient;

[JsonConverter(typeof(JsonStringEnumConverter<AvailableShopItem>))]
public enum AvailableShopItem
{
    [JsonStringEnumMemberName("upload_amount")]
    UploadAmount,
    [JsonStringEnumMemberName("freeleech_tokens")]
    FreeleechTokens,
    [JsonStringEnumMemberName("user_class_promotion")]
    UserClassPromotion,
}
