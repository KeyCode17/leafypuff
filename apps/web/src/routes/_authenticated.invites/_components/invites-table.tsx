import { useStore } from "@tanstack/react-store"
import type { ReactElement } from "react"

import { DataTable } from "#/components/data-table"
import {
	applyPagination,
	applySorting,
	createTableStore,
} from "#/lib/table-state-store"
import { INVITE_COLUMNS } from "#/routes/_authenticated.invites/_constants/invite-columns"
import { INVITE_COPY } from "#/routes/_authenticated.invites/_constants/invite-copy"
import { useGetInvites } from "#/routes/_authenticated.invites/_hooks/use-get-invites"

const tableStore = createTableStore()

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
