import { queryOptions } from "@tanstack/react-query"

import { request, requestWithoutData } from "#/lib/api-client"
import {
	INVITES_PATH,
	invitePath,
} from "#/routes/_authenticated.invites/_utils/invite-path"

export type TInvite = {
	email: string
	invited_at_ms: number
	invited_by: string | null
	used_at_ms: number | null
}

const STALE_TIME_MS = 30_000

export const invitesKeys = {
	all: ["invites"] as const,
	list: () => [...invitesKeys.all, "list"] as const,
	add: () => [...invitesKeys.all, "add"] as const,
	remove: (email: string) => [...invitesKeys.all, "remove", email] as const,
}

export const getInvites = (): Promise<TInvite[]> =>
	request<TInvite[]>({ path: INVITES_PATH, method: "GET", authenticated: true })

export const postInvite = (email: string): Promise<TInvite> =>
	request<TInvite>({
		path: INVITES_PATH,
		method: "POST",
		body: { email },
		authenticated: true,
	})

export const deleteInvite = (email: string): Promise<void> =>
	requestWithoutData({
		path: invitePath(email),
		method: "DELETE",
		authenticated: true,
	})

export const invitesQueryOptions = queryOptions({
	queryKey: invitesKeys.list(),
	queryFn: getInvites,
	staleTime: STALE_TIME_MS,
})
