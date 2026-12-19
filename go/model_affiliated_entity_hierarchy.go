package arcadia

import "time"

type AffiliatedEntityHierarchy struct {
	CreatedAt    time.Time    `json:"created_at"`
	CreatedById  int32        `json:"created_by_id"`
	Entity       Entity       `json:"entity"`
	EntityId     int64        `json:"entity_id"`
	Id           int64        `json:"id"`
	Roles        []EntityRole `json:"roles"`
	TitleGroupId int32        `json:"title_group_id"`
}
