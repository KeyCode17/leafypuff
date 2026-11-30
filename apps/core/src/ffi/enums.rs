use crate::domain::{Character, Location, Mood, Sticker, Weather};

#[uniffi::remote(Enum)]
pub enum Character {
    Bunny,
    Cat,
    Turtle,
}

#[uniffi::remote(Enum)]
pub enum Mood {
    Happy,
    Calm,
    Grateful,
    Excited,
    Okay,
    Tired,
    Anxious,
    Sad,
    Angry,
    Sick,
    Lonely,
    Loved,
}

#[uniffi::remote(Enum)]
pub enum Weather {
    Sunny,
    Cloudy,
    Rainy,
    Windy,
}

#[uniffi::remote(Enum)]
pub enum Location {
    Home,
    Cafe,
    Office,
    Park,
    OnTheRoad,
}

#[uniffi::remote(Enum)]
pub enum Sticker {
    BunSit,
    BunSleep,
    Carrot,
    Heart,
    Star,
    Cloud,
    Flower,
    Moon,
    MoodHappy,
    MoodCalm,
    MoodGrateful,
    MoodExcited,
    MoodOkay,
    MoodTired,
    MoodAnxious,
    MoodSad,
    MoodAngry,
    MoodSick,
    MoodLonely,
    MoodLoved,
    CatHappy,
    CatCalm,
    CatGrateful,
    CatExcited,
    CatOkay,
    CatTired,
    CatAnxious,
    CatSad,
    CatAngry,
    CatSick,
    CatLonely,
    CatLoved,
    TurtleHappy,
    TurtleCalm,
    TurtleGrateful,
    TurtleExcited,
    TurtleOkay,
    TurtleTired,
    TurtleAnxious,
    TurtleSad,
    TurtleAngry,
    TurtleSick,
    TurtleLonely,
    TurtleLoved,
}
