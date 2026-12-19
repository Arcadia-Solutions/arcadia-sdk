package arcadia

type GetShopPricing200Response struct {
	Data        ShopPricing  `json:"data"`
	SideEffects []SideEffect `json:"side_effects"`
}
