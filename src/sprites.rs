//! Statické souřadnice všech 74 snímků sprite sheetu (zero-allocation).

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct SpriteFrame {
    pub x: u32,
    pub y: u32,
    pub w: u32,
    pub h: u32,
    /// Vertikální nadzdvihnutí oproti podlaze v pixelech zdrojového atlasu.
    pub lift: u32,
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum AnimationId {
    Idle,
    RunRight,
    RunLeft,
    Wave,
    Hop,
    Sleepy,
    Curious,
    Groom,
    HeadTilt,
    LookArcCw,
    LookArcCcw,
}

impl AnimationId {
    pub const fn fps(self) -> f32 {
        match self {
            Self::Idle => 4.5,
            Self::RunRight | Self::RunLeft => 11.5,
            Self::Wave => 6.5,
            Self::Hop => 9.0,
            Self::Sleepy => 2.8,
            Self::Curious => 5.5,
            Self::Groom => 5.0,
            Self::HeadTilt => 4.5,
            Self::LookArcCw | Self::LookArcCcw => 6.0,
        }
    }

    pub const fn looping(self) -> bool {
        !matches!(self, Self::Wave | Self::Hop)
    }

    pub const fn frames(self) -> &'static [SpriteFrame] {
        match self {
            Self::Idle => &IDLE_FRAMES,
            Self::RunRight => &RUN_RIGHT_FRAMES,
            Self::RunLeft => &RUN_LEFT_FRAMES,
            Self::Wave => &WAVE_FRAMES,
            Self::Hop => &HOP_FRAMES,
            Self::Sleepy => &SLEEPY_FRAMES,
            Self::Curious => &CURIOUS_FRAMES,
            Self::Groom => &GROOM_FRAMES,
            Self::HeadTilt => &HEAD_TILT_FRAMES,
            Self::LookArcCw => &LOOK_ARC_CW_FRAMES,
            Self::LookArcCcw => &LOOK_ARC_CCW_FRAMES,
        }
    }
}

pub const IDLE_FRAMES: [SpriteFrame; 7] = [
    SpriteFrame { x: 7, y: 33, w: 177, h: 168, lift: 0 },
    SpriteFrame { x: 200, y: 32, w: 176, h: 169, lift: 0 },
    SpriteFrame { x: 392, y: 34, w: 176, h: 165, lift: 0 },
    SpriteFrame { x: 583, y: 35, w: 177, h: 165, lift: 0 },
    SpriteFrame { x: 776, y: 35, w: 176, h: 166, lift: 0 },
    SpriteFrame { x: 968, y: 35, w: 176, h: 166, lift: 0 },
    SpriteFrame { x: 1159, y: 23, w: 177, h: 165, lift: 0 },
];

pub const RUN_RIGHT_FRAMES: [SpriteFrame; 8] = [
    SpriteFrame { x: 20, y: 292, w: 152, h: 115, lift: 0 },
    SpriteFrame { x: 204, y: 293, w: 168, h: 114, lift: 0 },
    SpriteFrame { x: 393, y: 289, w: 174, h: 117, lift: 1 },
    SpriteFrame { x: 584, y: 283, w: 174, h: 112, lift: 12 },
    SpriteFrame { x: 777, y: 289, w: 173, h: 114, lift: 4 },
    SpriteFrame { x: 973, y: 292, w: 166, h: 115, lift: 0 },
    SpriteFrame { x: 1169, y: 293, w: 157, h: 113, lift: 1 },
    SpriteFrame { x: 1360, y: 295, w: 158, h: 112, lift: 0 },
];

pub const RUN_LEFT_FRAMES: [SpriteFrame; 8] = [
    SpriteFrame { x: 20, y: 500, w: 152, h: 115, lift: 0 },
    SpriteFrame { x: 204, y: 501, w: 168, h: 114, lift: 0 },
    SpriteFrame { x: 393, y: 497, w: 174, h: 117, lift: 1 },
    SpriteFrame { x: 586, y: 491, w: 174, h: 112, lift: 12 },
    SpriteFrame { x: 778, y: 497, w: 173, h: 114, lift: 4 },
    SpriteFrame { x: 973, y: 500, w: 166, h: 115, lift: 0 },
    SpriteFrame { x: 1170, y: 501, w: 157, h: 113, lift: 1 },
    SpriteFrame { x: 1362, y: 503, w: 158, h: 112, lift: 0 },
];

pub const WAVE_FRAMES: [SpriteFrame; 4] = [
    SpriteFrame { x: 7, y: 650, w: 178, h: 175, lift: 0 },
    SpriteFrame { x: 199, y: 649, w: 177, h: 176, lift: 0 },
    SpriteFrame { x: 392, y: 649, w: 176, h: 176, lift: 0 },
    SpriteFrame { x: 584, y: 649, w: 176, h: 176, lift: 0 },
];

pub const HOP_FRAMES: [SpriteFrame; 5] = [
    SpriteFrame { x: 9, y: 877, w: 173, h: 156, lift: 0 },
    SpriteFrame { x: 206, y: 859, w: 163, h: 157, lift: 17 },
    SpriteFrame { x: 397, y: 842, w: 165, h: 155, lift: 36 },
    SpriteFrame { x: 589, y: 854, w: 165, h: 157, lift: 22 },
    SpriteFrame { x: 777, y: 876, w: 173, h: 157, lift: 0 },
];

pub const SLEEPY_FRAMES: [SpriteFrame; 8] = [
    SpriteFrame { x: 9, y: 1080, w: 174, h: 160, lift: 0 },
    SpriteFrame { x: 201, y: 1084, w: 174, h: 156, lift: 0 },
    SpriteFrame { x: 392, y: 1103, w: 175, h: 137, lift: 0 },
    SpriteFrame { x: 584, y: 1109, w: 176, h: 131, lift: 0 },
    SpriteFrame { x: 776, y: 1113, w: 174, h: 127, lift: 0 },
    SpriteFrame { x: 968, y: 1097, w: 175, h: 143, lift: 0 },
    SpriteFrame { x: 1161, y: 1087, w: 174, h: 153, lift: 0 },
    SpriteFrame { x: 1353, y: 1080, w: 173, h: 160, lift: 0 },
];

pub const CURIOUS_FRAMES: [SpriteFrame; 6] = [
    SpriteFrame { x: 8, y: 1281, w: 175, h: 167, lift: 0 },
    SpriteFrame { x: 200, y: 1280, w: 176, h: 168, lift: 0 },
    SpriteFrame { x: 392, y: 1271, w: 176, h: 177, lift: 0 },
    SpriteFrame { x: 584, y: 1271, w: 175, h: 177, lift: 0 },
    SpriteFrame { x: 776, y: 1281, w: 176, h: 167, lift: 0 },
    SpriteFrame { x: 967, y: 1284, w: 176, h: 164, lift: 0 },
];

pub const GROOM_FRAMES: [SpriteFrame; 6] = [
    SpriteFrame { x: 8, y: 1486, w: 176, h: 171, lift: 0 },
    SpriteFrame { x: 200, y: 1486, w: 175, h: 171, lift: 0 },
    SpriteFrame { x: 392, y: 1484, w: 176, h: 173, lift: 0 },
    SpriteFrame { x: 585, y: 1484, w: 174, h: 173, lift: 0 },
    SpriteFrame { x: 776, y: 1484, w: 175, h: 173, lift: 0 },
    SpriteFrame { x: 968, y: 1486, w: 176, h: 171, lift: 0 },
];

pub const HEAD_TILT_FRAMES: [SpriteFrame; 6] = [
    SpriteFrame { x: 8, y: 1697, w: 176, h: 168, lift: 0 },
    SpriteFrame { x: 200, y: 1699, w: 175, h: 166, lift: 0 },
    SpriteFrame { x: 392, y: 1704, w: 176, h: 161, lift: 0 },
    SpriteFrame { x: 584, y: 1692, w: 175, h: 173, lift: 0 },
    SpriteFrame { x: 776, y: 1688, w: 176, h: 177, lift: 0 },
    SpriteFrame { x: 968, y: 1697, w: 176, h: 168, lift: 0 },
];

pub const LOOK_ARC_CW_FRAMES: [SpriteFrame; 8] = [
    SpriteFrame { x: 18, y: 1907, w: 155, h: 166, lift: 0 },
    SpriteFrame { x: 210, y: 1907, w: 154, h: 166, lift: 0 },
    SpriteFrame { x: 403, y: 1907, w: 154, h: 166, lift: 0 },
    SpriteFrame { x: 594, y: 1907, w: 155, h: 166, lift: 0 },
    SpriteFrame { x: 785, y: 1910, w: 155, h: 163, lift: 0 },
    SpriteFrame { x: 978, y: 1919, w: 155, h: 154, lift: 0 },
    SpriteFrame { x: 1170, y: 1925, w: 154, h: 148, lift: 0 },
    SpriteFrame { x: 1363, y: 1938, w: 154, h: 135, lift: 0 },
];

pub const LOOK_ARC_CCW_FRAMES: [SpriteFrame; 8] = [
    SpriteFrame { x: 19, y: 2125, w: 155, h: 143, lift: 0 },
    SpriteFrame { x: 211, y: 2125, w: 155, h: 143, lift: 0 },
    SpriteFrame { x: 403, y: 2125, w: 154, h: 143, lift: 0 },
    SpriteFrame { x: 595, y: 2116, w: 154, h: 152, lift: 0 },
    SpriteFrame { x: 787, y: 2114, w: 154, h: 154, lift: 0 },
    SpriteFrame { x: 979, y: 2108, w: 154, h: 160, lift: 0 },
    SpriteFrame { x: 1171, y: 2107, w: 154, h: 161, lift: 0 },
    SpriteFrame { x: 1363, y: 2107, w: 154, h: 161, lift: 0 },
];

/// Plynulý 16směrný kruh kolem 360° (0 = nahoru, 4 = doprava, 8 = dolů, 12 = doleva).
pub const LOOK_WHEEL_16: [SpriteFrame; 16] = [
    LOOK_ARC_CW_FRAMES[0],
    LOOK_ARC_CW_FRAMES[1],
    LOOK_ARC_CW_FRAMES[2],
    LOOK_ARC_CW_FRAMES[3],
    LOOK_ARC_CW_FRAMES[4],
    LOOK_ARC_CW_FRAMES[5],
    LOOK_ARC_CW_FRAMES[6],
    LOOK_ARC_CW_FRAMES[7],
    LOOK_ARC_CCW_FRAMES[0],
    LOOK_ARC_CCW_FRAMES[1],
    LOOK_ARC_CCW_FRAMES[2],
    LOOK_ARC_CCW_FRAMES[3],
    LOOK_ARC_CCW_FRAMES[4],
    LOOK_ARC_CCW_FRAMES[5],
    LOOK_ARC_CCW_FRAMES[6],
    LOOK_ARC_CCW_FRAMES[7],
];

/// Převede vektor od Montyho ke kurzoru na nejbližší snímek z 16směrného kruhu.
pub fn cursor_vector_to_look_index(dx: f32, dy: f32) -> usize {
    if dx.abs() < 1e-4 && dy.abs() < 1e-4 {
        return 0;
    }
    let mut angle = dx.atan2(-dy);
    if angle < 0.0 {
        angle += std::f32::consts::TAU;
    }
    let sector = ((angle / std::f32::consts::TAU) * 16.0).round() as usize;
    sector % 16
}
