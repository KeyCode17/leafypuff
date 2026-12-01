import { describe, expect, it } from "vitest"

import { invitePath } from "#/routes/_authenticated.invites/_utils/invite-path"
import { inviteSchema } from "#/routes/_authenticated.invites/_schema/invite-schema"

describe("invitePath", () => {
	it("encodes the reserved characters of an email into one path segment", () => {
		expect(invitePath("a+b@c.d")).toBe("/v1/admin/invites/a%2Bb%40c.d")
	})
})

describe("inviteSchema", () => {
	it("accepts an address and refuses text without an at sign", () => {
		expect(
			inviteSchema.safeParse({ email: "friend@example.test" }).success,
		).toBe(true)
		expect(inviteSchema.safeParse({ email: "no-at" }).success).toBe(false)
	})

	it("accepts a pasted address with surrounding spaces, as the server trims it", () => {
		expect(
			inviteSchema.safeParse({ email: " friend@example.test " }).success,
		).toBe(true)
	})
})
