package arcadia

type UploadDiscountTier struct {
	DiscountPercent int32 `json:"discount_percent"`
	ThresholdGb     int64 `json:"threshold_gb"`
}
