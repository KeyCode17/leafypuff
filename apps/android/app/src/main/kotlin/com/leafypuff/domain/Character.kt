package com.leafypuff.domain

enum class Character(val id: String, val label: String) {
    Bunny("bunny", "Bunny"),
    Cat("cat", "Cat"),
    Turtle("turtle", "Turtle"),
    ;

    companion object {
        fun byId(id: String?): Character = entries.firstOrNull { it.id == id } ?: Bunny
    }
}
