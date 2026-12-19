package arcadia

type CssSheetsEnriched struct {
	CssSheets        []CssSheet `json:"css_sheets"`
	DefaultSheetName string     `json:"default_sheet_name"`
}
