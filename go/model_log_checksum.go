package arcadia

type LogChecksum string

const (
	LogChecksumValid   LogChecksum = "valid"
	LogChecksumInvalid LogChecksum = "invalid"
	LogChecksumMissing LogChecksum = "missing"
)
