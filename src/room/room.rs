mod room {

    struct location { //Skeleton assuming that a room exists in 3 dimensions.
        lat: i32,
        long: i32,
        level: i32,
    }

    enum room_type { //Basic set of possible rooms
        Empty,
        Treasure,
        Trap,
        Monster,
        Corridor,
    }

    enum door_direction { //Allow multiple of these
        North,
        South,
        East,
        West,
    }

}
