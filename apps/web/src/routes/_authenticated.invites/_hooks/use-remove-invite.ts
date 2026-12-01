import {
	type UseMutationResult,
	useMutation,
	useQueryClient,
} from "@tanstack/react-query"

import {
	deleteInvite,
	invitesKeys,
} from "#/routes/_authenticated.invites/_apis/invites-api"
import { cancelRemoval } from "#/routes/_authenticated.invites/_stores/removal-store"

export const useRemoveInvite = (
	email: string,
): UseMutationResult<void, Error, void> => {
	const queryClient = useQueryClient()
	return useMutation({
		mutationKey: invitesKeys.remove(email),
		mutationFn: () => deleteInvite(email),
		onSuccess: () => {
			cancelRemoval()
			return queryClient.invalidateQueries({ queryKey: invitesKeys.all })
		},
	})
}
