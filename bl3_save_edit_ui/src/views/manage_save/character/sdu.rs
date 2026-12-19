use std::rc::Rc;

use derivative::Derivative;
use iced::alignment::Horizontal;
use iced::{
    button, text_input, tooltip, Alignment, Button, Color, Column, Container, Length, Row, Text,
    Tooltip,
};

use bl3_save_edit_core::bl3_save::sdu::SaveSduSlot;

use crate::bl3_ui::{Bl3Message, InteractionMessage};
use crate::bl3_ui_style::{Bl3UiStyle, Bl3UiTooltipStyle};
use crate::i18n::{is_chinese, tr, tr_label};
use crate::resources::fonts::{font_for_text, JETBRAINS_MONO, JETBRAINS_MONO_BOLD};
use crate::views::manage_save::character::{CharacterSduMessage, SaveCharacterInteractionMessage};
use crate::views::manage_save::ManageSaveInteractionMessage;
use crate::views::InteractionExt;
use crate::widgets::number_input::NumberInput;
use crate::widgets::text_margin::TextMargin;

#[derive(Derivative)]
#[derivative(Debug, Default)]
pub struct SduUnlockField {
    name: String,
    text_margin: usize,
    pub sdu_slot: SaveSduSlot,
    pub input: i32,
    input_state: text_input::State,
    #[derivative(
        Debug = "ignore",
        Default(value = "Rc::new(CharacterSduMessage::Backpack)")
    )]
    on_changed: Rc<dyn Fn(i32) -> CharacterSduMessage>,
}

impl SduUnlockField {
    pub fn new<F>(text_margin: usize, sdu_slot: SaveSduSlot, on_changed: F) -> Self
    where
        F: 'static + Fn(i32) -> CharacterSduMessage,
    {
        SduUnlockField {
            name: sdu_slot.to_string(),
            text_margin,
            sdu_slot,
            on_changed: Rc::new(on_changed),
            ..Default::default()
        }
    }

    pub fn view(&mut self) -> Row<Bl3Message> {
        let on_changed = self.on_changed.clone();
        let minimum = 0;
        let maximum = self.sdu_slot.maximum();
        let name = tr_label(&self.name);
        let name_font = font_for_text(&name, JETBRAINS_MONO);

        Row::new()
            .push(
                TextMargin::new(&name, self.text_margin)
                    .0
                    .font(name_font)
                    .size(17)
                    .color(Color::from_rgb8(220, 220, 220))
                    .width(Length::FillPortion(8)),
            )
            .push(
                Tooltip::new(
                    NumberInput::new(
                        &mut self.input_state,
                        self.input,
                        minimum,
                        Some(maximum),
                        move |v| {
                            InteractionMessage::ManageSaveInteraction(
                                ManageSaveInteractionMessage::Character(
                                    SaveCharacterInteractionMessage::SduMessage(on_changed(v)),
                                ),
                            )
                        },
                    )
                    .0
                    .width(Length::FillPortion(3))
                    .font(JETBRAINS_MONO)
                    .padding(10)
                    .size(17)
                    .style(Bl3UiStyle)
                    .into_element(),
                    if is_chinese() {
                        format!("等级必须在 {} 到 {} 之间", minimum, maximum)
                    } else {
                        format!("Level must be between {} and {}", minimum, maximum)
                    },
                    tooltip::Position::Top,
                )
                .gap(10)
                .padding(10)
                .font(if is_chinese() { crate::resources::fonts::CJK_FONT } else { JETBRAINS_MONO })
                .size(17)
                .style(Bl3UiTooltipStyle),
            )
            .width(Length::Fill)
            .align_items(Alignment::Center)
    }
}

#[derive(Debug)]
pub struct SduUnlocker {
    pub backpack: SduUnlockField,
    pub sniper: SduUnlockField,
    pub heavy: SduUnlockField,
    pub shotgun: SduUnlockField,
    pub grenade: SduUnlockField,
    pub smg: SduUnlockField,
    pub assault_rifle: SduUnlockField,
    pub pistol: SduUnlockField,
    unlock_all_button_state: button::State,
}

impl std::default::Default for SduUnlocker {
    fn default() -> Self {
        Self {
            backpack: SduUnlockField::new(0, SaveSduSlot::Backpack, CharacterSduMessage::Backpack),
            sniper: SduUnlockField::new(4, SaveSduSlot::Sniper, CharacterSduMessage::Sniper),
            heavy: SduUnlockField::new(0, SaveSduSlot::Heavy, CharacterSduMessage::Heavy),
            shotgun: SduUnlockField::new(4, SaveSduSlot::Shotgun, CharacterSduMessage::Shotgun),
            grenade: SduUnlockField::new(0, SaveSduSlot::Grenade, CharacterSduMessage::Grenade),
            smg: SduUnlockField::new(4, SaveSduSlot::Smg, CharacterSduMessage::Smg),
            assault_rifle: SduUnlockField::new(
                0,
                SaveSduSlot::Ar,
                CharacterSduMessage::AssaultRifle,
            ),
            pistol: SduUnlockField::new(4, SaveSduSlot::Pistol, CharacterSduMessage::Pistol),
            unlock_all_button_state: button::State::default(),
        }
    }
}

impl SduUnlocker {
    pub fn view(&mut self) -> Container<Bl3Message> {
        Container::new(
            Column::new()
                .push(
                    Container::new(
                        Text::new(tr("SDU Management", "SDU 管理"))
                            .font(font_for_text(tr("SDU Management", "SDU 管理"), JETBRAINS_MONO_BOLD))
                            .size(17)
                            .color(Color::from_rgb8(242, 203, 5)),
                    )
                    .padding(10)
                    .align_x(Horizontal::Center)
                    .width(Length::Fill)
                    .style(Bl3UiStyle),
                )
                .push(
                    Container::new(
                        Column::new()
                            .push(
                                Row::new()
                                    .push(self.backpack.view())
                                    .push(self.sniper.view()),
                            )
                            .push(Row::new().push(self.heavy.view()).push(self.shotgun.view()))
                            .push(Row::new().push(self.grenade.view()).push(self.smg.view()))
                            .push(
                                Row::new()
                                    .push(self.assault_rifle.view())
                                    .push(self.pistol.view()),
                            )
                            .push(
                                Container::new(
                                    Button::new(
                                        &mut self.unlock_all_button_state,
                                        Text::new(tr("Max All SDU Levels", "SDU 全部拉满"))
                                            .font(font_for_text(
                                                tr("Max All SDU Levels", "SDU 全部拉满"),
                                                JETBRAINS_MONO_BOLD,
                                            ))
                                            .size(17),
                                    )
                                    .on_press(InteractionMessage::ManageSaveInteraction(
                                        ManageSaveInteractionMessage::Character(
                                            SaveCharacterInteractionMessage::MaxSduSlotsPressed,
                                        ),
                                    ))
                                    .padding(10)
                                    .style(Bl3UiStyle)
                                    .into_element(),
                                )
                                .padding(5),
                            )
                            .align_items(Alignment::Center)
                            .spacing(15),
                    )
                    .padding(20)
                    .style(Bl3UiStyle),
                ),
        )
    }
}
