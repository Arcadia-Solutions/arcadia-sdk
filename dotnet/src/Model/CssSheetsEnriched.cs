namespace Arcadia.ApiClient;

public sealed record CssSheetsEnriched
{
    [JsonPropertyName("css_sheets")]
    public required List<CssSheet> CssSheets { get; init; }

    [JsonPropertyName("default_sheet_name")]
    public required string DefaultSheetName { get; init; }
}
