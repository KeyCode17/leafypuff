export const INVITES_PATH = "/v1/admin/invites"

export const invitePath = (email: string): string =>
	`${INVITES_PATH}/${encodeURIComponent(email)}`
