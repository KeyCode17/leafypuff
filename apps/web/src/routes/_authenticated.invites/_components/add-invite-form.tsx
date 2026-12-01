import type { ReactElement } from "react"

import { ErrorMessage } from "#/components/error-message"
import { SubmitButton } from "#/components/submit-button"
import { TextField } from "#/components/text-field"
import { INVITE_COPY } from "#/routes/_authenticated.invites/_constants/invite-copy"
import { useAddInviteForm } from "#/routes/_authenticated.invites/_hooks/use-add-invite-form"

const EMAIL_FIELD = "email"

export const AddInviteForm = (): ReactElement => {
	const { form, addInvite } = useAddInviteForm()

	return (
		<form
			noValidate
			className="flex flex-col gap-4"
			onSubmit={(event) => {
				event.preventDefault()
				void form.handleSubmit()
			}}
		>
			<form.Field name={EMAIL_FIELD}>
				{(field) => (
					<TextField
						name={field.name}
						label={INVITE_COPY.EMAIL_LABEL}
						type="email"
						autoComplete="off"
						value={field.state.value}
						error={field.state.meta.errors[0]?.message}
						onChange={field.handleChange}
						onBlur={field.handleBlur}
					/>
				)}
			</form.Field>
			{addInvite.isError && <ErrorMessage message={addInvite.error.message} />}
			<form.Subscribe
				selector={(state) => [state.canSubmit, state.isSubmitting]}
			>
				{([canSubmit, isSubmitting]) => (
					<SubmitButton
						label={INVITE_COPY.ADD}
						pendingLabel={INVITE_COPY.ADDING}
						pending={isSubmitting === true}
						disabled={canSubmit === false}
					/>
				)}
			</form.Subscribe>
		</form>
	)
}
