pub mod room;

    struct Location { //Skeleton assuming that a room exists in 3 dimensions.
        lat: i32,
        long: i32,
        level: i32,
    }

    enum RoomType { //Basic set of possible rooms
        Empty,
        Treasure,
        Trap,
        Monster,
        Corridor,
    }

    enum DoorDirection { //Allow multiple of these
        North,
        South,
        East,
        West,
    }


