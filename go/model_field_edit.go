package arcadia

// FieldEdit The values of an edited field before and after the edit, only documents the entries of `edits`
type FieldEdit struct {
	New any `json:"new"`
	Old any `json:"old"`
}
