use std::path::PathBuf;

use iced::{
    button, text_input, Alignment, Button, Color, Column, Container, Length, Row, Text, TextInput,
};

use crate::bl3_ui::{Bl3Message, InteractionMessage, MessageResult};
use crate::bl3_ui_style::Bl3UiStyle;
use crate::i18n::{language, tr, Language};
use crate::resources::fonts::{
    font_for_text, CJK_FONT, JETBRAINS_MONO, JETBRAINS_MONO_BOLD,
};
use crate::views::InteractionExt;
use crate::widgets::labelled_element::LabelledElement;

#[derive(Debug, Default)]
pub struct SettingsState {
    pub config_dir_input: String,
    pub config_dir_input_state: text_input::State,
    pub open_config_dir_button_state: button::State,
    pub backup_dir_input: String,
    pub backup_dir_input_state: text_input::State,
    pub open_backup_dir_button_state: button::State,
    pub change_backup_dir_button_state: button::State,
    pub choose_backup_dir_window_open: bool,
    pub saves_dir_input: String,
    pub saves_dir_input_state: text_input::State,
    pub open_saves_dir_button_state: button::State,
    pub change_saves_dir_button_state: button::State,
    pub choose_saves_dir_window_open: bool,
    pub decrease_ui_scale_button_state: button::State,
    pub increase_ui_scale_button_state: button::State,
    pub ui_scale_factor: f64,
    pub language_chinese_button_state: button::State,
    pub language_english_button_state: button::State,
}

#[derive(Debug, Clone)]
pub enum SettingsInteractionMessage {
    OpenConfigDir,
    OpenConfigDirCompleted(MessageResult<()>),
    OpenBackupDir,
    OpenBackupDirCompleted(MessageResult<()>),
    ChangeBackupDir,
    ChangeBackupDirCompleted(MessageResult<PathBuf>),
    OpenSavesDir,
    OpenSavesDirCompleted(MessageResult<()>),
    ChangeSavesDir,
    ChangeSavesDirCompleted(MessageResult<PathBuf>),
    DecreaseUIScale,
    IncreaseUIScale,
    SetLanguage(Language),
}

pub fn view(settings_state: &mut SettingsState) -> Container<Bl3Message> {
    let change_folder_label = tr("Change Folder", "更改文件夹");
    let open_folder_label = tr("Open Folder", "打开文件夹");

    let mut change_backup_dir_button = Button::new(
        &mut settings_state.change_backup_dir_button_state,
        Text::new(change_folder_label)
            .font(font_for_text(change_folder_label, JETBRAINS_MONO_BOLD))
            .size(17),
    )
    .padding(10)
    .style(Bl3UiStyle);

    if !settings_state.choose_backup_dir_window_open {
        change_backup_dir_button = change_backup_dir_button.on_press(
            InteractionMessage::SettingsInteraction(SettingsInteractionMessage::ChangeBackupDir),
        );
    }

    let config_dir = Container::new(
        Row::new()
            .push(
                LabelledElement::create(
                    tr("Config folder", "配置目录"),
                    Length::Units(140),
                    TextInput::new(
                        &mut settings_state.config_dir_input_state,
                        tr("Loading config...", "正在加载配置..."),
                        &settings_state.config_dir_input,
                        |_| InteractionMessage::Ignore,
                    )
                    .font(font_for_text(
                        tr("Loading config...", "正在加载配置..."),
                        JETBRAINS_MONO,
                    ))
                    .padding(10)
                    .size(17)
                    .style(Bl3UiStyle)
                    .into_element(),
                )
                .spacing(15)
                .width(Length::FillPortion(9))
                .align_items(Alignment::Center),
            )
            .push(
                Button::new(
                    &mut settings_state.open_config_dir_button_state,
                    Text::new(open_folder_label)
                        .font(font_for_text(open_folder_label, JETBRAINS_MONO_BOLD))
                        .size(17),
                )
                .on_press(InteractionMessage::SettingsInteraction(
                    SettingsInteractionMessage::OpenConfigDir,
                ))
                .padding(10)
                .style(Bl3UiStyle)
                .into_element(),
            )
            .align_items(Alignment::Center),
    )
    .width(Length::Fill)
    .height(Length::Units(36))
    .style(Bl3UiStyle);

    let backup_dir = Container::new(
        Row::new()
            .push(
                LabelledElement::create(
                    tr("Backups folder", "备份目录"),
                    Length::Units(140),
                    TextInput::new(
                        &mut settings_state.backup_dir_input_state,
                        tr("Choose a saves folder first...", "请先选择存档文件夹..."),
                        &settings_state.backup_dir_input,
                        |_| InteractionMessage::Ignore,
                    )
                    .font(font_for_text(
                        tr("Choose a saves folder first...", "请先选择存档文件夹..."),
                        JETBRAINS_MONO,
                    ))
                    .padding(10)
                    .size(17)
                    .style(Bl3UiStyle)
                    .into_element(),
                )
                .spacing(15)
                .width(Length::FillPortion(9))
                .align_items(Alignment::Center),
            )
            .push(
                Button::new(
                    &mut settings_state.open_backup_dir_button_state,
                    Text::new(open_folder_label)
                        .font(font_for_text(open_folder_label, JETBRAINS_MONO_BOLD))
                        .size(17),
                )
                .on_press(InteractionMessage::SettingsInteraction(
                    SettingsInteractionMessage::OpenBackupDir,
                ))
                .padding(10)
                .style(Bl3UiStyle)
                .into_element(),
            )
            .push(change_backup_dir_button.into_element())
            .align_items(Alignment::Center),
    )
    .width(Length::Fill)
    .height(Length::Units(36))
    .style(Bl3UiStyle);

    let mut change_saves_dir_button = Button::new(
        &mut settings_state.change_saves_dir_button_state,
        Text::new(change_folder_label)
            .font(font_for_text(change_folder_label, JETBRAINS_MONO_BOLD))
            .size(17),
    )
    .padding(10)
    .style(Bl3UiStyle);

    if !settings_state.choose_saves_dir_window_open {
        change_saves_dir_button = change_saves_dir_button.on_press(
            InteractionMessage::SettingsInteraction(SettingsInteractionMessage::ChangeSavesDir),
        );
    }

    let saves_dir = Container::new(
        Row::new()
            .push(
                LabelledElement::create(
                    tr("Saves folder", "存档目录"),
                    Length::Units(140),
                    TextInput::new(
                        &mut settings_state.saves_dir_input_state,
                        tr("Choose a saves folder first...", "请先选择存档文件夹..."),
                        &settings_state.saves_dir_input,
                        |_| InteractionMessage::Ignore,
                    )
                    .font(font_for_text(
                        tr("Choose a saves folder first...", "请先选择存档文件夹..."),
                        JETBRAINS_MONO,
                    ))
                    .padding(10)
                    .size(17)
                    .style(Bl3UiStyle)
                    .into_element(),
                )
                .spacing(15)
                .width(Length::FillPortion(9))
                .align_items(Alignment::Center),
            )
            .push(
                Button::new(
                    &mut settings_state.open_saves_dir_button_state,
                    Text::new(open_folder_label)
                        .font(font_for_text(open_folder_label, JETBRAINS_MONO_BOLD))
                        .size(17),
                )
                .on_press(InteractionMessage::SettingsInteraction(
                    SettingsInteractionMessage::OpenSavesDir,
                ))
                .padding(10)
                .style(Bl3UiStyle)
                .into_element(),
            )
            .push(change_saves_dir_button.into_element())
            .align_items(Alignment::Center),
    )
    .width(Length::Fill)
    .height(Length::Units(36))
    .style(Bl3UiStyle);

    let ui_scale = Container::new(
        LabelledElement::create(
            tr("UI Scale", "界面缩放"),
            Length::Units(140),
            Row::new()
                .push(
                    Button::new(
                        &mut settings_state.decrease_ui_scale_button_state,
                        Text::new("  -  ").font(JETBRAINS_MONO_BOLD).size(17),
                    )
                    .on_press(InteractionMessage::SettingsInteraction(
                        SettingsInteractionMessage::DecreaseUIScale,
                    ))
                    .padding(10)
                    .style(Bl3UiStyle)
                    .into_element(),
                )
                .push(
                    Text::new(format!("{:.2}", settings_state.ui_scale_factor))
                        .color(Color::from_rgb8(220, 220, 220))
                        .font(JETBRAINS_MONO_BOLD)
                        .size(17),
                )
                .push(
                    Button::new(
                        &mut settings_state.increase_ui_scale_button_state,
                        Text::new("  +  ").font(JETBRAINS_MONO_BOLD).size(17),
                    )
                    .on_press(InteractionMessage::SettingsInteraction(
                        SettingsInteractionMessage::IncreaseUIScale,
                    ))
                    .padding(10)
                    .style(Bl3UiStyle)
                    .into_element(),
                )
                .spacing(20)
                .align_items(Alignment::Center),
        )
        .spacing(15)
        .width(Length::Fill)
        .align_items(Alignment::Center),
    )
    .style(Bl3UiStyle);

    let current_language = language();
    let active_color = Color::from_rgb8(242, 203, 5);
    let inactive_color = Color::from_rgb8(220, 220, 220);

    let language_row = Container::new(
        LabelledElement::create(
            tr("Language", "界面语言"),
            Length::Units(140),
            Row::new()
                .push(
                    Button::new(
                        &mut settings_state.language_chinese_button_state,
                        Text::new("简体中文")
                            .font(CJK_FONT)
                            .size(17)
                            .color(if current_language == Language::Chinese {
                                active_color
                            } else {
                                inactive_color
                            }),
                    )
                    .on_press(InteractionMessage::SettingsInteraction(
                        SettingsInteractionMessage::SetLanguage(Language::Chinese),
                    ))
                    .padding(10)
                    .style(Bl3UiStyle)
                    .into_element(),
                )
                .push(
                    Button::new(
                        &mut settings_state.language_english_button_state,
                        Text::new("English")
                            .font(JETBRAINS_MONO_BOLD)
                            .size(17)
                            .color(if current_language == Language::English {
                                active_color
                            } else {
                                inactive_color
                            }),
                    )
                    .on_press(InteractionMessage::SettingsInteraction(
                        SettingsInteractionMessage::SetLanguage(Language::English),
                    ))
                    .padding(10)
                    .style(Bl3UiStyle)
                    .into_element(),
                )
                .push(
                    Text::new(tr(
                        "Applies immediately and is saved to config.toml",
                        "立即生效，并保存到 config.toml",
                    ))
                    .font(font_for_text(
                        tr(
                            "Applies immediately and is saved to config.toml",
                            "立即生效，并保存到 config.toml",
                        ),
                        JETBRAINS_MONO,
                    ))
                    .size(15)
                    .color(Color::from_rgb8(180, 180, 180)),
                )
                .spacing(15)
                .align_items(Alignment::Center),
        )
        .spacing(15)
        .width(Length::Fill)
        .align_items(Alignment::Center),
    )
    .style(Bl3UiStyle);

    let all_contents = Column::new()
        .push(language_row)
        .push(config_dir)
        .push(backup_dir)
        .push(saves_dir)
        .push(ui_scale)
        .spacing(20);

    Container::new(all_contents).padding(30)
}
