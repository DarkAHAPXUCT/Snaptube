use dioxus::prelude::*;

#[derive(Clone, Copy, PartialEq)]
enum Screen { Search, YouTube, Music, Player, Settings, Account, Theme }

fn main() { dioxus::launch(App); }

#[component]
fn App() -> Element {
    let mut screen = use_signal(|| Screen::Search);
    let mut query = use_signal(String::new);
    let mut is_playing = use_signal(|| false);
    let mut dark_theme = use_signal(|| false);

    let bg = if dark_theme() { "#121212" } else { "#ffffff" };
    let fg = if dark_theme() { "#f3f4f6" } else { "#111111" };
    let card_bg = if dark_theme() { "#1e1e1e" } else { "#f5f5f7" };
    let muted = if dark_theme() { "#9ca3af" } else { "#777777" };
    let border = if dark_theme() { "#2c2c2c" } else { "#eeeeee" };
    let wm_fill = if dark_theme() { "#1a1a1a" } else { "#f7f7f7" };

    rsx! {
        div {
            style: "display: flex; flex-direction: column; height: 100vh; width: 100vw; background-color: {bg}; color: {fg}; font-family: sans-serif; overflow: hidden; position: relative;",
            if screen() == Screen::Search { Watermarks { fill_color: wm_fill } }
            if matches!(screen(), Screen::Search | Screen::YouTube | Screen::Music) {
                div {
                    style: "position: relative; z-index: 1; display: flex; justify-content: space-around; align-items: center; padding: 48px 16px 14px 16px; border-bottom: 1px solid {border};",
                    for (label, target) in [("Поиск", Screen::Search), ("YouTube", Screen::YouTube), ("Музыка", Screen::Music)] {
                        div {
                            onclick: move |_| screen.set(target),
                            style: if screen() == target { "font-size: 16px; font-weight: 700; color: {fg}; padding-bottom: 8px; border-bottom: 3px solid #FDD835;" } else { "font-size: 16px; font-weight: 500; color: {muted}; padding-bottom: 8px; border-bottom: 3px solid transparent;" },
                            "{label}"
                        }
                    }
                }
            }
            div {
                style: "position: relative; z-index: 1; flex: 1; display: flex; flex-direction: column; overflow-y: auto;",
                match screen() {
                    Screen::Search => rsx! {
                        div {
                            style: "flex: 1; display: flex; flex-direction: column; align-items: center; justify-content: center; padding: 0 24px 50px 24px;",
                            div { style: "font-size: 42px; font-weight: 800; color: #FDD835; margin-bottom: 32px;", "Snaptube" }
                            div {
                                style: "width: 100%; height: 56px; border: 1.5px solid {border}; background-color: {bg}; border-radius: 28px; display: flex; align-items: center; padding: 0 10px 0 20px;",
                                input { r#type: "text", placeholder: "Поиск", value: "{query}", oninput: move |e| query.set(e.value()), style: "flex: 1; border: none; outline: none; background: transparent; font-size: 17px; color: {fg};" }
                                button { onclick: move |_| screen.set(Screen::Player), style: "background-color: #FDD835; border: none; border-radius: 20px; padding: 9px 18px; font-size: 15px; font-weight: 700; color: #111111;", "Найти" }
                            }
                        }
                    },
                    Screen::YouTube => rsx! {
                        div {
                            style: "flex: 1; display: flex; flex-direction: column; align-items: center; justify-content: center; padding: 24px; text-align: center;",
                            p { style: "font-size: 16px; color: {muted}; margin-bottom: 18px;", "Подключите аккаунт Google для загрузки ваших плейлистов" }
                            button { onclick: move |_| screen.set(Screen::Account), style: "background-color: #FDD835; border: none; border-radius: 24px; padding: 12px 28px; font-size: 16px; font-weight: 700; color: #111111;", "Войти" }
                        }
                    },
                    Screen::Music => rsx! {
                        div {
                            style: "flex: 1; display: flex; flex-direction: column; align-items: center; justify-content: center; padding: 24px; text-align: center;",
                            p { style: "font-size: 16px; color: {muted}; margin-bottom: 18px;", "Аудиорежим и фоновое воспроизведение" }
                            button { onclick: move |_| { is_playing.set(true); screen.set(Screen::Player); }, style: "background-color: #FDD835; border: none; border-radius: 24px; padding: 12px 28px; font-size: 16px; font-weight: 700; color: #111111;", "Открыть плеер" }
                        }
                    },
                    Screen::Player => rsx! {
                        div {
                            style: "flex: 1; display: flex; flex-direction: column; align-items: center; justify-content: center; padding: 24px; gap: 24px;",
                            div { style: "width: 200px; height: 200px; border-radius: 24px; background-color: {card_bg}; display: flex; align-items: center; justify-content: center; font-size: 16px; color: {muted};", if is_playing() { "▶ Играет в фоне" } else { "На паузе" } }
                            div {
                                style: "display: flex; align-items: center; gap: 14px; width: 100%; max-width: 300px;",
                                button { onclick: move |_| is_playing.toggle(), style: "flex: 1; height: 52px; background-color: #FDD835; border: none; border-radius: 26px; font-size: 16px; font-weight: 700; color: #111111;", if is_playing() { "Пауза" } else { "Воспроизвести" } }
                                button { onclick: move |_| is_playing.toggle(), style: "width: 52px; height: 52px; border-radius: 26px; border: 1.5px solid {border}; background-color: {card_bg}; color: {fg}; font-size: 18px;", "🎧" }
                            }
                        }
                    },
                    Screen::Settings => rsx! {
                        div {
                            style: "flex: 1; display: flex; flex-direction: column; padding: 36px 20px 20px 20px; gap: 12px;",
                            div { style: "font-size: 26px; font-weight: 700; margin-bottom: 12px;", "Настройки" }
                            div { onclick: move |_| screen.set(Screen::Account), style: "padding: 18px; border-radius: 14px; background-color: {card_bg}; display: flex; justify-content: space-between; align-items: center;", span { style: "font-size: 17px;", "Уч. запись Google" } span { style: "font-size: 15px; color: {muted};", "Вход >" } }
                            div { onclick: move |_| screen.set(Screen::Theme), style: "padding: 18px; border-radius: 14px; background-color: {card_bg}; display: flex; justify-content: space-between; align-items: center;", span { style: "font-size: 17px;", "Тема" } span { style: "font-size: 15px; color: {muted};", if dark_theme() { "Тёмная >" } else { "Светлая >" } } }
                        }
                    },
                    Screen::Account => rsx! {
                        div {
                            style: "flex: 1; display: flex; flex-direction: column; padding: 36px 20px 24px 20px;",
                            div { onclick: move |_| screen.set(Screen::Settings), style: "font-size: 17px; color: {muted}; margin-bottom: 24px;", "← Назад" }
                            div { style: "font-size: 24px; font-weight: 700; margin-bottom: 12px;", "Вход в YouTube" }
                            p { style: "font-size: 16px; color: {muted}; line-height: 1.4; margin-bottom: auto;", "Авторизация через официальный аккаунт Google для доступа к вашим плейлистам." }
                            button { onclick: move |_| { let _ = open::that("https://google.com"); }, style: "width: 100%; height: 54px; background-color: #FDD835; border: none; border-radius: 27px; font-size: 16px; font-weight: 700; color: #111111;", "Войти через Google" }
                        }
                    },
                    Screen::Theme => rsx! {
                        div {
                            style: "flex: 1; display: flex; flex-direction: column; padding: 36px 20px 24px 20px; gap: 12px;",
                            div { onclick: move |_| screen.set(Screen::Settings), style: "font-size: 17px; color: {muted}; margin-bottom: 16px;", "← Назад" }
                            div { style: "font-size: 24px; font-weight: 700; margin-bottom: 12px;", "Тема" }
                            div { onclick: move |_| dark_theme.set(false), style: "padding: 18px; border-radius: 14px; background-color: {card_bg}; display: flex; justify-content: space-between;", span { style: "font-size: 17px;", "Светлая" } if !dark_theme() { span { style: "color: #FDD835; font-weight: 700;", "✓" } } }
                            div { onclick: move |_| dark_theme.set(true), style: "padding: 18px; border-radius: 14px; background-color: {card_bg}; display: flex; justify-content: space-between;", span { style: "font-size: 17px;", "Тёмная" } if dark_theme() { span { style: "color: #FDD835; font-weight: 700;", "✓" } } }
                        }
                    },
                }
            }
            div {
                style: "position: relative; z-index: 1; display: flex; justify-content: space-around; align-items: center; height: 68px; border-top: 1px solid {border}; background-color: {bg}; flex-shrink: 0;",
                for (label, target, is_active) in [("Поиск", Screen::Search, matches!(screen(), Screen::Search | Screen::YouTube | Screen::Music)), ("Плеер", Screen::Player, screen() == Screen::Player), ("Настройки", Screen::Settings, matches!(screen(), Screen::Settings | Screen::Account | Screen::Theme))] {

div { onclick: move |_| screen.set(target), style: if is_active { "flex: 1; text-align: center; font-size: 14px; font-weight: 700; color: {fg};" } else { "flex: 1; text-align: center; font-size: 14px; font-weight: 400; color: {muted};" }, "{label}" }
}
}
}
}
}
#[component]
fn Watermarks(fill_color: &'static str) -> Element {
rsx! {
div {
style: "position: absolute; top: 0; left: 0; width: 100%; height: 100%; display: flex; flex-direction: column; justify-content: space-between; padding: 80px 10px; pointer-events: none; z-index: 0;",
div { style: "display: flex; justify-content: space-between;",
svg { width: "130", height: "130", view_box: "0 0 24 24", fill: "{fill_color}", path { d: "M21.58 7.19c-.23-.86-.9-1.53-1.76-1.76C18.25 5 12 5 12 5s-6.25 0-7.82.43c-.86.23-1.53.9-1.76 1.76C2 8.75 2 12 2 12s0 3.25.42 4.81c.23.86.9 1.53 1.76 1.76C5.75 19 12 19 12 19s6.25 0 7.82-.43c.86-.23 1.53-.9 1.76-1.76C22 15.25 22 12 22 12s0-3.25-.42-4.81zM10 15V9l5.2 3-5.2 3z" } }
svg { width: "130", height: "130", view_box: "0 0 24 24", fill: "{fill_color}", path { d: "M19.59 6.69a4.83 4.83 0 0 1-3.77-4.25V2h-3.45v13.67a2.89 2.89 0 0 1-5.2 1.74 2.89 2.89 0 0 1 2.31-4.64 2.93 2.93 0 0 1 .88.13V9.4a6.84 6.84 0 0 0-1-.05A6.33 6.33 0 0 0 5 20.1a6.34 6.34 0 0 0 10.86-4.43v-7a8.16 8.16 0 0 0 4.77 1.52v-3.4a4.85 4.85 0 0 1-1-.1z" } }
}
div { style: "display: flex; justify-content: space-between;",
svg { width: "130", height: "130", view_box: "0 0 24 24", fill: "{fill_color}", path { d: "M19.59 6.69a4.83 4.83 0 0 1-3.77-4.25V2h-3.45v13.67a2.89 2.89 0 0 1-5.2 1.74 2.89 2.89 0 0 1 2.31-4.64 2.93 2.93 0 0 1 .88.13V9.4a6.84 6.84 0 0 0-1-.05A6.33 6.33 0 0 0 5 20.1a6.34 6.34 0 0 0 10.86-4.43v-7a8.16 8.16 0 0 0 4.77 1.52v-3.4a4.85 4.85 0 0 1-1-.1z" } }
svg { width: "130", height: "130", view_box: "0 0 24 24", fill: "{fill_color}", path { d: "M21.58 7.19c-.23-.86-.9-1.53-1.76-1.76C18.25 5 12 5 12 5s-6.25 0-7.82.43c-.86.23-1.53.9-1.76 1.76C2 8.75 2 12 2 12s0 3.25.42 4.81c.23.86.9 1.53 1.76 1.76C5.75 19 12 19 12 19s6.25 0 7.82-.43c.86-.23 1.53-.9 1.76-1.76C22 15.25 22 12 22 12s0-3.25-.42-4.81zM10 15V9l5.2 3-5.2 3z" } }
}
}
}
}

fn open_login_page() {
    let url = "https://google.com";
    #[cfg(target_arch = "wasm32")]
    if let Some(w) = web_sys::window() {
        let _ = w.open_with_url(url);
    }
    #[cfg(not(target_arch = "wasm32"))]
    let _ = open::that(url);
}
