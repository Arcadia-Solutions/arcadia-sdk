package arcadia

type CreateArtistAffiliation201Response struct {
	Data        []AffiliatedArtistHierarchy `json:"data"`
	SideEffects []SideEffect                `json:"side_effects"`
}
