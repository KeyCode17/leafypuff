import { z } from "zod"

import { INVITE_COPY } from "#/routes/_authenticated.invites/_constants/invite-copy"

export const inviteSchema = z.object({
	email: z.string().trim().pipe(z.email(INVITE_COPY.INVALID_EMAIL)),
})

export type TInviteValues = z.input<typeof inviteSchema>

export const EMPTY_INVITE: TInviteValues = { email: "" }
