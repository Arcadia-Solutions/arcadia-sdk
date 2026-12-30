package arcadia

type TopTitleGroup struct {
	// in the period of the top
	Snatches int64 `json:"snatches"`
	// without its edition groups
	TitleGroup TitleGroupHierarchyLite `json:"title_group"`
}
