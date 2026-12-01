import { Store } from "@tanstack/store"

type TRemovalState = {
	confirming: string | null
}

export const removalStore = new Store<TRemovalState>({ confirming: null })

export const askToRemove = (email: string): void =>
	removalStore.setState(() => ({ confirming: email }))

export const cancelRemoval = (): void =>
	removalStore.setState(() => ({ confirming: null }))
