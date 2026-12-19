namespace Arcadia.ApiClient;

[JsonConverter(typeof(JsonStringEnumConverter<Features>))]
public enum Features
{
    [JsonStringEnumMemberName("HDR")]
    HDR,
    [JsonStringEnumMemberName("HDR 10")]
    HDR10,
    [JsonStringEnumMemberName("HDR 10+")]
    HDR102,
    [JsonStringEnumMemberName("DV")]
    DV,
    [JsonStringEnumMemberName("Commentary")]
    Commentary,
    [JsonStringEnumMemberName("Remux")]
    Remux,
    [JsonStringEnumMemberName("3D")]
    _3D,
    [JsonStringEnumMemberName("OCR")]
    OCR,
    [JsonStringEnumMemberName("Cue")]
    Cue,
}
