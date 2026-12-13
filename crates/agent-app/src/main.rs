// A GUI app on Windows: without this the .exe also opens a console window,
// and closing that console kills AgentStudio.
#![cfg_attr(windows, windows_subsystem = "windows")]

mod desktop;
mod i18n;
mod theme;

use std::path::Path;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use agent_core::config::{AppConfig, LanguagePreference, WindowGeometry, WindowLayer};
use agent_core::model::{AgentGroup, AgentState, DetectorSnapshot, Lang, StepStatus};
use agent_core::{DetectOptions, collect_snapshot, platform};
use agent_studio::scene::DayPeriod;
use agent_studio::{NATIVE_H, NATIVE_W, StudioRenderer, StudioSim, save_scaled_png};
use chrono::Timelike;
use iced::widget::image::{FilterMethod, Handle as ImageHandle};
use iced::widget::{
    Column, Container, Row, Space, button, column, container, image, mouse_area, row, scrollable,
    text,
};
use iced::{
    Alignment, Color, Element, Length, Point, Size, Subscription, Task, Theme, mouse, window,
};

const DEFAULT_SIZE: Size = Size::new(392.0, 480.0);
/// Narrower than this and the settings chips get clipped.
const MIN_SIZE: Size = Size::new(392.0, 260.0);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Tab {
    Live,
    History,
    Settings,
}

#[derive(Debug, Clone)]
enum Message {
    PollTick,
    SnapshotReady(DetectorSnapshot),
    AnimTick,
    SetTab(Tab),
    ToggleExpand(String),
    CopyCmd(String, String),
    ClearCopied,
    OpenFolder(String),
    LaunchAgent(String),
    SetLanguage(LanguagePreference),
    ToggleCompact,
    SetLayer(WindowLayer),
    ToggleAutostart,
    ToggleHideIdle,
    CyclePollInterval,
    WindowIdLoaded(Option<window::Id>),
    WindowEvent(window::Id, window::Event),
    DragWindow,
    ResizeWindow,
    CloseApp,
}

struct App {
    config: AppConfig,
    lang: Lang,
    tab: Tab,
    snapshot: DetectorSnapshot,
    sim: StudioSim,
    renderer: StudioRenderer,
    stage_handle: ImageHandle,
    expanded_key: Option<String>,
    copied_tag: Option<String>,
    poll_in_flight: bool,
    window_id: Option<window::Id>,
    /// Whether the window currently has the system title bar.
    decorated: bool,
    /// The window moved or was resized and the new geometry is not saved yet.
    geometry_dirty: bool,
}

/// Applies the desktop pinning to the native window (Windows only).
fn apply_native_layer(id: window::Id, layer: WindowLayer) -> Task<Message> {
    let desktop = layer == WindowLayer::Desktop;
    window::run(id, move |w| {
        #[cfg(windows)]
        {
            use raw_window_handle::RawWindowHandle;
            if let Ok(handle) = w.window_handle()
                && let RawWindowHandle::Win32(h) = handle.as_raw()
            {
                desktop::apply_layer(h.hwnd.get(), desktop);
            }
        }
        #[cfg(not(windows))]
        let _ = (w, desktop);
    })
    .discard()
}

fn iced_level(layer: WindowLayer) -> window::Level {
    match layer {
        WindowLayer::Desktop => window::Level::AlwaysOnBottom,
        WindowLayer::Normal => window::Level::Normal,
        WindowLayer::OnTop => window::Level::AlwaysOnTop,
    }
}

fn current_day_period() -> DayPeriod {
    let hour = chrono::Local::now().hour();
    DayPeriod::from_hour(hour)
}

fn poll_agents_sync(config: AppConfig) -> DetectorSnapshot {
    let opts = DetectOptions {
        lang: config.effective_lang(),
        config,
        ..DetectOptions::default()
    };
    collect_snapshot(&opts)
}

impl App {
    fn boot() -> (Self, Task<Message>) {
        let config = AppConfig::load();
        let lang = config.effective_lang();
        let snapshot = poll_agents_sync(config.clone());
        let seed = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos() as u64)
            .unwrap_or(0xA6E4_7570_D101);
        let mut sim = StudioSim::with_seed(seed);
        let visible = filter_visible(&snapshot.agents, config.hide_idle_agents);
        sim.sync_agents(&visible);
        let renderer = StudioRenderer::new();
        let rgba = renderer.render_rgba(&sim, current_day_period());
        let stage_handle = ImageHandle::from_rgba(NATIVE_W as u32, NATIVE_H as u32, rgba);

        // Keep the sign-in entry in step with the setting and with the current
        // location of the .exe (it may have been reinstalled or moved).
        let _ = desktop::set_autostart(config.start_with_system);
        let decorated = config.layer() != WindowLayer::Desktop;

        (
            Self {
                config,
                lang,
                tab: Tab::Live,
                snapshot,
                sim,
                renderer,
                stage_handle,
                expanded_key: None,
                copied_tag: None,
                poll_in_flight: false,
                window_id: None,
                decorated,
                geometry_dirty: false,
            },
            window::oldest().map(Message::WindowIdLoaded),
        )
    }

    fn title(&self) -> String {
        i18n::strings(self.lang).app_title.to_string()
    }

    fn theme(&self) -> Theme {
        Theme::Dark
    }

    /// Brings the native window in line with the configured layer: title bar,
    /// z-order level and (on Windows) desktop pinning.
    fn apply_layer(&mut self, id: window::Id) -> Task<Message> {
        let layer = self.config.layer();
        let want_decorations = layer != WindowLayer::Desktop;
        let decorations = if want_decorations != self.decorated {
            self.decorated = want_decorations;
            window::toggle_decorations(id)
        } else {
            Task::none()
        };
        Task::batch([
            decorations,
            window::set_level(id, iced_level(layer)),
            apply_native_layer(id, layer),
        ])
    }

    fn refresh_stage(&mut self) {
        let rgba = self.renderer.render_rgba(&self.sim, current_day_period());
        self.stage_handle = ImageHandle::from_rgba(NATIVE_W as u32, NATIVE_H as u32, rgba);
    }

    fn update(&mut self, msg: Message) -> Task<Message> {
        match msg {
            Message::PollTick => {
                // Save a moved/resized window at most once per poll, not on
                // every pixel of a drag.
                if self.geometry_dirty {
                    self.geometry_dirty = false;
                    let _ = self.config.save();
                }
                if self.poll_in_flight {
                    return Task::none();
                }
                self.poll_in_flight = true;
                let cfg = self.config.clone();
                Task::perform(async move { poll_agents_sync(cfg) }, Message::SnapshotReady)
            }
            Message::SnapshotReady(snap) => {
                self.poll_in_flight = false;
                self.snapshot = snap;
                let visible = filter_visible(&self.snapshot.agents, self.config.hide_idle_agents);
                self.sim.sync_agents(&visible);
                self.refresh_stage();
                Task::none()
            }
            Message::AnimTick => {
                self.sim.step();
                self.refresh_stage();
                Task::none()
            }
            Message::SetTab(t) => {
                self.tab = t;
                Task::none()
            }
            Message::ToggleExpand(k) => {
                if self.expanded_key.as_deref() == Some(k.as_str()) {
                    self.expanded_key = None;
                    self.sim.selected_key = None;
                } else {
                    self.expanded_key = Some(k.clone());
                    self.sim.selected_key = Some(k);
                }
                self.refresh_stage();
                Task::none()
            }
            Message::CopyCmd(cmd, tag) => {
                self.copied_tag = Some(tag);
                let write_task = iced::clipboard::write::<Message>(cmd);
                let clear_task = Task::perform(
                    async {
                        let _ = smol::Timer::after(Duration::from_millis(1600)).await;
                    },
                    |_| Message::ClearCopied,
                );
                Task::batch([write_task, clear_task])
            }
            Message::ClearCopied => {
                self.copied_tag = None;
                Task::none()
            }
            Message::OpenFolder(path) => {
                let _ = platform::open_folder(&path);
                Task::none()
            }
            Message::LaunchAgent(id) => {
                let _ = platform::launch_agent(&id);
                Task::perform(
                    async {
                        let _ = smol::Timer::after(Duration::from_millis(800)).await;
                    },
                    |_| Message::PollTick,
                )
            }
            Message::SetLanguage(pref) => {
                self.config.language = pref;
                self.lang = self.config.effective_lang();
                let _ = self.config.save();
                let cfg = self.config.clone();
                Task::perform(async move { poll_agents_sync(cfg) }, Message::SnapshotReady)
            }
            Message::ToggleCompact => {
                self.config.compact_mode = !self.config.compact_mode;
                let _ = self.config.save();
                Task::none()
            }
            Message::SetLayer(layer) => {
                self.config.set_layer(layer);
                let _ = self.config.save();
                match self.window_id {
                    Some(id) => self.apply_layer(id),
                    None => Task::none(),
                }
            }
            Message::ToggleAutostart => {
                self.config.start_with_system = !self.config.start_with_system;
                let _ = desktop::set_autostart(self.config.start_with_system);
                let _ = self.config.save();
                Task::none()
            }
            Message::WindowIdLoaded(Some(id)) => {
                self.window_id = Some(id);
                self.apply_layer(id)
            }
            Message::WindowIdLoaded(None) => Task::none(),
            Message::WindowEvent(id, event) => {
                if Some(id) != self.window_id {
                    return Task::none();
                }
                let geo = self.config.window_geometry.get_or_insert(WindowGeometry {
                    x: 0.0,
                    y: 0.0,
                    width: DEFAULT_SIZE.width,
                    height: DEFAULT_SIZE.height,
                });
                match event {
                    // A minimized window reports a far off-screen position.
                    window::Event::Moved(p) if p.x > -10_000.0 && p.y > -10_000.0 => {
                        geo.x = p.x;
                        geo.y = p.y;
                        self.geometry_dirty = true;
                    }
                    // Ignore transient tiny sizes Windows reports while the
                    // window is created or hidden.
                    window::Event::Resized(s)
                        if s.width >= MIN_SIZE.width - 1.0 && s.height >= MIN_SIZE.height - 1.0 =>
                    {
                        geo.width = s.width;
                        geo.height = s.height;
                        self.geometry_dirty = true;
                    }
                    window::Event::CloseRequested => {
                        let _ = self.config.save();
                        return iced::exit();
                    }
                    _ => {}
                }
                Task::none()
            }
            Message::DragWindow => match self.window_id {
                Some(id) => window::drag(id),
                None => Task::none(),
            },
            Message::ResizeWindow => match self.window_id {
                Some(id) => window::drag_resize(id, window::Direction::SouthEast),
                None => Task::none(),
            },
            Message::CloseApp => {
                let _ = self.config.save();
                iced::exit()
            }
            Message::ToggleHideIdle => {
                self.config.hide_idle_agents = !self.config.hide_idle_agents;
                let _ = self.config.save();
                let visible = filter_visible(&self.snapshot.agents, self.config.hide_idle_agents);
                self.sim.sync_agents(&visible);
                self.refresh_stage();
                Task::none()
            }
            Message::CyclePollInterval => {
                self.config.poll_interval_ms = match self.config.poll_interval_ms {
                    2000 => 2500,
                    2500 => 4000,
                    _ => 2000,
                };
                let _ = self.config.save();
                Task::none()
            }
        }
    }

    fn subscription(&self) -> Subscription<Message> {
        let poll = iced::time::every(Duration::from_millis(
            self.config.poll_interval_ms.max(1000),
        ))
        .map(|_| Message::PollTick);
        let win = window::events().map(|(id, e)| Message::WindowEvent(id, e));
        let visible = filter_visible(&self.snapshot.agents, self.config.hide_idle_agents);
        if self.tab == Tab::Live && !self.config.compact_mode && !visible.is_empty() {
            let anim = iced::time::every(Duration::from_millis(125)).map(|_| Message::AnimTick);
            Subscription::batch([poll, win, anim])
        } else {
            Subscription::batch([poll, win])
        }
    }

    fn view(&self) -> Element<'_, Message> {
        let s = i18n::strings(self.lang);

        // Header
        let status_pill = self.render_status_pill(&s);
        let quick_lang_lbl = match self.lang {
            Lang::En => "EN",
            Lang::PtBr => "PT",
        };
        let next_pref = match self.lang {
            Lang::En => LanguagePreference::PtBr,
            Lang::PtBr => LanguagePreference::En,
        };

        let widget = self.config.layer() == WindowLayer::Desktop;

        // As a borderless desktop widget there is no system title bar, so the
        // title row is the drag handle and carries its own close button.
        let title_row = row![
            text(s.app_title).size(14).color(theme::INK),
            Space::new().width(Length::Fill),
        ]
        .align_y(Alignment::Center)
        .width(Length::Fill);
        let title: Element<'_, Message> = if widget {
            mouse_area(container(title_row).padding([4, 0]))
                .on_press(Message::DragWindow)
                .interaction(mouse::Interaction::Grab)
                .into()
        } else {
            title_row.into()
        };

        let mut header = row![
            title,
            button(text(quick_lang_lbl).size(10))
                .padding([3, 7])
                .style(theme::chip_btn_style(false))
                .on_press(Message::SetLanguage(next_pref)),
            status_pill,
        ]
        .spacing(6)
        .align_y(Alignment::Center);
        if widget {
            header = header.push(
                button(text("×").size(13))
                    .padding([1, 7])
                    .style(theme::chip_btn_style(false))
                    .on_press(Message::CloseApp),
            );
        }

        let nav = row![
            nav_tab(s.tab_live, self.tab == Tab::Live, Tab::Live),
            nav_tab(s.tab_history, self.tab == Tab::History, Tab::History),
            nav_tab(s.tab_settings, self.tab == Tab::Settings, Tab::Settings),
        ]
        .spacing(6);

        let body: Element<'_, Message> = match self.tab {
            Tab::Live => self.view_live(&s),
            Tab::History => self.view_history(&s),
            Tab::Settings => self.view_settings(&s),
        };

        let mut content = column![header, nav, scrollable(body).height(Length::Fill)]
            .spacing(10)
            .padding(14)
            .width(Length::Fill)
            .height(Length::Fill);
        if widget {
            // Borderless windows have no resize border: offer a corner grip.
            let grip = mouse_area(text("◢").size(12).color(theme::INK_FAINT))
                .on_press(Message::ResizeWindow)
                .interaction(mouse::Interaction::ResizingDiagonallyDown);
            content = content
                .push(row![Space::new().width(Length::Fill), grip])
                .padding(iced::Padding {
                    top: 14.0,
                    right: 8.0,
                    bottom: 2.0,
                    left: 14.0,
                });
        }

        let shell = container(content)
            .width(Length::Fill)
            .height(Length::Fill)
            .style(theme::app_shell_style);
        if widget {
            // Hold anywhere on the widget and drag to move it. Buttons, cards,
            // the scrollbar and the resize grip handle their own clicks first,
            // so this only fires on empty areas, labels and the studio scene.
            mouse_area(shell).on_press(Message::DragWindow).into()
        } else {
            shell.into()
        }
    }

    fn render_status_pill<'a>(&self, s: &i18n::Strings) -> Container<'a, Message> {
        let wait_n = self.snapshot.waiting;
        let work_n = self.snapshot.summary.working;
        let visible_n = self
            .snapshot
            .agents
            .iter()
            .filter(|a| !self.config.hide_idle_agents || a.state != AgentState::Idle)
            .count();
        let (lbl, col) = if wait_n > 0 {
            (
                format!("{wait_n} {}", s.waiting_singular),
                theme::WAIT_AMBER,
            )
        } else if work_n > 0 {
            (format!("{work_n} {}", s.working_plural), theme::ACCENT)
        } else if visible_n > 0 {
            let txt = if visible_n == 1 {
                s.ready_singular.to_string()
            } else {
                format!("{visible_n} {}", s.ready_plural)
            };
            (txt, theme::INK_DIM)
        } else {
            (s.standby_badge.to_string(), theme::INK_FAINT)
        };

        container(text(lbl).size(11).color(col))
            .padding([4, 9])
            .style(theme::pill_style(
                Color { a: 0.14, ..col },
                Color { a: 0.35, ..col },
            ))
    }

    fn view_live<'a>(&'a self, s: &i18n::Strings) -> Element<'a, Message> {
        let mut col = Column::new().spacing(10).width(Length::Fill);

        if !self.config.compact_mode {
            let stage_img = image(self.stage_handle.clone())
                .width(352)
                .height(136)
                .filter_method(FilterMethod::Nearest);
            let stage_box = container(stage_img)
                .width(Length::Fill)
                .center_x(Length::Fill)
                .padding([2, 0])
                .style(theme::stage_box_style);
            col = col.push(stage_box);
        }

        let visible: Vec<&'a AgentGroup> = self
            .snapshot
            .agents
            .iter()
            .filter(|a| !self.config.hide_idle_agents || a.state != AgentState::Idle)
            .take(5)
            .collect();

        if visible.is_empty() {
            col = col.push(self.view_standby(s));
            return col.into();
        }

        for agent in visible {
            col = col.push(self.view_agent_card(s, agent));
        }

        col.into()
    }

    fn view_standby<'a>(&'a self, s: &i18n::Strings) -> Element<'a, Message> {
        let today_n = self.snapshot.summary.sessions_today;
        let today_txt = if today_n == 1 {
            s.sessions_today_one.to_string()
        } else if today_n > 1 {
            format!("{today_n} {}", s.sessions_today_many)
        } else {
            s.ready_to_start.to_string()
        };

        let mut inner = column![
            row![
                text("●").size(10).color(theme::INK_FAINT),
                text(s.standby_title).size(12).color(theme::INK),
                Space::new().width(Length::Fill),
                text(today_txt).size(11).color(theme::INK_DIM),
            ]
            .spacing(7)
            .align_y(Alignment::Center),
        ]
        .spacing(8);

        if !self.snapshot.launchers.is_empty() {
            let mut chips_row = Row::new().spacing(6);
            for (idx, l) in self.snapshot.launchers.iter().take(4).enumerate() {
                let _ = idx;
                chips_row = chips_row.push(
                    button(text(l.name.clone()).size(11))
                        .padding([4, 9])
                        .style(theme::chip_btn_style(false))
                        .on_press(Message::LaunchAgent(l.id.clone())),
                );
            }
            inner = inner.push(chips_row);

            if self.snapshot.launchers.len() > 4 {
                let mut chips_row2 = Row::new().spacing(6);
                for l in self.snapshot.launchers.iter().skip(4).take(4) {
                    chips_row2 = chips_row2.push(
                        button(text(l.name.clone()).size(11))
                            .padding([4, 9])
                            .style(theme::chip_btn_style(false))
                            .on_press(Message::LaunchAgent(l.id.clone())),
                    );
                }
                inner = inner.push(chips_row2);
            }
        }

        if let Some(last) = self.snapshot.recent.first() {
            let tag = "standby_last".to_string();
            let right_txt = if self.copied_tag.as_deref() == Some("standby_last") {
                s.copied.to_string()
            } else {
                format!("{} · {}", last.agent, last.ago)
            };
            let right_col = if self.copied_tag.as_deref() == Some("standby_last") {
                theme::GREEN_OK
            } else {
                theme::INK_FAINT
            };
            let row_btn = button(
                row![
                    text(last.title.clone()).size(11).color(theme::INK_DIM),
                    Space::new().width(Length::Fill),
                    text(right_txt).size(10).color(right_col),
                ]
                .spacing(6)
                .align_y(Alignment::Center),
            )
            .padding([5, 6])
            .width(Length::Fill)
            .style(theme::row_btn_style());

            let row_btn = if !last.resume_cmd.is_empty() {
                row_btn.on_press(Message::CopyCmd(last.resume_cmd.clone(), tag))
            } else {
                row_btn.on_press(Message::SetTab(Tab::History))
            };
            inner = inner.push(row_btn);
        }

        container(inner)
            .padding(11)
            .width(Length::Fill)
            .style(theme::card_style(None, false))
            .into()
    }

    fn view_agent_card<'a>(&'a self, s: &i18n::Strings, a: &'a AgentGroup) -> Element<'a, Message> {
        let expanded = self.expanded_key.as_deref() == Some(a.key.as_str());
        let st_col = i18n::state_color(a.state);
        let multi = a.sessions.len() > 1;

        let proj_str = if multi {
            if a.active_count > 0 {
                format!(
                    "· {} / {} {}",
                    a.active_count, a.count, s.sessions_active_of
                )
            } else {
                format!("· {} {}", a.count, s.sessions_open)
            }
        } else if !a.project.is_empty() && !a.project.eq_ignore_ascii_case(&a.name) {
            format!("· {}", a.project)
        } else {
            String::new()
        };

        let badge = container(text(a.state.badge(self.lang)).size(10).color(st_col))
            .padding([2, 7])
            .style(theme::pill_style(
                Color { a: 0.14, ..st_col },
                Color { a: 0.28, ..st_col },
            ));

        let mut top_row = row![
            text("●").size(9).color(st_col),
            text(a.name.clone()).size(12).color(theme::INK),
        ]
        .spacing(6)
        .align_y(Alignment::Center);

        if !proj_str.is_empty() {
            top_row = top_row.push(text(proj_str).size(11).color(theme::INK_FAINT));
        }
        top_row = top_row.push(Space::new().width(Length::Fill));
        if !multi && a.steps_total > 0 {
            top_row = top_row.push(
                text(format!("{}/{}", a.steps_done, a.steps_total))
                    .size(10)
                    .color(theme::INK_DIM),
            );
        }
        top_row = top_row.push(badge);

        let mut card_col = column![top_row].spacing(4);

        if !multi {
            let line2 = if !a.focus.is_empty() {
                a.focus.clone()
            } else {
                a.task.clone()
            };
            let line2_col = if a.state == AgentState::Wait {
                Color::from_rgb8(0xFE, 0xF0, 0x8A)
            } else {
                theme::INK_DIM
            };
            card_col = card_col.push(text(line2).size(11).color(line2_col));
        } else {
            let active_list: Vec<_> = a.sessions.iter().filter(|x| x.state.is_active()).collect();
            let shown: Vec<_> = if expanded {
                a.sessions.iter().take(6).collect()
            } else if !active_list.is_empty() {
                active_list.into_iter().take(3).collect()
            } else {
                a.sessions.iter().take(1).collect()
            };
            for sess in shown {
                let sc = i18n::state_color(sess.state);
                let label = if !sess.title.is_empty() {
                    sess.title.clone()
                } else if !sess.project.is_empty() {
                    sess.project.clone()
                } else {
                    a.name.clone()
                };
                let right = if sess.state == AgentState::Idle {
                    if !sess.project.is_empty() && sess.project != label {
                        sess.project.clone()
                    } else {
                        sess.state.badge(self.lang).to_string()
                    }
                } else if sess.steps_total > 0 {
                    format!("{}/{} · {}", sess.steps_done, sess.steps_total, sess.task)
                } else {
                    sess.task.clone()
                };
                card_col = card_col.push(
                    row![
                        text("▎").size(10).color(sc),
                        text(label)
                            .size(11)
                            .color(if sess.state == AgentState::Idle {
                                theme::INK_DIM
                            } else {
                                theme::INK
                            }),
                        Space::new().width(Length::Fill),
                        text(right)
                            .size(10)
                            .color(if sess.state == AgentState::Idle {
                                theme::INK_FAINT
                            } else {
                                sc
                            }),
                    ]
                    .spacing(5)
                    .align_y(Alignment::Center),
                );
            }
        }

        if expanded {
            if !multi && !a.title.is_empty() && a.title != a.focus {
                card_col = card_col.push(text(a.title.clone()).size(11).color(theme::INK));
            }
            if !multi && !a.steps.is_empty() {
                for st in a.steps.iter().take(4) {
                    let dot_col = match st.status {
                        StepStatus::Done => theme::GREEN_OK,
                        StepStatus::InProgress => theme::ACCENT,
                        _ => theme::INK_FAINT,
                    };
                    card_col = card_col.push(
                        row![
                            text("•").size(10).color(dot_col),
                            text(st.title.clone()).size(10).color(
                                if st.status == StepStatus::InProgress {
                                    theme::INK
                                } else {
                                    theme::INK_DIM
                                }
                            ),
                        ]
                        .spacing(5)
                        .align_y(Alignment::Center),
                    );
                }
            }

            let mut meta_parts = Vec::new();
            if !a.meta.is_empty() {
                meta_parts.push(a.meta.clone());
            }
            if a.subagents == 1 {
                meta_parts.push(s.subagent_one.to_string());
            } else if a.subagents > 1 {
                meta_parts.push(format!("{} {}", a.subagents, s.subagent_many));
            }
            if a.uptime_min > 0 {
                meta_parts.push(format!("{}m", a.uptime_min));
            }
            if meta_parts.is_empty() {
                meta_parts.push(a.state_label.clone());
            }

            let mut actions = row![
                text(meta_parts.join(" · ")).size(10).color(theme::INK_DIM),
                Space::new().width(Length::Fill),
            ]
            .spacing(5)
            .align_y(Alignment::Center);

            if !a.resume_cmd.is_empty() {
                let lbl = if self.copied_tag.as_deref() == Some(a.key.as_str()) {
                    s.copied
                } else {
                    s.copy_resume
                };
                actions = actions.push(
                    button(text(lbl).size(10))
                        .padding([3, 8])
                        .style(theme::chip_btn_style(false))
                        .on_press(Message::CopyCmd(a.resume_cmd.clone(), a.key.clone())),
                );
            }
            if !a.cwd.is_empty() {
                actions = actions.push(
                    button(text(s.open_folder).size(10))
                        .padding([3, 8])
                        .style(theme::chip_btn_style(false))
                        .on_press(Message::OpenFolder(a.cwd.clone())),
                );
            }
            card_col = card_col.push(actions);
        }

        let highlight = if a.state == AgentState::Wait {
            Some(theme::WAIT_AMBER)
        } else {
            None
        };

        let clickable = button(card_col)
            .padding(10)
            .width(Length::Fill)
            .style(theme::row_btn_style())
            .on_press(Message::ToggleExpand(a.key.clone()));

        container(clickable)
            .width(Length::Fill)
            .style(theme::card_style(highlight, expanded))
            .into()
    }

    fn view_history<'a>(&'a self, s: &i18n::Strings) -> Element<'a, Message> {
        let today_n = self.snapshot.summary.sessions_today;
        let head_left = if today_n > 0 {
            format!("{} · {today_n}", s.today)
        } else {
            s.recent_sessions.to_string()
        };

        let mut col = column![
            row![
                text(head_left).size(11).color(theme::INK_DIM),
                Space::new().width(Length::Fill),
                text(s.click_to_copy).size(10).color(theme::INK_FAINT),
            ]
            .align_y(Alignment::Center)
        ]
        .spacing(6)
        .width(Length::Fill);

        if self.snapshot.recent.is_empty() {
            col = col.push(
                container(text(s.empty_history).size(11).color(theme::INK_DIM))
                    .padding(16)
                    .center_x(Length::Fill),
            );
            return col.into();
        }

        for (idx, item) in self.snapshot.recent.iter().enumerate() {
            let tag = format!("hist_{idx}");
            let is_copied = self.copied_tag.as_deref() == Some(tag.as_str());
            let right_txt = if is_copied {
                s.copied.to_string()
            } else {
                item.ago.clone()
            };
            let right_col = if is_copied {
                theme::GREEN_OK
            } else if item.running {
                theme::ACCENT
            } else {
                theme::INK_FAINT
            };
            let mut sub_parts = vec![item.agent.clone()];
            if !item.project.is_empty() {
                sub_parts.push(item.project.clone());
            }
            if !item.meta.is_empty() {
                sub_parts.push(item.meta.clone());
            }

            let inner = row![
                column![
                    text(item.title.clone()).size(12).color(theme::INK),
                    text(sub_parts.join(" · ")).size(10).color(theme::INK_DIM),
                ]
                .spacing(2),
                Space::new().width(Length::Fill),
                text(right_txt).size(10).color(right_col),
            ]
            .spacing(8)
            .align_y(Alignment::Center);

            let btn = button(inner)
                .padding([8, 10])
                .width(Length::Fill)
                .style(theme::row_btn_style());
            let btn = if !item.resume_cmd.is_empty() {
                btn.on_press(Message::CopyCmd(item.resume_cmd.clone(), tag))
            } else {
                btn.on_press(Message::LaunchAgent(item.id.clone()))
            };

            col = col.push(container(btn).width(Length::Fill).style(theme::card_style(
                if item.running {
                    Some(theme::ACCENT)
                } else {
                    None
                },
                false,
            )));
        }

        col.into()
    }

    fn view_settings<'a>(&'a self, s: &i18n::Strings) -> Element<'a, Message> {
        let lang_row = setting_row(
            s.language_label,
            row![
                button(text(s.lang_auto).size(11))
                    .padding([4, 8])
                    .style(theme::chip_btn_style(
                        self.config.language == LanguagePreference::Auto
                    ))
                    .on_press(Message::SetLanguage(LanguagePreference::Auto)),
                button(text(s.lang_en).size(11))
                    .padding([4, 8])
                    .style(theme::chip_btn_style(
                        self.config.language == LanguagePreference::En
                    ))
                    .on_press(Message::SetLanguage(LanguagePreference::En)),
                button(text(s.lang_pt).size(11))
                    .padding([4, 8])
                    .style(theme::chip_btn_style(
                        self.config.language == LanguagePreference::PtBr
                    ))
                    .on_press(Message::SetLanguage(LanguagePreference::PtBr)),
            ]
            .spacing(5),
        );

        let mode_row = setting_row(
            s.view_mode,
            row![
                button(text(s.mode_studio).size(11))
                    .padding([4, 8])
                    .style(theme::chip_btn_style(!self.config.compact_mode))
                    .on_press(Message::ToggleCompact),
                button(text(s.mode_compact).size(11))
                    .padding([4, 8])
                    .style(theme::chip_btn_style(self.config.compact_mode))
                    .on_press(Message::ToggleCompact),
            ]
            .spacing(5),
        );

        let layer = self.config.layer();
        let layer_chip = |label: &'a str, value: WindowLayer| {
            button(text(label).size(11))
                .padding([4, 8])
                .style(theme::chip_btn_style(layer == value))
                .on_press(Message::SetLayer(value))
        };
        let top_row = setting_row(
            s.window_layer,
            row![
                layer_chip(s.layer_desktop, WindowLayer::Desktop),
                layer_chip(s.layer_normal, WindowLayer::Normal),
                layer_chip(s.layer_top, WindowLayer::OnTop),
            ]
            .spacing(5),
        );

        let autostart_row: Option<Element<'a, Message>> = cfg!(windows).then(|| {
            setting_row(
                s.start_with_system,
                button(
                    text(if self.config.start_with_system {
                        s.on
                    } else {
                        s.off
                    })
                    .size(11),
                )
                .padding([4, 10])
                .style(theme::chip_btn_style(self.config.start_with_system))
                .on_press(Message::ToggleAutostart),
            )
        });

        let idle_row = setting_row(
            s.hide_idle,
            button(
                text(if self.config.hide_idle_agents {
                    s.on
                } else {
                    s.off
                })
                .size(11),
            )
            .padding([4, 10])
            .style(theme::chip_btn_style(self.config.hide_idle_agents))
            .on_press(Message::ToggleHideIdle),
        );

        let poll_lbl = format!("{:.1}s", self.config.poll_interval_ms as f32 / 1000.0);
        let poll_row = setting_row(
            s.poll_interval,
            button(text(poll_lbl).size(11))
                .padding([4, 10])
                .style(theme::chip_btn_style(false))
                .on_press(Message::CyclePollInterval),
        );

        let cfg_path = agent_core::config_path().to_string_lossy().into_owned();
        let mut col = column![lang_row, mode_row, top_row]
            .spacing(8)
            .width(Length::Fill);
        if let Some(r) = autostart_row {
            col = col.push(r);
        }
        if layer == WindowLayer::Desktop {
            col = col.push(text(s.widget_hint).size(10).color(theme::INK_DIM));
        }
        col.push(idle_row)
            .push(poll_row)
            .push(
                text(format!("{}: {cfg_path}", s.config_saved_at))
                    .size(10)
                    .color(theme::INK_FAINT),
            )
            .into()
    }
}

fn nav_tab<'a>(label: &'a str, active: bool, target: Tab) -> Element<'a, Message> {
    button(text(label).size(11))
        .padding([4, 10])
        .style(theme::chip_btn_style(active))
        .on_press(Message::SetTab(target))
        .into()
}

fn setting_row<'a>(
    title: &'a str,
    control: impl Into<Element<'a, Message>>,
) -> Element<'a, Message> {
    container(
        row![
            text(title).size(12).color(theme::INK),
            Space::new().width(Length::Fill),
            control.into(),
        ]
        .align_y(Alignment::Center),
    )
    .padding([9, 11])
    .width(Length::Fill)
    .style(theme::card_style(None, false))
    .into()
}

fn filter_visible(agents: &[AgentGroup], hide_idle: bool) -> Vec<AgentGroup> {
    if !hide_idle {
        return agents.to_vec();
    }
    agents
        .iter()
        .filter(|a| a.state != AgentState::Idle)
        .cloned()
        .collect()
}

fn make_demo_group(id: &str, state: AgentState) -> AgentGroup {
    AgentGroup {
        id: id.to_string(),
        key: id.to_string(),
        name: id.to_string(),
        mascot: id.to_string(),
        state,
        state_label: state.label(Lang::En).to_string(),
        project: "demo".to_string(),
        task: "Demo".to_string(),
        focus: "Demo".to_string(),
        title: String::new(),
        meta: String::new(),
        resume_cmd: String::new(),
        cwd: String::new(),
        subagents: 0,
        uptime_min: 1,
        priority: 1,
        steps_done: 0,
        steps_total: 0,
        steps: Vec::new(),
        can_focus: true,
        sessions: Vec::new(),
        count: 1,
        active_count: usize::from(state.is_active()),
    }
}

fn run_snapshot_demo(out_dir: &Path) -> Result<(), String> {
    let renderer = StudioRenderer::new();

    // 1. Working + Waiting studio (0: Claude editing, 1: Antigravity waiting, 2: Codex running, 3: Cursor thinking, 4: Copilot reading)
    let mut sim_work = StudioSim::new();
    let working = vec![
        make_demo_group("claude", AgentState::Edit),
        make_demo_group("antigravity", AgentState::Wait),
        make_demo_group("codex", AgentState::Run),
        make_demo_group("cursor", AgentState::Think),
        make_demo_group("copilot", AgentState::Read),
    ];
    sim_work.sync_agents(&working);
    sim_work.selected_key = Some("antigravity".to_string());
    for _ in 0..160 {
        sim_work.step();
    }
    save_scaled_png(
        &renderer.render_rgba(&sim_work, DayPeriod::Night),
        4,
        &out_dir.join("demo_working_waiting.png"),
    )?;

    // 2. Idle interactions (agents at coffee, plant, window, bookshelf across all 5 fixed desks)
    let mut sim_idle = StudioSim::new();
    let idle = vec![
        make_demo_group("claude", AgentState::Idle),
        make_demo_group("antigravity", AgentState::Idle),
        make_demo_group("codex", AgentState::Idle),
        make_demo_group("cursor", AgentState::Idle),
        make_demo_group("copilot", AgentState::Idle),
    ];
    sim_idle.sync_agents(&idle);
    for step_idx in 0..220 {
        sim_idle.step();
        if step_idx == 75 {
            save_scaled_png(
                &renderer.render_rgba(&sim_idle, DayPeriod::Dusk),
                4,
                &out_dir.join("demo_crossing_lanes.png"),
            )?;
        }
    }
    save_scaled_png(
        &renderer.render_rgba(&sim_idle, DayPeriod::Night),
        4,
        &out_dir.join("demo_idle_interactions.png"),
    )?;

    // 3. Clean idle showcase frame with generous spacing (Coffee, RugLeft, RugCenter, RugRight, Plant)
    let mut sim_anchors = StudioSim::new();
    let anchors_agents = vec![
        make_demo_group("claude", AgentState::Idle),
        make_demo_group("antigravity", AgentState::Idle),
        make_demo_group("codex", AgentState::Idle),
        make_demo_group("cursor", AgentState::Idle),
        make_demo_group("copilot", AgentState::Idle),
    ];
    sim_anchors.sync_agents(&anchors_agents);
    let anchor_targets = [
        (0, agent_studio::SpotId::Coffee, agent_studio::IdleAct::Sip),
        (
            1,
            agent_studio::SpotId::RugLeft,
            agent_studio::IdleAct::Stroll,
        ),
        (
            2,
            agent_studio::SpotId::RugCenter,
            agent_studio::IdleAct::Stretch,
        ),
        (
            3,
            agent_studio::SpotId::RugRight,
            agent_studio::IdleAct::Stroll,
        ),
        (4, agent_studio::SpotId::Plant, agent_studio::IdleAct::Water),
    ];
    for (idx, spot, act_kind) in anchor_targets {
        if let Some(ref mut actor) = sim_anchors.actors[idx] {
            let anch = agent_studio::anchor_for(spot);
            actor.pos_x = anch.x;
            actor.foot_y = anch.foot_y;
            actor.facing = anch.face;
            actor.moving = false;
            actor.act = act_kind;
        }
    }
    sim_anchors.tick = 4;
    save_scaled_png(
        &renderer.render_rgba(&sim_anchors, DayPeriod::Night),
        4,
        &out_dir.join("demo_anchors_all.png"),
    )?;

    // 4. All 4 time-of-day periods (Morning, Afternoon, Dusk, Night) from real engine
    for (period, fname) in [
        (DayPeriod::Morning, "day_morning.png"),
        (DayPeriod::Afternoon, "day_afternoon.png"),
        (DayPeriod::Dusk, "day_dusk.png"),
        (DayPeriod::Night, "day_night.png"),
    ] {
        save_scaled_png(
            &renderer.render_rgba(&sim_work, period),
            2,
            &out_dir.join(fname),
        )?;
    }

    // 5. Authentic 6x mascot portraits from sprites::build_library()
    let lib = agent_studio::sprites::build_library();
    let scale = 6u32;
    for id in ["claude", "antigravity", "codex", "cursor", "copilot"] {
        let frame = &lib[id].idle[0];
        let w = 16 * scale;
        let h = 18 * scale;
        let mut img = ::image::ImageBuffer::new(w, h);
        for y in 0..h {
            for x in 0..w {
                let px = frame[(y / scale) as usize * 16 + (x / scale) as usize];
                img.put_pixel(x, y, ::image::Rgba(px));
            }
        }
        img.save(out_dir.join(format!("mascot_{id}.png")))
            .map_err(|e| e.to_string())?;
    }

    export_app_icons(out_dir)?;
    Ok(())
}

fn export_gif_frames(out_dir: &Path) -> Result<(), String> {
    std::fs::create_dir_all(out_dir).map_err(|e| e.to_string())?;
    let renderer = StudioRenderer::new();
    let mut sim = StudioSim::new();

    // Start with 5 fixed desks: Claude editing, Antigravity idle (roaming), Codex running, Cursor waiting, Copilot reading
    let phase_one = vec![
        make_demo_group("claude", AgentState::Edit),
        make_demo_group("antigravity", AgentState::Idle),
        make_demo_group("codex", AgentState::Run),
        make_demo_group("cursor", AgentState::Wait),
        make_demo_group("copilot", AgentState::Read),
    ];
    sim.sync_agents(&phase_one);

    for _ in 0..24 {
        sim.step();
    }

    // 60 frames stepped by 2 simulation ticks (~7.5s animated showcase)
    for frame_idx in 0..60usize {
        if frame_idx == 28 {
            let phase_two = vec![
                make_demo_group("claude", AgentState::Idle),
                make_demo_group("antigravity", AgentState::Wait),
                make_demo_group("codex", AgentState::Idle),
                make_demo_group("cursor", AgentState::Idle),
                make_demo_group("copilot", AgentState::Idle),
            ];
            sim.sync_agents(&phase_two);
        }
        sim.step();
        sim.step();
        save_scaled_png(
            &renderer.render_rgba(&sim, DayPeriod::Night),
            3,
            &out_dir.join(format!("frame_{frame_idx:03}.png")),
        )?;
    }

    Ok(())
}

fn export_idle_gif_frames(out_dir: &Path) -> Result<(), String> {
    std::fs::create_dir_all(out_dir).map_err(|e| e.to_string())?;
    let renderer = StudioRenderer::new();
    let mut sim = StudioSim::with_seed(9090);

    let all_idle = vec![
        make_demo_group("claude", AgentState::Idle),
        make_demo_group("antigravity", AgentState::Idle),
        make_demo_group("codex", AgentState::Idle),
        make_demo_group("cursor", AgentState::Idle),
        make_demo_group("copilot", AgentState::Idle),
    ];
    sim.sync_agents(&all_idle);

    for _ in 0..32 {
        sim.step();
    }

    // 60 frames showcasing unique organic idle choreography across all 5 mascots
    for frame_idx in 0..60usize {
        sim.step();
        sim.step();
        save_scaled_png(
            &renderer.render_rgba(&sim, DayPeriod::Dusk),
            3,
            &out_dir.join(format!("frame_{frame_idx:03}.png")),
        )?;
    }

    Ok(())
}

fn export_app_icons(out_dir: &Path) -> Result<(), String> {
    let lib = agent_studio::sprites::build_library();
    let frame = &lib["antigravity"].idle[0];
    for size in [32u32, 128, 256] {
        let mut img = ::image::ImageBuffer::new(size, size);
        for y in 0..size {
            for x in 0..size {
                // Dark rounded background tile + centered 16x18 sprite
                let bg = [11u8, 16, 27, 255];
                let sx = (x * 16) / size;
                let sy = (y * 18) / size;
                let px = frame[(sy as usize) * 16 + (sx as usize)];
                let out = if px[3] > 127 { px } else { bg };
                img.put_pixel(x, y, ::image::Rgba(out));
            }
        }
        img.save(out_dir.join(format!("icon_{size}.png")))
            .map_err(|e| e.to_string())?;
    }
    Ok(())
}

/// Initial window placement: the saved geometry when it is still on a
/// connected monitor, otherwise the top-right corner of the main screen.
fn initial_placement(config: &AppConfig) -> (window::Position, Size) {
    if let Some(g) = config.window_geometry {
        let size = Size::new(g.width.max(MIN_SIZE.width), g.height.max(MIN_SIZE.height));
        // Keep the whole widget visible, even if the saved spot is now partly
        // under the taskbar or the screen layout changed.
        if let Some((x, y)) = desktop::fit_on_screen(g.x, g.y, size.width, size.height) {
            return (window::Position::Specific(Point::new(x, y)), size);
        }
        return (window::Position::Default, size);
    }
    let position = if config.layer() == WindowLayer::Desktop {
        window::Position::SpecificWith(|win, screen| {
            Point::new((screen.width - win.width - 32.0).max(0.0), 32.0)
        })
    } else {
        window::Position::Default
    };
    (position, DEFAULT_SIZE)
}

fn app_icon() -> Option<window::Icon> {
    window::icon::from_file_data(
        include_bytes!("../../../assets/icons/icon_256.png"),
        Some(::image::ImageFormat::Png),
    )
    .ok()
}

fn main() -> iced::Result {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if !args.is_empty() {
        desktop::attach_parent_console();
    }
    if let Some(pos) = args.iter().position(|a| a == "--export-gif-frames") {
        let dir = args
            .get(pos + 1)
            .map(Path::new)
            .unwrap_or_else(|| Path::new("/tmp/agent-studio-frames"));
        if let Err(e) = export_gif_frames(dir) {
            eprintln!("gif frame export error: {e}");
            std::process::exit(1);
        }
        println!("GIF frames saved to {}", dir.display());
        return Ok(());
    }
    if let Some(pos) = args.iter().position(|a| a == "--export-idle-gif-frames") {
        let dir = args
            .get(pos + 1)
            .map(Path::new)
            .unwrap_or_else(|| Path::new("/tmp/agent-studio-idle-frames"));
        if let Err(e) = export_idle_gif_frames(dir) {
            eprintln!("idle gif frame export error: {e}");
            std::process::exit(1);
        }
        println!("Idle GIF frames saved to {}", dir.display());
        return Ok(());
    }
    if let Some(pos) = args.iter().position(|a| a == "--snapshot-demo") {
        let dir = args
            .get(pos + 1)
            .map(Path::new)
            .unwrap_or_else(|| Path::new("/tmp/agent-studio-shots"));
        if let Err(e) = run_snapshot_demo(dir) {
            eprintln!("snapshot error: {e}");
            std::process::exit(1);
        }
        println!("Snapshots saved to {}", dir.display());
        return Ok(());
    }

    // Opening AgentStudio again (Start menu, desktop shortcut, sign-in entry)
    // must not stack a second widget on the desktop.
    if desktop::already_running() {
        desktop::show_existing_instance();
        return Ok(());
    }

    let config = AppConfig::load();
    let (position, size) = initial_placement(&config);
    let widget = config.layer() == WindowLayer::Desktop;

    iced::application(App::boot, App::update, App::view)
        .title(App::title)
        .theme(App::theme)
        .subscription(App::subscription)
        .window(window::Settings {
            size,
            position,
            min_size: Some(MIN_SIZE),
            resizable: true,
            decorations: !widget,
            level: iced_level(config.layer()),
            icon: app_icon(),
            // Save the window geometry before closing (Alt+F4, close button).
            exit_on_close_request: false,
            #[cfg(windows)]
            platform_specific: window::settings::PlatformSpecific {
                skip_taskbar: widget,
                undecorated_shadow: true,
                corner_preference: window::settings::platform::CornerPreference::Round,
                ..Default::default()
            },
            ..Default::default()
        })
        .run()
}
