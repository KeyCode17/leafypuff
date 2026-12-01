import { useStore } from "@tanstack/react-store"
import type { ColumnDef } from "@tanstack/react-table"
import type { ReactElement } from "react"

import { DataTable } from "#/components/data-table"
import { Typography } from "#/components/typography"
import {
	applyPagination,
	applySorting,
	createTableStore,
} from "#/lib/table-state-store"
import type { TInvite } from "#/routes/_authenticated.invites/_apis/invites-api"
import { RemoveInviteButton } from "#/routes/_authenticated.invites/_components/remove-invite-button"
import { INVITE_COPY } from "#/routes/_authenticated.invites/_constants/invite-copy"
import { useGetInvites } from "#/routes/_authenticated.invites/_hooks/use-get-invites"

const tableStore = createTableStore()

const day = (ms: number | null): string | undefined => {
	if (ms === null) {
		return undefined
	}
	return new Date(ms).toLocaleDateString()
}

export const INVITE_COLUMNS: ColumnDef<TInvite>[] = [
	{
		id: "email",
		header: INVITE_COPY.COLUMN_EMAIL,
		cell: ({ row }) => (
			<Typography variant="paragraph">{row.original.email}</Typography>
		),
	},
	{
		id: "invited_at_ms",
		header: INVITE_COPY.COLUMN_INVITED,
		cell: ({ row }) => (
			<Typography variant="caption">
				{day(row.original.invited_at_ms)}
			</Typography>
		),
	},
	{
		id: "used_at_ms",
		header: INVITE_COPY.COLUMN_USED,
		cell: ({ row }) => (
			<Typography variant="caption">{day(row.original.used_at_ms)}</Typography>
		),
	},
	{
		id: "actions",
		header: "",
		cell: ({ row }) => <RemoveInviteButton email={row.original.email} />,
	},
]

export const InvitesTable = (): ReactElement => {
	const invites = useGetInvites()
	const sorting = useStore(tableStore, (state) => state.sorting)
	const pagination = useStore(tableStore, (state) => state.pagination)

	return (
		<DataTable
			columns={INVITE_COLUMNS}
			rows={invites.data}
			rowCount={invites.data.length}
			sorting={sorting}
			onSortingChange={(next) => applySorting(tableStore, next)}
			pagination={pagination}
			onPaginationChange={(next) => applyPagination(tableStore, next)}
			emptyMessage={INVITE_COPY.EMPTY}
		/>
	)
}
