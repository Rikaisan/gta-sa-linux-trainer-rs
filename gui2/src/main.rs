use std::str::FromStr;

use iced::{Alignment, Font, Length, Size, Subscription, padding, window};
use iced::widget::{Space, button, checkbox, column, row, rule, text, text_input};
use iced::time::{Duration, Instant};
use lib::cheats::player;

struct App {
    pid: i32,
    last_update: Instant,
    health: f32,
    armor: f32,
    money: i32,
    health_input: String,
    armor_input: String,
    money_input: String,
    inf_ammo: bool
}

impl App {
    fn new() -> Self {
        let Some(pid) = lib::util::get_gta_sa_pid() else {
            panic!("Game not running!");
        };
        Self {
            pid: pid as i32,
            last_update: Instant::now(),
            health: player::health::get(pid as i32).unwrap_or(100.0),
            armor: player::armor::get(pid as i32).unwrap_or(100.0),
            money: player::money::get(pid as i32).unwrap_or(500),
            health_input: String::from("100.0"),
            armor_input: String::from("100.0"),
            money_input: String::from("1000000"),
            inf_ammo: player::infinite_ammo::is_enabled(pid as i32).unwrap_or(false)
        }
    }

    fn subscription(&self) -> Subscription<Message> {
        window::frames().map(|_| Message::UpdateStats)
    }

    fn update(&mut self, msg: Message, now: Instant) {
        match msg {
            Message::SetInput(stat, new_value) => match stat {
                InputStat::Health => if let Some(val) = validate_num::<f32>(new_value) { self.health_input = val },
                InputStat::Armor => if let Some(val) = validate_num::<f32>(new_value) { self.armor_input = val },
                InputStat::Money => if let Some(val) = validate_num::<i32>(new_value) { self.money_input = val },
            },
            Message::SetStat(stat) => match stat {
                InputStat::Health => { let _ = player::health::set(self.pid, self.health_input.parse().expect("Error parsing health input")); },
                InputStat::Armor => { let _ = player::armor::set(self.pid, self.armor_input.parse().expect("Error parsing armor input")); },
                InputStat::Money => { let _ = player::money::set(self.pid, self.money_input.parse().expect("Error parsing money input")); },
            },
            Message::SetInfiniteAmmo(new_value) => {
                self.inf_ammo = new_value;
                if new_value {
                    let _ = player::infinite_ammo::enable(self.pid);
                } else {
                    let _ = player::infinite_ammo::disable(self.pid);
                }
            },
            Message::UpdateStats => {
                if self.last_update.elapsed() >= Duration::from_millis(500) {
                    if let Ok(health) = player::health::get(self.pid) { self.health = health };
                    if let Ok(armor) = player::armor::get(self.pid) { self.armor = armor };
                    if let Ok(money) = player::money::get(self.pid) { self.money = money };
                    self.last_update = now;
                }
            },
        }
    }

    fn draw(&'_ self) -> iced::Element<'_, Message> {
        column![
            text!("GTA:SA Trainer")
                .width(Length::Fill)
                .height(Length::Fixed(42.0))
                .center()
                .font(Font {weight: iced::font::Weight::Medium, ..Default::default() })
                .size(20),
            rule::horizontal(1),
            Space::new().height(Length::Fixed(12.0)),
            column![
                row![
                    text!("Health:").width(Length::Fixed(50.0)),
                    text(self.health.to_string()).width(Length::Fixed(50.0)),
                ].align_y(Alignment::Center)
                .spacing(10)
                .padding(padding::horizontal(10)),
                row![
                    text!("Armor:").width(Length::Fixed(50.0)),
                    text(self.armor.to_string()).width(Length::Fixed(50.0)),
                ].align_y(Alignment::Center)
                .spacing(10)
                .padding(padding::horizontal(10)),
                row![
                    text!("Money:").width(Length::Fixed(50.0)),
                    text(self.money.to_string()).width(Length::Fixed(50.0)),
                ].align_y(Alignment::Center)
                .spacing(10)
                .padding(padding::horizontal(10))
            ].spacing(4),
            Space::new().height(Length::Fixed(12.0)),
            rule::horizontal(1),
            Space::new().height(Length::Fixed(12.0)),
            column![
                row![
                    text!("Health").width(Length::Fixed(50.0)),
                    text_input("New amount", &self.health_input.to_string())
                        .on_input(|new_value| Message::SetInput(InputStat::Health, new_value)),
                    button("Set")
                        .on_press(Message::SetStat(InputStat::Health))
                ].align_y(Alignment::Center)
                .spacing(10)
                .padding(padding::horizontal(10)),
                row![
                    text!("Armor").width(Length::Fixed(50.0)),
                    text_input("New amount", &self.armor_input.to_string())
                        .on_input(|new_value| Message::SetInput(InputStat::Armor, new_value)),
                    button("Set")
                        .on_press(Message::SetStat(InputStat::Armor))
                ].align_y(Alignment::Center)
                .spacing(10)
                .padding(padding::horizontal(10)),
                row![
                    text!("Money").width(Length::Fixed(50.0)),
                    text_input("New amount", &self.money_input.to_string())
                        .on_input(|new_value| Message::SetInput(InputStat::Money, new_value)),
                    button("Set")
                        .on_press(Message::SetStat(InputStat::Money))
                ].align_y(Alignment::Center)
                .spacing(10)
                .padding(padding::horizontal(10))
            ].spacing(4),
            Space::new().height(Length::Fixed(12.0)),
            rule::horizontal(1),
            Space::new().height(Length::Fixed(12.0)),
            row![
                text!("Infinite Ammo"),
                checkbox(self.inf_ammo).on_toggle(|new_value| Message::SetInfiniteAmmo(new_value))
            ].spacing(10)
            .padding(padding::horizontal(10))
            .align_y(Alignment::Center)
        ].into()
    }
}

#[derive(Debug, Clone)]
enum InputStat {
    Health,
    Armor,
    Money
}

#[derive(Debug, Clone)]
enum Message {
    SetInput(InputStat, String),
    SetStat(InputStat),
    SetInfiniteAmmo(bool),
    UpdateStats,
}

fn main() -> iced::Result {
    iced::application::timed(App::new, App::update, App::subscription, App::draw)
        .window_size(Size::new(300.0, 400.0))
        .resizable(false)
        .run()
}

fn validate_num<T: FromStr>(new_value: String) -> Option<String> {
    new_value.parse::<T>().ok().map(|_| new_value)
}