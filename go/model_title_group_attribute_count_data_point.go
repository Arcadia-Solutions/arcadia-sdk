package arcadia

// TitleGroupAttributeCountDataPoint How many title groups share an attribute value, such as a content type.
type TitleGroupAttributeCountDataPoint struct {
	AttributeValue string `json:"attribute_value"`
	Count          int64  `json:"count"`
}
