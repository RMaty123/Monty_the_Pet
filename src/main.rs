#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]

mod atlas;
mod cursor;
mod mood;
mod sprites;

use crate::atlas::SpriteAtlas;
use crate::mood::{BehaviorMode, Mood, PetState, ScreenBounds};
use softbuffer::{Context, Surface};
use std::num::NonZeroU32;
use std::sync::Arc;
use std::time::{Duration, Instant};
use winit::application::ApplicationHandler;
use winit::dpi::{LogicalSize, PhysicalPosition};
use winit::event::{ElementState, MouseButton, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::keyboard::{KeyCode, PhysicalKey};
use winit::window::{Window, WindowAttributes, WindowId, WindowLevel};

const PET_WINDOW_W: u32 = 196;
const PET_WINDOW_H: u32 = 196;
const SPRITE_SCALE: f32 = 0.92;

struct MontyApp {
    atlas: SpriteAtlas,
    window: Option<Arc<Window>>,
    surface: Option<Surface<Arc<Window>, Arc<Window>>>,
    bounds: ScreenBounds,
    pet: PetState,
    cursor_pos: (f32, f32),
    last_tick: Instant,
    last_applied_pos: (i32, i32),
}

impl MontyApp {
    fn new(atlas: SpriteAtlas) -> Self {
        let bounds = ScreenBounds {
            width: 1920.0,
            height: 1080.0,
            pet_w: PET_WINDOW_W as f32,
            pet_h: PET_WINDOW_H as f32,
            margin_right: 28.0,
            margin_bottom: 48.0,
        };
        let pet = PetState::new(bounds);
        Self {
            atlas,
            window: None,
            surface: None,
            bounds,
            pet,
            cursor_pos: (bounds.home_x(), bounds.home_y()),
            last_tick: Instant::now(),
            last_applied_pos: (-1, -1),
        }
    }

    fn redraw(&mut self) {
        let (Some(window), Some(surface)) = (self.window.as_ref(), self.surface.as_mut()) else {
            return;
        };
        let size = window.inner_size();
        let (Some(w), Some(h)) = (NonZeroU32::new(size.width), NonZeroU32::new(size.height)) else {
            return;
        };
        if surface.resize(w, h).is_err() {
            return;
        }
        let Ok(mut buffer) = surface.buffer_mut() else {
            return;
        };
        let frame = self.pet.current_frame();
        let scale = SPRITE_SCALE * window.scale_factor() as f32;
        self.atlas.blit_frame(&mut buffer, w.get(), h.get(), frame, scale);
        let _ = buffer.present();
    }

    fn tick(&mut self) {
        let now = Instant::now();
        let dt = now.duration_since(self.last_tick).as_secs_f32();
        self.last_tick = now;

        let (cx, cy) = cursor::global_cursor_pos(self.cursor_pos);
        self.cursor_pos = (cx, cy);
        self.pet.step(dt, self.bounds, cx, cy);

        let ix = self.pet.x.round() as i32;
        let iy = self.pet.y.round() as i32;
        if (ix, iy) != self.last_applied_pos {
            if let Some(window) = self.window.as_ref() {
                window.set_outer_position(PhysicalPosition::new(ix, iy));
            }
            self.last_applied_pos = (ix, iy);
        }

        self.redraw();
    }
}

impl ApplicationHandler for MontyApp {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.window.is_some() {
            return;
        }

        if let Some(monitor) = event_loop.primary_monitor() {
            let sz = monitor.size();
            let sf = monitor.scale_factor() as f32;
            self.bounds = ScreenBounds {
                width: sz.width as f32,
                height: sz.height as f32,
                pet_w: PET_WINDOW_W as f32 * sf,
                pet_h: PET_WINDOW_H as f32 * sf,
                margin_right: 28.0 * sf,
                margin_bottom: 48.0 * sf,
            };
            self.pet = PetState::new(self.bounds);
        }

        let mut attrs = WindowAttributes::default()
            .with_title("Monty the Pet")
            .with_decorations(false)
            .with_transparent(true)
            .with_resizable(false)
            .with_window_level(WindowLevel::AlwaysOnTop)
            .with_inner_size(LogicalSize::new(PET_WINDOW_W, PET_WINDOW_H))
            .with_position(PhysicalPosition::new(
                self.pet.x.round() as i32,
                self.pet.y.round() as i32,
            ));

        #[cfg(target_os = "windows")]
        {
            use winit::platform::windows::WindowAttributesExtWindows;
            attrs = attrs.with_skip_taskbar(true);
        }

        let window = Arc::new(
            event_loop
                .create_window(attrs)
                .expect("Nepodařilo se vytvořit okno pro Montyho"),
        );
        let context = Context::new(window.clone()).expect("Chyba inicializace softbuffer kontextu");
        let surface = Surface::new(&context, window.clone()).expect("Chyba vytvoření surface");

        self.last_applied_pos = (self.pet.x.round() as i32, self.pet.y.round() as i32);
        self.window = Some(window);
        self.surface = Some(surface);
        self.redraw();
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, _id: WindowId, event: WindowEvent) {
        match event {
            WindowEvent::CloseRequested => event_loop.exit(),
            WindowEvent::RedrawRequested => self.redraw(),
            WindowEvent::CursorMoved { position, .. } => {
                self.cursor_pos = (self.pet.x + position.x as f32, self.pet.y + position.y as f32);
            }
            WindowEvent::MouseInput {
                state: ElementState::Pressed,
                button: MouseButton::Left,
                ..
            } => {
                self.pet.pet();
                self.redraw();
            }
            WindowEvent::MouseInput {
                state: ElementState::Pressed,
                button: MouseButton::Right,
                ..
            } => event_loop.exit(),
            WindowEvent::KeyboardInput { event, .. } if event.state == ElementState::Pressed => {
                if let PhysicalKey::Code(code) = event.physical_key {
                    match code {
                        KeyCode::Escape => event_loop.exit(),
                        KeyCode::KeyA => self.pet.mode = BehaviorMode::Auto,
                        KeyCode::KeyF => self.pet.mode = BehaviorMode::FollowCursor,
                        KeyCode::KeyC => self.pet.mode = BehaviorMode::ChaseCursor,
                        KeyCode::KeyH => self.pet.mode = BehaviorMode::Home,
                        _ => {}
                    }
                }
            }
            _ => {}
        }
    }

    fn about_to_wait(&mut self, event_loop: &ActiveEventLoop) {
        self.tick();
        // Adaptivní frekvence šetří CPU i baterii: 30 FPS při pohybu, ~12 FPS v spánku.
        let interval = if self.pet.mood == Mood::Sleepy && self.pet.forced_one_shot.is_none() {
            Duration::from_millis(83)
        } else {
            Duration::from_millis(33)
        };
        event_loop.set_control_flow(ControlFlow::WaitUntil(Instant::now() + interval));
    }
}

fn main() {
    let atlas = SpriteAtlas::load_embedded().expect("Nepodařilo se načíst vestavěný sprite sheet");
    let event_loop = EventLoop::new().expect("Nepodařilo se spustit event loop");
    let mut app = MontyApp::new(atlas);
    let _ = event_loop.run_app(&mut app);
}
