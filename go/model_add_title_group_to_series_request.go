package arcadia

type AddTitleGroupToSeriesRequest struct {
	SeriesId     int64 `json:"series_id"`
	TitleGroupId int32 `json:"title_group_id"`
}
