package arcadia

// UserPermissionMatchMode How the users of a search are matched against the searched permissions.
type UserPermissionMatchMode string

const (
	UserPermissionMatchModeAny UserPermissionMatchMode = "any"
	UserPermissionMatchModeAll UserPermissionMatchMode = "all"
)
