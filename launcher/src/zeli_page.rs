//! Zelicraft's whole window: the name to play as, asked once in the middle of the window, then
//! Play, which installs the newest build from GitHub, prepares it and joins the server
//! (`backend::zelicraft::game`).
use super::*;
use crate::glass_ui as ui;
use horizon_theme::glass::radius;
use std::sync::{Arc, Mutex};

/// The purple of Zelicraft's ink and the website's sun-yellow Play.
const INK: u32 = 0x22004b;
const SUN: u32 = 0xffd23f;

/// `ZELI_FULL_LAUNCHER=1`: Horizon's full launcher instead, for development.
pub(crate) fn full() -> bool {
    std::env::var_os("ZELI_FULL_LAUNCHER").is_some()
}

#[derive(Clone, Default)]
pub(crate) enum ZeliState {
    #[default]
    Idle,
    /// What is happening, and how far the download is when one runs.
    Working(String, Option<f32>),
    Playing,
    Failed(String),
}

impl ZeliState {
    fn busy(&self) -> bool {
        matches!(self, Self::Working(..) | Self::Playing)
    }
}

impl Launcher {
    /// The selected offline profile, which the game plays as.
    fn zeli_player(&self) -> Option<account::Account> {
        self.accounts.selected().filter(|a| a.offline).cloned()
    }

    /// The window's content: the name card until there is a name, then the Play card.
    pub(crate) fn zeli_screen(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Div {
        let card = match self.zeli_player() {
            None => {
                if !self.offline_focused {
                    window.focus(&self.offline_focus, cx);
                }
                self.zeli_name_card(cx)
            }
            Some(player) => self.zeli_play_card(player, cx),
        };
        let gear = div()
            .id("zeli-settings")
            .flex()
            .items_center()
            .justify_center()
            .size(px(44.))
            .rounded(px(radius::CONTROL))
            .bg(gpui::white().opacity(0.94))
            .border_1()
            .border_color(ui::color(0xebd3f8))
            .cursor_pointer()
            .hover(|s| s.bg(gpui::white()))
            .child(ui::icon("sliders-horizontal", 20., ui::color(INK)))
            .tooltip(ui::tip(tr("Settings")))
            .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                this.zeli_settings = true;
                cx.notify();
            }));
        div()
            .relative()
            .size_full()
            .flex()
            .items_center()
            .justify_center()
            .p(px(24.))
            .child(card)
            .child(div().absolute().top(px(16.)).right(px(16.)).child(gear))
            .when(self.zeli_settings, |d| d.child(self.zeli_settings_dialog(cx)))
    }

    /// Zelicraft's few settings, Settings' own rows: language, performance and the
    /// game's extra arguments. Closed by its ✕, a press outside or Escape.
    // ponytail: three rows; add more of Settings' rows here as they become Zelicraft's.
    fn zeli_settings_dialog(&mut self, cx: &mut Context<Self>) -> Stateful<Div> {
        let t = self.theme;
        let rows = ui::flat_rows(|| {
            vec![
                self.language_row(cx),
                self.performance_row(cx),
                self.game_args_row(0, cx),
            ]
        });
        let close = ui::icon_button("zeli-settings-close", "cancel-01", 36., 18., radius::CONTROL, false, &t)
            .tooltip(ui::tip(tr("Close")))
            .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                this.zeli_settings = false;
                cx.notify();
            }));
        let card = ui::dialog_plate(radius::MODAL)
            .id("zeli-settings-card")
            .occlude()
            .relative()
            .flex()
            .flex_col()
            .w_full()
            .max_w(px(720.))
            .max_h(px(600.))
            .child(
                div()
                    .px(px(28.))
                    .pt(px(26.))
                    .pb(px(10.))
                    .font_family(horizon_theme::glass::DISPLAY_FONT)
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_size(px(24.))
                    .text_color(ui::white(horizon_theme::glass::ink::FULL))
                    .child(tr("Settings")),
            )
            .child(
                div()
                    .id("zeli-settings-body")
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_h_0()
                    .px(px(16.))
                    .pb(px(16.))
                    .overflow_y_scroll()
                    .children(rows),
            )
            .child(div().absolute().top(px(14.)).right(px(14.)).child(close));
        div()
            .id("zeli-settings-dialog")
            .absolute()
            .top_0()
            .left_0()
            .size_full()
            .flex()
            .items_center()
            .justify_center()
            .p(px(24.))
            .occlude()
            .on_scroll(|_, _, cx| cx.stop_propagation())
            // The same frosted dimming as Settings' dialog.
            .when(!self.settings.performance(), |d| {
                d.child(
                    div()
                        .absolute()
                        .top_0()
                        .left_0()
                        .size_full()
                        .opacity(0.62)
                        .child(ui::scrim_backdrop()),
                )
            })
            .child(
                div()
                    .absolute()
                    .top_0()
                    .left_0()
                    .size_full()
                    .bg(ui::scrim().opacity(if ui::light() { 0.2 } else { 0.4 }))
                    .on_mouse_down(
                        gpui::MouseButton::Left,
                        cx.listener(|this, _: &MouseDownEvent, _, cx| {
                            this.zeli_settings = false;
                            cx.notify();
                        }),
                    ),
            )
            .child(card)
    }

    fn zeli_card() -> Div {
        div()
            .flex()
            .flex_col()
            .items_center()
            .gap(px(16.))
            .w_full()
            .max_w(px(420.))
            .p(px(32.))
            .rounded(px(radius::PANEL))
            .bg(gpui::white().opacity(0.94))
            .border_1()
            .border_color(ui::color(0xebd3f8))
            .text_color(ui::color(INK))
            .font_family(horizon_theme::glass::FONT)
    }

    fn zeli_wordmark() -> Div {
        div()
            .font_family(horizon_theme::glass::DISPLAY_FONT)
            .text_size(px(34.))
            .line_height(px(40.))
            .child("ZELICRAFT")
    }

    fn zeli_button(id: &'static str, label: &'static str, enabled: bool) -> Stateful<Div> {
        div()
            .id(id)
            .flex()
            .items_center()
            .justify_center()
            .gap(px(8.))
            .w_full()
            .h(px(52.))
            .rounded(px(radius::CONTROL))
            .bg(ui::color(SUN))
            .font_weight(FontWeight::SEMIBOLD)
            .text_size(px(17.))
            .when(enabled, |d| {
                d.cursor_pointer()
                    .hover(|s| s.bg(ui::color(0xffdc66)))
                    .active(|s| s.bg(ui::color(0xf5c518)))
            })
            .when(!enabled, |d| d.opacity(0.6))
            .child(tr(label))
    }

    /// The first screen: a name, 3 to 16 letters, digits or `_` (`Accounts::add_offline`).
    fn zeli_name_card(&mut self, cx: &mut Context<Self>) -> Div {
        let focused = self.offline_focused;
        let field = div()
            .id("zeli-name")
            .track_focus(&self.offline_focus)
            .flex()
            .items_center()
            .w_full()
            .h(px(48.))
            .px(px(14.))
            .overflow_hidden()
            .rounded(px(radius::CONTROL))
            .border_2()
            .border_color(ui::color(if focused { 0x8b3fd9 } else { 0xd9c4ec }))
            .bg(gpui::white())
            .text_size(px(16.))
            .cursor_text()
            .child(line_edit::content_in_width(
                &self.offline_input,
                &self.theme,
                focused,
                tr("Username"),
            ))
            .on_click(cx.listener(|this, _: &ClickEvent, window, cx| {
                window.focus(&this.offline_focus, cx);
                cx.notify();
            }))
            .on_key_down(cx.listener(|this, ev: &KeyDownEvent, _, cx| {
                match line_edit::handle(&mut this.offline_input, ev, cx) {
                    line_edit::Key::Enter => this.add_offline_profile(),
                    line_edit::Key::Pass => return,
                    _ => {}
                }
                cx.stop_propagation();
                cx.notify();
            }));
        let field = line_edit::mouse(field, cx, |this| &mut this.offline_input);
        Self::zeli_card()
            .child(Self::zeli_wordmark())
            .child(
                div()
                    .text_size(px(15.))
                    .opacity(0.75)
                    .child(tr("Choose your username")),
            )
            .child(field)
            .children(self.offline_error.clone().map(|why| {
                div()
                    .text_size(px(13.))
                    .text_color(ui::color(0xc0264b))
                    .child(why)
            }))
            .child(
                Self::zeli_button("zeli-continue", "Continue", true).on_click(cx.listener(
                    |this, _: &ClickEvent, _, cx| {
                        this.add_offline_profile();
                        cx.notify();
                    },
                )),
            )
    }

    /// Who plays, Play, and what Play is doing.
    fn zeli_play_card(&mut self, player: account::Account, cx: &mut Context<Self>) -> Div {
        let t = self.theme;
        let busy = self.zeli.busy();
        let head = div()
            .size(px(64.))
            .rounded(px(14.))
            .overflow_hidden()
            .child(
                self.profile_heads
                    .draw(Some(&player.uuid), 64., self.scale, &t),
            );
        let label = match &self.zeli {
            ZeliState::Playing => "Playing",
            ZeliState::Working(..) => "Starting…",
            _ => "Play",
        };
        let status = match &self.zeli {
            ZeliState::Working(what, progress) => Some((
                match progress {
                    Some(p) => trf(
                        "Downloading the game… {percent}%",
                        &[("percent", &((p.clamp(0., 1.) * 100.) as u32).to_string())],
                    ),
                    None => what.clone(),
                },
                false,
            )),
            ZeliState::Failed(why) => Some((why.clone(), true)),
            _ => None,
        };
        let uuid = player.uuid.clone();
        Self::zeli_card()
            .child(Self::zeli_wordmark())
            .child(head)
            .child(
                div()
                    .text_size(px(20.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(player.name),
            )
            .child(
                Self::zeli_button("zeli-play", label, !busy).on_click(cx.listener(
                    |this, _: &ClickEvent, _, cx| {
                        this.zeli_play(cx);
                        cx.notify();
                    },
                )),
            )
            .children(status.map(|(text, failed)| {
                div()
                    .w_full()
                    .text_size(px(13.))
                    .text_center()
                    .line_clamp(3)
                    .text_color(ui::color(if failed { 0xc0264b } else { 0x6e5689 }))
                    .child(text)
            }))
            .when(!busy, |d| {
                d.child(
                    div()
                        .id("zeli-change-name")
                        .text_size(px(13.))
                        .text_color(ui::color(0x6e5689))
                        .cursor_pointer()
                        .hover(|s| s.underline())
                        .child(tr("Change username"))
                        .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                            this.zeli_forget(&uuid);
                            cx.notify();
                        })),
                )
            })
    }

    /// Drops the offline profile `uuid`, so the name card asks again.
    fn zeli_forget(&mut self, uuid: &str) {
        let mut accounts = Accounts::load();
        if accounts
            .remove(account::store(), uuid)
            .and_then(|()| accounts.save())
            .is_ok()
        {
            self.accounts = accounts;
            self.zeli = ZeliState::Idle;
        }
    }

    /// Play: the game on a thread of its own, its state read back here until it ends.
    fn zeli_play(&mut self, cx: &mut Context<Self>) {
        if self.zeli.busy() {
            return;
        }
        let state = Arc::new(Mutex::new(ZeliState::Working(
            tr("Looking for updates…").into(),
            None,
        )));
        self.zeli = state.lock().unwrap().clone();
        let server = Some(self.links.official_server.clone()).filter(|s| !s.is_empty());
        let shared = state.clone();
        std::thread::spawn(move || {
            let set = |s: ZeliState| *shared.lock().unwrap() = s;
            let log = |line: String| set(ZeliState::Working(line, None));
            let progress = |p: f32| set(ZeliState::Working(String::new(), Some(p)));
            let started = backend::zelicraft::game(server.as_deref(), progress, &log)
                .and_then(|mut cmd| cmd.spawn().map_err(|e| e.to_string()));
            let mut child = match started {
                Ok(child) => child,
                Err(e) => return set(ZeliState::Failed(e)),
            };
            set(ZeliState::Playing);
            set(match child.wait() {
                Ok(code) if code.success() => ZeliState::Idle,
                Ok(code) => ZeliState::Failed(trf(
                    "The game stopped ({code}).",
                    &[("code", &code.to_string())],
                )),
                Err(e) => ZeliState::Failed(e.to_string()),
            });
        });
        cx.spawn(async move |this, cx| loop {
            cx.background_executor()
                .timer(Duration::from_millis(150))
                .await;
            let now = state.lock().unwrap().clone();
            let busy = now.busy();
            let alive = this.update(cx, |this, cx| {
                this.zeli = now;
                cx.notify();
            });
            if alive.is_err() || !busy {
                break;
            }
        })
        .detach();
    }
}
