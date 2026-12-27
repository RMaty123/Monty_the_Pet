//! Lehký deterministický stavový automat nálad a chování (zero-allocation, Copy enums).

use crate::sprites::{cursor_vector_to_look_index, AnimationId, SpriteFrame, LOOK_WHEEL_16};

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Mood {
    Chill,
    Curious,
    Playful,
    Sleepy,
    Affectionate,
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum BehaviorMode {
    Auto,
    FollowCursor,
    ChaseCursor,
    Home,
}

#[derive(Copy, Clone, Debug)]
pub struct ScreenBounds {
    pub width: f32,
    pub height: f32,
    pub pet_w: f32,
    pub pet_h: f32,
    pub margin_right: f32,
    pub margin_bottom: f32,
}

impl ScreenBounds {
    pub fn home_x(self) -> f32 {
        (self.width - self.pet_w - self.margin_right).max(0.0)
    }

    pub fn home_y(self) -> f32 {
        (self.height - self.pet_h - self.margin_bottom).max(0.0)
    }

    pub fn clamp_x(self, x: f32) -> f32 {
        let max_x = (self.width - self.pet_w - 8.0).max(0.0);
        x.clamp(8.0, max_x)
    }
}

pub struct PetState {
    pub x: f32,
    pub y: f32,
    pub target_x: f32,
    pub mood: Mood,
    pub mode: BehaviorMode,
    pub energy: f32,
    pub happiness: f32,
    pub active_anim: AnimationId,
    pub anim_time: f32,
    pub forced_one_shot: Option<AnimationId>,
    pub mood_timer: f32,
    pub action_timer: f32,
    pub is_tracking_cursor: bool,
    pub look_index: usize,
    pub cursor_idle_sec: f32,
    pub last_cursor_x: f32,
    pub last_cursor_y: f32,
    pub pet_count: u32,
}

impl PetState {
    pub fn new(bounds: ScreenBounds) -> Self {
        let hx = bounds.home_x();
        let hy = bounds.home_y();
        Self {
            x: hx,
            y: hy,
            target_x: hx,
            mood: Mood::Chill,
            mode: BehaviorMode::Auto,
            energy: 82.0,
            happiness: 78.0,
            active_anim: AnimationId::Idle,
            anim_time: 0.0,
            forced_one_shot: None,
            mood_timer: 14.0,
            action_timer: 6.0,
            is_tracking_cursor: false,
            look_index: 0,
            cursor_idle_sec: 10.0,
            last_cursor_x: hx,
            last_cursor_y: hy,
            pet_count: 0,
        }
    }

    pub fn pet(&mut self) {
        self.happiness = (self.happiness + 8.0).min(100.0);
        self.energy = (self.energy + 3.0).min(100.0);
        if self.mood == Mood::Sleepy {
            self.mood = Mood::Affectionate;
        }
        let anim = if self.pet_count % 2 == 0 {
            AnimationId::Wave
        } else {
            AnimationId::Hop
        };
        self.pet_count = self.pet_count.wrapping_add(1);
        self.active_anim = anim;
        self.forced_one_shot = Some(anim);
        self.anim_time = 0.0;
        self.is_tracking_cursor = false;
        self.action_timer = 4.5;
    }

    pub fn step(&mut self, dt_raw: f32, bounds: ScreenBounds, cursor_x: f32, cursor_y: f32) {
        let dt = dt_raw.clamp(0.0, 0.05);
        self.y = bounds.home_y();
        self.anim_time += dt;

        if (cursor_x - self.last_cursor_x).abs() > 1.5 || (cursor_y - self.last_cursor_y).abs() > 1.5 {
            self.last_cursor_x = cursor_x;
            self.last_cursor_y = cursor_y;
            self.cursor_idle_sec = 0.0;
        } else {
            self.cursor_idle_sec += dt;
        }

        let cursor_active = self.cursor_idle_sec < 3.5;

        if let Some(one_shot) = self.forced_one_shot {
            let frames = one_shot.frames();
            let duration = (frames.len() as f32) / one_shot.fps();
            if self.anim_time >= duration {
                self.forced_one_shot = None;
                self.anim_time = 0.0;
                self.active_anim = if self.mood == Mood::Sleepy {
                    AnimationId::Sleepy
                } else {
                    AnimationId::Idle
                };
            } else {
                self.active_anim = one_shot;
                self.is_tracking_cursor = false;
                return;
            }
        }

        self.mood_timer -= dt;
        self.action_timer -= dt;
        self.is_tracking_cursor = false;

        match self.mood {
            Mood::Sleepy => self.energy = (self.energy + dt * 3.8).min(100.0),
            _ if matches!(self.active_anim, AnimationId::RunLeft | AnimationId::RunRight) => {
                self.energy = (self.energy - dt * 2.2).max(10.0);
            }
            _ => self.energy = (self.energy - dt * 0.25).max(15.0),
        }

        let home_x = bounds.home_x();
        match self.mode {
            BehaviorMode::Home => {
                self.target_x = home_x;
                if (self.x - home_x).abs() <= 6.0 && self.mood == Mood::Playful {
                    self.mood = Mood::Chill;
                }
            }
            BehaviorMode::ChaseCursor => {
                self.target_x = bounds.clamp_x(cursor_x - bounds.pet_w * 0.5);
                self.mood = Mood::Playful;
            }
            BehaviorMode::FollowCursor => {
                self.target_x = home_x;
                self.mood = Mood::Curious;
            }
            BehaviorMode::Auto => {
                if self.mood_timer <= 0.0 {
                    let seed = ((self.anim_time + cursor_x + self.happiness) * 1.3) as i32;
                    self.mood = pick_next_mood(self.mood, seed, self.energy, cursor_active);
                    self.mood_timer = match self.mood {
                        Mood::Chill => 16.0,
                        Mood::Sleepy => 20.0,
                        _ => 11.0,
                    };
                    self.action_timer = 0.0;
                }
                if self.mood == Mood::Playful {
                    if self.action_timer <= 0.0 {
                        self.target_x = if cursor_active {
                            bounds.clamp_x(cursor_x - bounds.pet_w * 0.5)
                        } else {
                            let frac = if (self.anim_time as i32) % 2 == 0 { 0.3 } else { 0.72 };
                            bounds.clamp_x(bounds.width * frac)
                        };
                        self.action_timer = 3.8;
                    }
                } else {
                    self.target_x = home_x;
                }
            }
        }

        let dx = self.target_x - self.x;
        let speed = 195.0;
        if dx.abs() > 8.0 {
            let step = dx.abs().min(speed * dt);
            self.x = bounds.clamp_x(self.x + dx.signum() * step);
            self.active_anim = if dx > 0.0 {
                AnimationId::RunRight
            } else {
                AnimationId::RunLeft
            };
        } else {
            self.x = bounds.clamp_x(self.target_x);
            let should_look = self.mode == BehaviorMode::FollowCursor
                || (self.mode == BehaviorMode::Auto
                    && cursor_active
                    && matches!(self.mood, Mood::Curious | Mood::Chill | Mood::Affectionate));

            if should_look && (self.mode == BehaviorMode::FollowCursor || self.cursor_idle_sec < 2.8) {
                let cx = self.x + bounds.pet_w * 0.5;
                let cy = self.y + bounds.pet_h * 0.48;
                self.look_index = cursor_vector_to_look_index(cursor_x - cx, cursor_y - cy);
                self.is_tracking_cursor = true;
                self.active_anim = if self.look_index < 8 {
                    AnimationId::LookArcCw
                } else {
                    AnimationId::LookArcCcw
                };
            } else if self.action_timer <= 0.0 {
                self.action_timer = if self.mood == Mood::Sleepy { 8.0 } else { 5.2 };
                self.active_anim = match self.mood {
                    Mood::Sleepy => AnimationId::Sleepy,
                    Mood::Curious => AnimationId::HeadTilt,
                    Mood::Affectionate => {
                        if self.active_anim == AnimationId::Groom {
                            self.anim_time = 0.0;
                            AnimationId::Wave
                        } else {
                            AnimationId::Groom
                        }
                    }
                    Mood::Playful => {
                        self.anim_time = 0.0;
                        AnimationId::Hop
                    }
                    Mood::Chill => match ((self.x + self.energy + self.happiness) as usize) % 5 {
                        0 => AnimationId::Groom,
                        1 => AnimationId::HeadTilt,
                        _ => AnimationId::Idle,
                    },
                };
            } else if matches!(self.active_anim, AnimationId::RunLeft | AnimationId::RunRight) {
                self.active_anim = if self.mood == Mood::Sleepy {
                    AnimationId::Sleepy
                } else {
                    AnimationId::Idle
                };
                self.anim_time = 0.0;
            }
        }
    }

    pub fn current_frame(&self) -> SpriteFrame {
        if self.is_tracking_cursor {
            return LOOK_WHEEL_16[self.look_index % 16];
        }
        let frames = self.active_anim.frames();
        let raw = (self.anim_time * self.active_anim.fps()) as usize;
        let idx = if self.active_anim.looping() {
            raw % frames.len()
        } else {
            raw.min(frames.len() - 1)
        };
        frames[idx]
    }
}

fn pick_next_mood(current: Mood, seed: i32, energy: f32, cursor_active: bool) -> Mood {
    if energy < 28.0 {
        return Mood::Sleepy;
    }
    if cursor_active && seed.rem_euclid(3) != 0 {
        return if seed.rem_euclid(2) == 0 {
            Mood::Curious
        } else {
            Mood::Playful
        };
    }
    const RING: [Mood; 8] = [
        Mood::Chill,
        Mood::Chill,
        Mood::Curious,
        Mood::Chill,
        Mood::Affectionate,
        Mood::Playful,
        Mood::Chill,
        Mood::Sleepy,
    ];
    let pick = RING[seed.rem_euclid(8) as usize];
    if pick == current && pick != Mood::Chill {
        Mood::Chill
    } else {
        pick
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_bounds() -> ScreenBounds {
        ScreenBounds {
            width: 1920.0,
            height: 1080.0,
            pet_w: 190.0,
            pet_h: 190.0,
            margin_right: 28.0,
            margin_bottom: 48.0,
        }
    }

    #[test]
    fn spawns_in_bottom_right_corner() {
        let b = test_bounds();
        let pet = PetState::new(b);
        assert_eq!(pet.x, b.home_x());
        assert_eq!(pet.y, b.home_y());
        assert_eq!(pet.mood, Mood::Chill);
    }

    #[test]
    fn petting_wakes_and_triggers_wave() {
        let mut pet = PetState::new(test_bounds());
        pet.mood = Mood::Sleepy;
        pet.pet();
        assert_eq!(pet.mood, Mood::Affectionate);
        assert_eq!(pet.active_anim, AnimationId::Wave);
        assert_eq!(pet.pet_count, 1);
    }

    #[test]
    fn chase_mode_moves_towards_cursor() {
        let b = test_bounds();
        let mut pet = PetState::new(b);
        pet.mode = BehaviorMode::ChaseCursor;
        let start = pet.x;
        pet.step(0.05, b, 200.0, 600.0);
        assert!(pet.x < start);
        assert_eq!(pet.active_anim, AnimationId::RunLeft);
    }
}
