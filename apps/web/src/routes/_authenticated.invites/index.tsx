import { createFileRoute } from "@tanstack/react-router"
import type { ReactElement } from "react"

import { Guard } from "#/components/guard"
import { SectionBoundary } from "#/components/section-boundary"
import { Typography } from "#/components/typography"
import { PERMISSION } from "#/constants/permission"
import { invitesQueryOptions } from "#/routes/_authenticated.invites/_apis/invites-api"
import { AddInviteForm } from "#/routes/_authenticated.invites/_components/add-invite-form"
import { InvitesTable } from "#/routes/_authenticated.invites/_components/invites-table"
import { INVITE_COPY } from "#/routes/_authenticated.invites/_constants/invite-copy"

const HEADING_ID = "invites-heading"

const InvitesScreen = (): ReactElement => (
	<main aria-labelledby={HEADING_ID} className="flex flex-col gap-6 p-8">
		<Typography variant="title" id={HEADING_ID}>
			{INVITE_COPY.TITLE}
		</Typography>
		<Typography variant="paragraph">{INVITE_COPY.INTRO}</Typography>
		<Guard permissions={[PERMISSION.INVITE_WRITE]}>
			<AddInviteForm />
		</Guard>
		<Guard permissions={[PERMISSION.INVITE_READ]}>
			<SectionBoundary message={INVITE_COPY.LIST_FAILED}>
				<InvitesTable />
			</SectionBoundary>
		</Guard>
	</main>
)

export const Route = createFileRoute("/_authenticated/invites/")({
	loader: ({ context }) =>
		context.queryClient.ensureQueryData(invitesQueryOptions),
	component: InvitesScreen,
})
