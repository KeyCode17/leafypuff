import {
	type UseMutationResult,
	useMutation,
	useQueryClient,
} from "@tanstack/react-query"

import {
	type TInvite,
	invitesKeys,
	postInvite,
} from "#/routes/_authenticated.invites/_apis/invites-api"

export const useAddInvite = (): UseMutationResult<TInvite, Error, string> => {
	const queryClient = useQueryClient()
	return useMutation({
		mutationKey: invitesKeys.add(),
		mutationFn: postInvite,
		onSuccess: () =>
			queryClient.invalidateQueries({ queryKey: invitesKeys.all }),
	})
}
