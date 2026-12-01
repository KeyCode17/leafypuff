package com.leafypuff.data

import com.leafypuff.domain.Character
import com.leafypuff.core.Character as CoreCharacter

fun CoreCharacter.toDomain(): Character = when (this) {
    CoreCharacter.BUNNY -> Character.Bunny
    CoreCharacter.CAT -> Character.Cat
    CoreCharacter.TURTLE -> Character.Turtle
}

fun Character.toCore(): CoreCharacter = when (this) {
    Character.Bunny -> CoreCharacter.BUNNY
    Character.Cat -> CoreCharacter.CAT
    Character.Turtle -> CoreCharacter.TURTLE
}
