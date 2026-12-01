use super::*;
const FORWARD: Vec3 = Vec3 {
    x: 0.0,
    y: 0.0,
    z: 1.0,
};
const MOVE: Vec3 = Vec3 {
    x: 0.0,
    y: -0.2,
    z: 0.1,
};

#[test]
fn lowered_slider_limit_applies_to_retained_speed() {
    let mut boost = AirStrafer::default();
    for frame in 0..100 {
        boost.apply(
            MOVE,
            AirMoveInput {
                direction: FORWARD,
                dt: 0.02,
                frame: frame,
                grounded: false,
                jump_held: true,
                speed_limit: 40.0,
            },
        );
    }
    let lowered = boost.apply(
        MOVE,
        AirMoveInput {
            direction: FORWARD,
            dt: 0.02,
            frame: 101,
            grounded: false,
            jump_held: true,
            speed_limit: 12.0,
        },
    );
    assert!((lowered.z / 0.02 - 12.0).abs() < 1e-4);
    assert_eq!(lowered.y, MOVE.y);
}

#[test]
fn gravity_only_move_does_not_reset_retained_speed() {
    let mut strafer = AirStrafer::default();
    strafer.apply(
        MOVE,
        AirMoveInput {
            direction: FORWARD,
            dt: 0.02,
            frame: 1,
            grounded: false,
            jump_held: true,
            speed_limit: 40.0,
        },
    );
    let gravity = Vec3 {
        x: 0.0,
        y: -0.3,
        z: 0.0,
    };
    let unchanged = strafer.apply(
        gravity,
        AirMoveInput {
            direction: FORWARD,
            dt: 0.02,
            frame: 2,
            grounded: true,
            jump_held: true,
            speed_limit: 40.0,
        },
    );
    assert_eq!(unchanged.y, gravity.y);
    let next = strafer.apply(
        MOVE,
        AirMoveInput {
            direction: FORWARD,
            dt: 0.02,
            frame: 2,
            grounded: false,
            jump_held: true,
            speed_limit: 40.0,
        },
    );
    assert!((next.z / 0.02 - 7.0).abs() < 1e-5);
    assert_eq!(next.y, MOVE.y);
}

#[test]
fn second_horizontal_move_in_same_frame_is_unchanged() {
    let mut strafer = AirStrafer::default();
    strafer.apply(
        MOVE,
        AirMoveInput {
            direction: FORWARD,
            dt: 0.02,
            frame: 1,
            grounded: false,
            jump_held: true,
            speed_limit: 40.0,
        },
    );
    let extra = strafer.apply(
        MOVE,
        AirMoveInput {
            direction: FORWARD,
            dt: 0.02,
            frame: 1,
            grounded: false,
            jump_held: true,
            speed_limit: 40.0,
        },
    );
    assert_eq!((extra.x, extra.y, extra.z), (MOVE.x, MOVE.y, MOVE.z));
}

#[test]
fn held_jump_preserves_speed_through_landing_and_takeoff() {
    let mut strafer = AirStrafer::default();
    let first = strafer.apply(
        MOVE,
        AirMoveInput {
            direction: FORWARD,
            dt: 0.02,
            frame: 1,
            grounded: false,
            jump_held: true,
            speed_limit: 40.0,
        },
    );
    strafer.apply(
        MOVE,
        AirMoveInput {
            direction: FORWARD,
            dt: 0.02,
            frame: 2,
            grounded: true,
            jump_held: true,
            speed_limit: 40.0,
        },
    );
    let takeoff = Vec3 { y: 0.2, ..MOVE };
    let next = strafer.apply(
        takeoff,
        AirMoveInput {
            direction: FORWARD,
            dt: 0.02,
            frame: 3,
            grounded: true,
            jump_held: true,
            speed_limit: 40.0,
        },
    );
    assert!(next.z > first.z);
    assert_eq!(next.y, takeoff.y);
}

#[test]
fn reaches_limit_and_resets_after_landing_without_jump() {
    let mut strafer = AirStrafer::default();
    let mut result = MOVE;
    for frame in 0..100 {
        result = strafer.apply(
            MOVE,
            AirMoveInput {
                direction: FORWARD,
                dt: 0.02,
                frame: frame,
                grounded: false,
                jump_held: false,
                speed_limit: 40.0,
            },
        );
    }
    assert!((result.z / 0.02 - 40.0).abs() < 1e-4);
    strafer.apply(
        MOVE,
        AirMoveInput {
            direction: FORWARD,
            dt: 0.02,
            frame: 101,
            grounded: true,
            jump_held: false,
            speed_limit: 40.0,
        },
    );
    let restarted = strafer.apply(
        MOVE,
        AirMoveInput {
            direction: FORWARD,
            dt: 0.02,
            frame: 102,
            grounded: false,
            jump_held: false,
            speed_limit: 40.0,
        },
    );
    assert!((restarted.z / 0.02 - 6.0).abs() < 1e-5);
}
