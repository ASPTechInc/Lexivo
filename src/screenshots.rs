// Screenshot Mode
// Shows every screen in turn with example data, for scripts/take_screenshots.sh.
// It is only built with the `screenshots` feature, so it is not part of the application.

use crate::app::LexivoApp;
use crate::types::{Puzzle, Screen, ThemeMode};
use eframe::egui;
use std::time::{Duration, Instant};

/// How long a screen has to settle before its picture is taken.
const SETTLE: Duration = Duration::from_millis(1500);
/// How long a screen stays after that, while the script takes its picture.
const STAY: Duration = Duration::from_millis(2500);

/// A picture to take.
struct Shot {
    /// The name of the file, without the theme.
    name: &'static str,
    /// Opens the screen.
    prepare: fn(&mut LexivoApp),
    /// How far to scroll down, in points.
    scroll: f32,
}

const fn shot(name: &'static str, prepare: fn(&mut LexivoApp)) -> Shot {
    Shot {
        name,
        prepare,
        scroll: 0.0,
    }
}

const fn scrolled(name: &'static str, prepare: fn(&mut LexivoApp), scroll: f32) -> Shot {
    Shot {
        name,
        prepare,
        scroll,
    }
}

const SHOTS: [Shot; 13] = [
    shot("start-screen", |_| {}),
    shot("game-screen", |app| app.screen = Screen::Game),
    shot("how-to-answer-guide-dialogue", |app| {
        app.screen = Screen::Game;
    }),
    shot("leaderboard-screen", |app| app.screen = Screen::Leaderboard),
    shot("settings-screen1", open_settings),
    scrolled("settings-screen2", open_settings, 260.0),
    scrolled("settings-screen3", open_settings, 2000.0),
    shot("how-to-play-guide-dialogue", |app| {
        open_settings(app);
        app.show_game_instructions = true;
    }),
    scrolled(
        "changelog-dialogue",
        |app| {
            open_settings(app);
            app.show_changelog = true;
        },
        2000.0,
    ),
    scrolled(
        "app-updater-dialogue",
        |app| {
            open_settings(app);
            app.check_app_for_updates = true;
        },
        2000.0,
    ),
    scrolled(
        "app-support-dialogue",
        |app| {
            open_settings(app);
            app.support_development = true;
        },
        2000.0,
    ),
    scrolled(
        "app-build-info-dialogue",
        |app| {
            open_settings(app);
            app.show_build_info = true;
        },
        2000.0,
    ),
    scrolled(
        "reset-progress-dialogue",
        |app| {
            open_settings(app);
            app.show_reset_confirm = true;
        },
        2000.0,
    ),
];

fn open_settings(app: &mut LexivoApp) {
    app.screen = Screen::Settings;
}

/// Lexivo in the middle of a game, so that the pictures are always the same.
fn example_app(theme: ThemeMode) -> LexivoApp {
    LexivoApp {
        puzzles: vec![Puzzle {
            source: "EXPHS".to_owned(),
            hint: "A wool-producing farm animal".to_owned(),
            answer: "SHEEP".to_owned(),
        }],
        scrambled_source: "EHSXP".to_owned(),
        score: 128,
        best_score: 342,
        streak: 2,
        best_streak: 6,
        leaderboard: vec![342, 287, 215, 190, 128],
        theme_mode: theme,
        show_game_instructions: false,
        sound_enabled: true,
        ..LexivoApp::default()
    }
}

/// Runs Lexivo and moves it from one screen to the next.
pub struct ScreenshotApp {
    app: LexivoApp,
    /// Which picture is next. The light ones come first and then the dark ones.
    position: usize,
    started: Instant,
    is_announced: bool,
    /// The distance to scroll once the screen has found out its size.
    scroll: Option<f32>,
}

impl ScreenshotApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        // Sets up the fonts and the text size
        drop(LexivoApp::new(cc));
        let mut this = Self {
            app: LexivoApp::default(),
            position: 0,
            started: Instant::now(),
            is_announced: false,
            scroll: None,
        };
        this.open();
        this
    }

    fn theme(&self) -> (ThemeMode, &'static str) {
        if self.position < SHOTS.len() {
            (ThemeMode::Light, "light")
        } else {
            (ThemeMode::Dark, "dark")
        }
    }

    fn open(&mut self) {
        let shot = &SHOTS[self.position % SHOTS.len()];
        self.app = example_app(self.theme().0);
        (shot.prepare)(&mut self.app);
        // All screens share one position, so those without a distance go to the top
        self.scroll = Some(if shot.scroll > 0.0 {
            -shot.scroll
        } else {
            9000.0
        });
        self.started = Instant::now();
        self.is_announced = false;
    }

    /// The script reads these lines from Android's log.
    fn advance(&mut self) {
        if self.position >= 2 * SHOTS.len() {
            return;
        }
        let elapsed = self.started.elapsed();
        if !self.is_announced && elapsed >= SETTLE {
            let (_, theme) = self.theme();
            let name = SHOTS[self.position % SHOTS.len()].name;
            log::info!("SCREENSHOT {theme}-theme/{name}-{theme}");
            self.is_announced = true;
        } else if elapsed >= SETTLE + STAY {
            self.position += 1;
            if self.position < 2 * SHOTS.len() {
                self.open();
            } else {
                log::info!("SCREENSHOT done");
            }
        }
    }
}

impl eframe::App for ScreenshotApp {
    fn raw_input_hook(&mut self, ctx: &egui::Context, raw_input: &mut egui::RawInput) {
        if self.started.elapsed() < Duration::from_millis(300) {
            return;
        }
        let Some(distance) = self.scroll.take() else {
            return;
        };
        // Beside the dialogues, so that the screen behind them scrolls
        let edge = ctx.content_rect().left_center() + egui::vec2(18.0, 0.0);
        raw_input.events.push(egui::Event::PointerMoved(edge));
        raw_input.events.push(egui::Event::MouseWheel {
            unit: egui::MouseWheelUnit::Point,
            delta: egui::vec2(0.0, distance),
            phase: egui::TouchPhase::Move,
            modifiers: egui::Modifiers::NONE,
        });
    }

    fn ui(&mut self, ui: &mut egui::Ui, frame: &mut eframe::Frame) {
        self.advance();
        // The clock in the game stands still
        self.app.time_left = 58.0;
        let help = SHOTS[self.position % SHOTS.len()].name == "how-to-answer-guide-dialogue";
        ui.ctx()
            .data_mut(|data| data.insert_temp(egui::Id::new("game_answer_help_modal"), help));
        self.app.ui(ui, frame);
        ui.ctx().request_repaint_after(Duration::from_millis(50));
    }

    fn persist_egui_memory(&self) -> bool {
        false
    }
}
