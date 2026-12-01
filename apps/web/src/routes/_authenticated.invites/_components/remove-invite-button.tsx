import { useStore } from "@tanstack/react-store"
import { Fragment, type ReactElement } from "react"
import { match } from "ts-pattern"

import { ErrorMessage } from "#/components/error-message"
import { Guard } from "#/components/guard"
import { PERMISSION } from "#/constants/permission"
import { INVITE_COPY } from "#/routes/_authenticated.invites/_constants/invite-copy"
import { useRemoveInvite } from "#/routes/_authenticated.invites/_hooks/use-remove-invite"
import {
	askToRemove,
	cancelRemoval,
	removalStore,
} from "#/routes/_authenticated.invites/_stores/removal-store"

type TRemoveInviteButtonProps = {
	email: string
}

const BUTTON_CLASS = "border px-2 py-1 text-xs uppercase tracking-wide"

export const RemoveInviteButton = (
	props: TRemoveInviteButtonProps,
): ReactElement => {
	const confirming = useStore(
		removalStore,
		(state) => state.confirming === props.email,
	)
	const removal = useRemoveInvite(props.email)

	return (
		<Guard permissions={[PERMISSION.INVITE_WRITE]}>
			{match(confirming)
				.with(true, () => (
					<Fragment>
						<button
							type="button"
							disabled={removal.isPending}
							onClick={() => removal.mutate()}
							className={BUTTON_CLASS}
						>
							{INVITE_COPY.CONFIRM_REMOVE}
						</button>
						<button
							type="button"
							onClick={cancelRemoval}
							className={BUTTON_CLASS}
						>
							{INVITE_COPY.CANCEL}
						</button>
					</Fragment>
				))
				.otherwise(() => (
					<button
						type="button"
						onClick={() => askToRemove(props.email)}
						className={BUTTON_CLASS}
					>
						{INVITE_COPY.REMOVE}
					</button>
				))}
			{removal.isError && <ErrorMessage message={removal.error.message} />}
		</Guard>
	)
}
