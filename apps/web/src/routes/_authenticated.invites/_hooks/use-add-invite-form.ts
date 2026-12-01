import { useForm } from "@tanstack/react-form"

import { useAddInvite } from "#/routes/_authenticated.invites/_hooks/use-add-invite"
import {
	EMPTY_INVITE,
	inviteSchema,
} from "#/routes/_authenticated.invites/_schema/invite-schema"

export const useAddInviteForm = () => {
	const addInvite = useAddInvite()
	const form = useForm({
		defaultValues: EMPTY_INVITE,
		validators: { onChange: inviteSchema, onSubmit: inviteSchema },
		onSubmit: async ({ value, formApi }) => {
			await addInvite.mutateAsync(value.email)
			formApi.reset()
		},
	})
	return { form, addInvite }
}
