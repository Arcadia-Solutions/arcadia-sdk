package arcadia

type FreeleechTokensPriceCalculation struct {
	BasePrice       int64 `json:"base_price"`
	DiscountPercent int32 `json:"discount_percent"`
	FinalPrice      int64 `json:"final_price"`
	Quantity        int32 `json:"quantity"`
}
