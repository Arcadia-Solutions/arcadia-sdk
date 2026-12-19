namespace Arcadia.ApiClient;

[JsonConverter(typeof(JsonStringEnumConverter<AudioBitrateSampling>))]
public enum AudioBitrateSampling
{
    [JsonStringEnumMemberName("64")]
    _64,
    [JsonStringEnumMemberName("128")]
    _128,
    [JsonStringEnumMemberName("192")]
    _192,
    [JsonStringEnumMemberName("256")]
    _256,
    [JsonStringEnumMemberName("320")]
    _320,
    [JsonStringEnumMemberName("APS (VBR)")]
    APSVBR,
    [JsonStringEnumMemberName("V2 (VBR)")]
    V2VBR,
    [JsonStringEnumMemberName("V1 (VBR)")]
    V1VBR,
    [JsonStringEnumMemberName("APX (VBR)")]
    APXVBR,
    [JsonStringEnumMemberName("V0 (VBR)")]
    V0VBR,
    [JsonStringEnumMemberName("Lossless")]
    Lossless,
    [JsonStringEnumMemberName("24bit Lossless")]
    _24bitLossless,
    [JsonStringEnumMemberName("DSD64")]
    DSD64,
    [JsonStringEnumMemberName("DSD128")]
    DSD128,
    [JsonStringEnumMemberName("DSD256")]
    DSD256,
    [JsonStringEnumMemberName("DSD512")]
    DSD512,
    [JsonStringEnumMemberName("Other")]
    Other,
}
