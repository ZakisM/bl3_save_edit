use iced::{
    button, searchable_pick_list, scrollable, text_input, tooltip, Alignment, Color, Column,
    Container, Length, Row, Scrollable, SearchablePickList, Text, TextInput, Tooltip,
};
use rayon::iter::{IntoParallelRefIterator, ParallelIterator};

use bl3_save_edit_core::bl3_item::{BalancePart, Bl3Item, InvDataPart, ManufacturerPart};
use bl3_save_edit_core::bl3_save::character_data::MAX_CHARACTER_LEVEL;
use bl3_save_edit_core::resources::{
    localized_balance_name, localized_generic_balance_name, localized_item_for,
    INVENTORY_BALANCE_PARTS, INVENTORY_INV_DATA_PARTS,
    INVENTORY_MANUFACTURER_PARTS, INVENTORY_PARTS_ALL_CATEGORIZED,
    INVENTORY_SERIAL_DB_PARTS_CATEGORIZED,
};

use crate::bl3_ui::{Bl3Message, InteractionMessage};
use crate::bl3_ui_style::{Bl3UiStyle, Bl3UiTooltipStyle};
use crate::i18n::{is_chinese, tr};
use crate::resources::fonts::{CJK_FONT, JETBRAINS_MONO};
use crate::views::item_editor::parts::available_parts::AvailableParts;
use crate::views::item_editor::parts::current_parts::CurrentParts;
use crate::views::item_editor::ItemEditorInteractionMessage;
use crate::views::{InteractionExt, NO_SEARCH_RESULTS_FOUND_MESSAGE};
use crate::widgets::labelled_element::LabelledElement;
use crate::widgets::number_input::NumberInput;

#[derive(Debug, Default)]
pub struct Editor {
    pub item_level_input: i32,
    pub item_level_input_state: text_input::State,
    pub sync_item_level_char_level_button: button::State,
    pub serial_input: String,
    pub serial_input_state: text_input::State,
    pub delete_item_button_state: button::State,
    pub duplicate_item_button_state: button::State,
    pub balance_input_state: searchable_pick_list::State<BalancePart>,
    pub balance_search_input: String,
    pub balance_parts_list: Vec<BalancePart>,
    pub balance_input_selected: BalancePart,
    pub inv_data_input_state: searchable_pick_list::State<InvDataPart>,
    pub inv_data_search_input: String,
    pub inv_data_parts_list: Vec<InvDataPart>,
    pub inv_data_input_selected: InvDataPart,
    pub manufacturer_search_input: String,
    pub manufacturer_parts_list: Vec<ManufacturerPart>,
    pub manufacturer_input_state: searchable_pick_list::State<ManufacturerPart>,
    pub manufacturer_input_selected: ManufacturerPart,
    pub available_parts: AvailableParts,
    pub current_parts: CurrentParts,
    pub localization_scroll_state: scrollable::State,
}

impl Editor {
    pub fn view<F>(&mut self, item: &Bl3Item, interaction_message: F) -> Container<Bl3Message>
    where
        F: Fn(ItemEditorInteractionMessage) -> InteractionMessage + 'static + Copy,
    {
        let pick_list_font = if is_chinese() {
            CJK_FONT
        } else {
            JETBRAINS_MONO
        };

        let level_tooltip = if is_chinese() {
            format!("等级必须在 1 到 {} 之间", MAX_CHARACTER_LEVEL)
        } else {
            format!("Level must be between 1 and {}", MAX_CHARACTER_LEVEL)
        };

        let inventory_serial_db_parts_categorized = &*INVENTORY_SERIAL_DB_PARTS_CATEGORIZED;
        let inventory_parts_all_categorized = &INVENTORY_PARTS_ALL_CATEGORIZED;

        let anointments_list = inventory_serial_db_parts_categorized
            .get("InventoryGenericPartData")
            .expect("Missing generic part data.");

        let specific_parts_list = item
            .balance_part()
            .short_ident
            .as_ref()
            .and_then(|i| inventory_parts_all_categorized.get(i))
            .map(|i| &i.inventory_categorized_parts);

        let all_parts_list = item
            .item_parts
            .as_ref()
            .map(|ip| ip.part_inv_key.as_str())
            .and_then(|p| inventory_serial_db_parts_categorized.get(p));

        let item_level_editor = Row::new()
            .push(
                LabelledElement::create(
                    tr("Level", "等级"),
                    Length::Units(60),
                    Tooltip::new(
                        NumberInput::new(
                            &mut self.item_level_input_state,
                            self.item_level_input,
                            1,
                            Some(MAX_CHARACTER_LEVEL as i32),
                            move |v| {
                                interaction_message(ItemEditorInteractionMessage::ItemLevel(v))
                            },
                        )
                        .0
                        .font(JETBRAINS_MONO)
                        .padding(10)
                        .size(17)
                        .style(Bl3UiStyle)
                        .into_element(),
                        level_tooltip,
                        tooltip::Position::Top,
                    )
                    .gap(10)
                    .padding(10)
                    .font(pick_list_font)
                    .size(17)
                    .style(Bl3UiTooltipStyle),
                )
                .spacing(15)
                .width(Length::FillPortion(9))
                .align_items(Alignment::Center),
            )
            .align_items(Alignment::Center);

        let level_serial_delete_row = Row::new()
            .push(
                Container::new(item_level_editor)
                    .width(Length::Fill)
                    .height(Length::Units(36))
                    .style(Bl3UiStyle),
            )
            .push(
                Container::new(
                    LabelledElement::create(
                        tr("Serial", "序列码"),
                        Length::Units(85),
                        TextInput::new(
                            &mut self.serial_input_state,
                            "BL3(AwAAAABmboC7I9xAEzwShMJVX8nPYwsAAA==)",
                            &self.serial_input,
                            |_| InteractionMessage::Ignore,
                        )
                        .font(JETBRAINS_MONO)
                        .padding(10)
                        .size(17)
                        .style(Bl3UiStyle)
                        .select_all_on_click(true)
                        .into_element(),
                    )
                    .align_items(Alignment::Center),
                )
                .width(Length::Fill)
                .height(Length::Units(36))
                .style(Bl3UiStyle),
            )
            .spacing(20);

        // Balance search
        let balance_search_query = self.balance_search_input.trim();

        if !balance_search_query.is_empty() {
            let filtered_results = INVENTORY_BALANCE_PARTS
                .par_iter()
                .filter(|i| {
                    i.ident.to_lowercase().contains(balance_search_query)
                        || i.name
                            .as_ref()
                            .map(|n| n.to_lowercase().contains(balance_search_query))
                            .unwrap_or(false)
                        || i.short_ident
                            .as_ref()
                            .and_then(|short_ident| localized_balance_name(short_ident))
                            .map(|zh_name| zh_name.to_lowercase().contains(balance_search_query))
                            .unwrap_or(false)
                        || i.name
                            .as_ref()
                            .and_then(|n| localized_generic_balance_name(n))
                            .map(|zh_name| zh_name.to_lowercase().contains(balance_search_query))
                            .unwrap_or(false)
                })
                .cloned()
                .collect::<Vec<_>>();

            if !filtered_results.is_empty() {
                self.balance_parts_list = filtered_results;
            } else {
                self.balance_parts_list.clear();
            }
        } else {
            self.balance_parts_list = INVENTORY_BALANCE_PARTS.to_vec();
        }

        // Inventory Data search
        let inv_data_search_query = &self.inv_data_search_input.trim();

        if !inv_data_search_query.is_empty() {
            let filtered_results = INVENTORY_INV_DATA_PARTS
                .par_iter()
                .filter(|i| i.ident.to_lowercase().contains(inv_data_search_query))
                .cloned()
                .collect::<Vec<_>>();

            if !filtered_results.is_empty() {
                self.inv_data_parts_list = filtered_results;
            } else {
                self.inv_data_parts_list.clear();
            }
        } else {
            self.inv_data_parts_list = INVENTORY_INV_DATA_PARTS.to_vec();
        }

        // Manufacturer search
        let manufacturer_search_query = &self.manufacturer_search_input.trim();

        if !manufacturer_search_query.is_empty() {
            let filtered_results = INVENTORY_MANUFACTURER_PARTS
                .par_iter()
                .filter(|i| i.ident.to_lowercase().contains(manufacturer_search_query))
                .cloned()
                .collect::<Vec<_>>();

            if !filtered_results.is_empty() {
                self.manufacturer_parts_list = filtered_results;
            } else {
                self.manufacturer_parts_list.clear();
            }
        } else {
            self.manufacturer_parts_list = INVENTORY_MANUFACTURER_PARTS.to_vec();
        }

        let balance_placeholder = if is_chinese() {
            format!("搜索 {} 个物品基础...", self.inv_data_parts_list.len())
        } else {
            format!(
                "Search {} Balance Parts...",
                self.inv_data_parts_list.len()
            )
        };
        let inv_data_placeholder = if is_chinese() {
            format!("搜索 {} 个物品类型...", self.inv_data_parts_list.len())
        } else {
            format!(
                "Search {} Inventory Data Parts...",
                self.inv_data_parts_list.len()
            )
        };
        let manufacturer_placeholder = if is_chinese() {
            format!("搜索 {} 个厂商...", self.manufacturer_parts_list.len())
        } else {
            format!(
                "Search {} Manufacturer Parts...",
                self.manufacturer_parts_list.len()
            )
        };

        let item_editor_contents = Column::new()
            .push(level_serial_delete_row)
            .push(
                Container::new(
                    LabelledElement::create(
                        tr("Balance", "物品基础"),
                        Length::Units(130),
                        SearchablePickList::new(
                            &mut self.balance_input_state,
                            &balance_placeholder,
                            &self.balance_search_input,
                            Some(self.balance_input_selected.clone()),
                            &self.balance_parts_list[..],
                            move |s| {
                                interaction_message(
                                    ItemEditorInteractionMessage::BalanceSearchInputChanged(s),
                                )
                            },
                            move |s| {
                                interaction_message(
                                    ItemEditorInteractionMessage::BalanceInputSelected(s),
                                )
                            },
                        )
                        .options_empty_message(tr(NO_SEARCH_RESULTS_FOUND_MESSAGE, "未找到结果。").to_owned())
                        .font(pick_list_font)
                        .size(16)
                        .padding(10)
                        .style(Bl3UiStyle)
                        .width(Length::Fill)
                        .into_element(),
                    )
                    .spacing(15)
                    .width(Length::Fill)
                    .align_items(Alignment::Center),
                )
                .style(Bl3UiStyle),
            )
            .push(
                Container::new(
                    LabelledElement::create(
                        tr("Inventory Data", "物品类型"),
                        Length::Units(130),
                        SearchablePickList::new(
                            &mut self.inv_data_input_state,
                            &inv_data_placeholder,
                            &self.inv_data_search_input,
                            Some(self.inv_data_input_selected.clone()),
                            &self.inv_data_parts_list[..],
                            move |s| {
                                interaction_message(
                                    ItemEditorInteractionMessage::InvDataSearchInputChanged(s),
                                )
                            },
                            move |s| {
                                interaction_message(
                                    ItemEditorInteractionMessage::InvDataInputSelected(s),
                                )
                            },
                        )
                        .options_empty_message(tr(NO_SEARCH_RESULTS_FOUND_MESSAGE, "未找到结果。").to_owned())
                        .font(pick_list_font)
                        .size(16)
                        .padding(10)
                        .style(Bl3UiStyle)
                        .width(Length::Fill)
                        .into_element(),
                    )
                    .spacing(15)
                    .width(Length::FillPortion(9))
                    .align_items(Alignment::Center),
                )
                .style(Bl3UiStyle),
            )
            .push(
                Container::new(
                    LabelledElement::create(
                        tr("Manufacturer", "厂商"),
                        Length::Units(130),
                        SearchablePickList::new(
                            &mut self.manufacturer_input_state,
                            &manufacturer_placeholder,
                            &self.manufacturer_search_input,
                            Some(self.manufacturer_input_selected.clone()),
                            &self.manufacturer_parts_list,
                            move |s| {
                                interaction_message(
                                    ItemEditorInteractionMessage::ManufacturerSearchInputChanged(s),
                                )
                            },
                            move |s| {
                                interaction_message(
                                    ItemEditorInteractionMessage::ManufacturerInputSelected(s),
                                )
                            },
                        )
                        .options_empty_message(tr(NO_SEARCH_RESULTS_FOUND_MESSAGE, "未找到结果。").to_owned())
                        .font(pick_list_font)
                        .size(16)
                        .padding(10)
                        .style(Bl3UiStyle)
                        .width(Length::Fill)
                        .into_element(),
                    )
                    .spacing(15)
                    .width(Length::FillPortion(9))
                    .align_items(Alignment::Center),
                )
                .style(Bl3UiStyle),
            )
            .spacing(20);

        let available_parts_contents = self.available_parts.view(
            item,
            anointments_list,
            specific_parts_list,
            all_parts_list,
            interaction_message,
        );

        let current_parts_contents = self.current_parts.view(
            item,
            anointments_list,
            specific_parts_list,
            all_parts_list,
            interaction_message,
        );

        let parts_editor_contents = Container::new(
            Row::new()
                .push(available_parts_contents)
                .push(current_parts_contents)
                .spacing(20),
        )
        .width(Length::Fill)
        .height(Length::Fill);

        let localized_info_panel = localized_item_for(item).map(|localized| {
            let mut info_column = Column::new().spacing(4).width(Length::Fill);

            let title = if localized.zh_name.trim().is_empty() {
                localized.en_name.trim().to_owned()
            } else {
                format!(
                    "{}  ({})",
                    localized.zh_name.trim(),
                    localized.en_name.trim()
                )
            };

            info_column = info_column.push(
                Text::new(format!("物品资料：{}", title))
                    .font(CJK_FONT)
                    .size(17)
                    .color(Color::from_rgb8(242, 203, 5)),
            );

            for (label, value) in [
                ("红字", localized.red_text.trim()),
                ("效果", localized.effect.trim()),
                ("掉落", localized.drops.trim()),
                ("技能", localized.skills.trim()),
                ("备注", localized.notes.trim()),
            ] {
                if !value.is_empty() {
                    info_column = info_column.push(
                        Text::new(format!("{}：{}", label, value))
                            .font(CJK_FONT)
                            .size(15)
                            .width(Length::Fill)
                            .color(Color::from_rgb8(220, 220, 220)),
                    );
                }
            }

            Container::new(
                Scrollable::new(&mut self.localization_scroll_state)
                    .push(info_column)
                    .height(Length::Units(130)),
            )
            .width(Length::Fill)
            .padding(6)
            .style(Bl3UiStyle)
        });

        let mut item_editor_contents = item_editor_contents;

        if let Some(localized_info_panel) = localized_info_panel {
            item_editor_contents = item_editor_contents.push(localized_info_panel);
        }

        let item_editor_contents = item_editor_contents.push(parts_editor_contents);

        Container::new(item_editor_contents)
    }
}
