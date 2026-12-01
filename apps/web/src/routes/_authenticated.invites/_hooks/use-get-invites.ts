import {
	type UseSuspenseQueryResult,
	useSuspenseQuery,
} from "@tanstack/react-query"

import {
	type TInvite,
	invitesQueryOptions,
} from "#/routes/_authenticated.invites/_apis/invites-api"

export const useGetInvites = (): UseSuspenseQueryResult<TInvite[]> =>
	useSuspenseQuery(invitesQueryOptions)
