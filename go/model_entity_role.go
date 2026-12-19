package arcadia

type EntityRole string

const (
	EntityRoleProducer  EntityRole = "producer"
	EntityRoleDeveloper EntityRole = "developer"
	EntityRoleDesigner  EntityRole = "designer"
	EntityRoleLabel     EntityRole = "label"
	EntityRoleNetwork   EntityRole = "network"
)
