#![no_std]
extern crate alloc;

use alloc::vec::Vec;
use core::cmp::PartialEq;
use items::{DrawableHighlighted, MenuItem, MenuItemData, SelectedData};

pub mod items;

use embedded_graphics::geometry::AnchorY;
use embedded_graphics::mono_font::MonoTextStyle;
use embedded_graphics::prelude::*;
use embedded_graphics::text::renderer::TextRenderer;
use embedded_graphics::text::{Baseline, Text};
use embedded_layout::View;
use items::action::ActionItem;
use items::back_item::BackItem;
use items::checkbox::CheckboxItem;
use items::exit_item::ExitItem;
use items::multi_option::MultiOptionItem;
use items::section::SectionItem;
use items::submenu::SubmenuItem;
use items::MenuItems;
use trees::{Node, Tree};

pub struct Menu<'a, C, T>
where
    C: PixelColor,
    T: Clone + Copy + Sized,
{
    menu_tree_root: Tree<MenuItems<'a, C, T>>,
    menu_style: MenuStyle<'a, C>,
    menu_state: MenuState,
    /// Child index at each level, from the root to the open submenu. Empty when the root is open.
    /// Items are only ever added at the end of a menu, so the path stays valid.
    active_submenu_path: Vec<usize>,
}

impl<'a, C, T> Menu<'a, C, T>
where
    C: PixelColor,
    T: Clone + Copy + Sized,
{
    pub fn new(label: &'static str, root_id: T, menu_style: MenuStyle<'a, C>) -> Self {
        let tree_root = Tree::new(MenuItems::Submenu(SubmenuItem::new(
            label, root_id, menu_style,
        )));
        Self {
            menu_tree_root: tree_root,
            menu_style,
            menu_state: MenuState::new(),
            active_submenu_path: Vec::new(),
        }
    }

    /// Add menu item to the menu structure that will be drawn
    pub fn add_item(&mut self, item: MenuItems<'a, C, T>) {
        self.menu_tree_root.push_back(Tree::new(item));
        self.update_menu_state();
    }

    /// Add checkbox as next item in the menu
    pub fn add_checkbox(&mut self, label: &'static str, id: T, initial_state: bool) {
        self.add_item(MenuItems::Checkbox(CheckboxItem::new(
            label,
            id,
            self.menu_style,
            initial_state,
        )));
    }

    /// Add multi-option selector as next item in the menu
    pub fn add_selector(
        &mut self,
        label: &'static str,
        id: T,
        options: &'a [&'static str],
        initial_option: Option<usize>,
    ) {
        self.add_item(MenuItems::Selector(MultiOptionItem::new(
            label,
            id,
            self.menu_style,
            options,
            initial_option.unwrap_or(0),
        )));
    }

    /// Add section (non-selectable item) as next item in the menu
    pub fn add_section(&mut self, label: &'static str, id: T) {
        self.add_item(MenuItems::Section(SectionItem::new(
            label,
            id,
            self.menu_style,
        )));
    }

    /// Add a sub-menu to the menu structure that will be drawn
    pub fn add_submenu(&mut self, submenu: Menu<'a, C, T>) {
        self.menu_tree_root.push_back(submenu.into());
        self.update_menu_state();
    }

    /// Add back item to the menu
    pub fn add_back(&mut self, label: &'static str, id: T) {
        self.add_item(MenuItems::Back(BackItem::new(label, id, self.menu_style)));
    }

    /// Add action item to the menu
    pub fn add_action(&mut self, label: &'static str, id: T) {
        self.add_item(MenuItems::Action(ActionItem::new(
            label,
            id,
            self.menu_style,
        )));
    }

    pub fn add_exit(&mut self, label: &'static str, id: T) {
        self.add_item(MenuItems::Exit(ExitItem::new(label, id, self.menu_style)));
    }

    pub fn navigate_down(&mut self) {
        self.navigate(MenuState::move_down);
    }

    pub fn navigate_up(&mut self) {
        self.navigate(MenuState::move_up);
    }

    /// Move the highlight until it is not on a section. Stops after one full pass, which leaves it
    /// where it started, because the menu may hold only sections.
    fn navigate(&mut self, step: fn(&mut MenuState)) {
        for _ in 0..self.menu_state.item_count() {
            step(&mut self.menu_state);
            if !self.is_section_highlighted() {
                break;
            }
        }
    }

    fn is_section_highlighted(&self) -> bool {
        self.get_active_submenu()
            .iter()
            .nth(self.menu_state.highlighted_item())
            .is_some_and(|item| matches!(item.data(), MenuItems::Section(_)))
    }

    fn get_active_submenu(&self) -> &Node<MenuItems<'a, C, T>> {
        self.active_submenu_path
            .iter()
            .fold(self.menu_tree_root.root(), |menu, &index| {
                menu.iter()
                    .nth(index)
                    .expect("menu items are never removed")
            })
    }

    fn get_mut_highlighted_item(&mut self) -> Option<&mut MenuItems<'a, C, T>> {
        let highlighted_item = self.menu_state.highlighted_item();
        let mut node = self.menu_tree_root.root_mut();
        for &index in self.active_submenu_path.iter().chain([&highlighted_item]) {
            // SAFETY: the node is only used to reach its children, and is not moved.
            let menu = unsafe { node.get_unchecked_mut() };
            node = menu.iter_mut().nth(index)?;
        }
        // SAFETY: only the item's data is exposed. The node, which others point to, is not moved,
        // and nothing relies on the data being pinned.
        Some(unsafe { node.get_unchecked_mut() }.data_mut())
    }

    fn navigate_to_selected_submenu(&mut self) {
        self.active_submenu_path
            .push(self.menu_state.highlighted_item());
        self.reset_menu_state();
    }

    /// Open the menu one level up, with the submenu that was open highlighted. If the root is
    /// already open, stay there and highlight its first selectable item.
    fn navigate_to_parent(&mut self) {
        let submenu_index = self.active_submenu_path.pop();
        self.reset_menu_state();
        if let Some(index) = submenu_index {
            self.menu_state.highlighted_item = index;
        }
    }

    /// Highlight the first selectable item of the open menu
    fn reset_menu_state(&mut self) {
        self.menu_state = MenuState::new();
        self.update_menu_state();
    }

    /// Count the items of the open menu, which may not be the menu that items are added to. If a
    /// section is highlighted, move to the first selectable item, if there is one.
    fn update_menu_state(&mut self) {
        let item_count = self.get_active_submenu().iter().count();
        self.menu_state.update_item_count(item_count);
        if self.is_section_highlighted() {
            let first_selectable_item = self
                .get_active_submenu()
                .iter()
                .position(|item| !matches!(item.data(), MenuItems::Section(_)));
            if let Some(index) = first_selectable_item {
                self.menu_state.highlighted_item = index;
            }
        }
    }

    /// Close any open submenu and highlight the first selectable item of the root menu.
    ///
    /// Selecting an exit item does not do this, so call it when reopening the menu after
    /// [`SelectedData::Exit`], for example. The items, and the values of checkboxes and selectors,
    /// are not changed.
    pub fn reset(&mut self) {
        self.active_submenu_path.clear();
        self.reset_menu_state();
    }

    pub fn select_item(&mut self) -> Option<SelectedData<T>> {
        let selection_result = self.get_mut_highlighted_item()?.selected();

        match selection_result {
            SelectedData::Submenu { id: _ } => self.navigate_to_selected_submenu(),
            SelectedData::Back { id: _ } => self.navigate_to_parent(),
            _ => {}
        }
        Some(selection_result)
    }

    /// Index of the item to draw in the first row. The highlighted item goes in the second row,
    /// except near the start and end of the menu, where the display is kept full.
    fn first_item_to_draw(
        menu_tree: &Node<MenuItems<'_, C, T>>,
        highlighted_item: usize,
        available_height: u32,
    ) -> usize {
        let item_heights = || menu_tree.iter().map(|item| item.data().size().height);

        // Skip items until the rest fit, or the highlighted item is in the second row
        let mut first_item = 0;
        let mut height_to_end: u32 = item_heights().sum();
        for height in item_heights().take(highlighted_item.saturating_sub(1)) {
            if height_to_end <= available_height {
                break;
            }
            height_to_end -= height;
            first_item += 1;
        }

        // The highlighted item goes in the first row if there is no room for it in the second
        let highlighted_height = item_heights().nth(highlighted_item).unwrap_or(0);
        let height_before: u32 = item_heights().take(highlighted_item).skip(first_item).sum();
        if highlighted_height <= available_height
            && height_before + highlighted_height > available_height
        {
            first_item = highlighted_item;
        }

        first_item
    }

    fn draw_menu<D>(
        &self,
        display: &mut D,
        menu_tree: &Node<MenuItems<'_, C, T>>,
    ) -> Result<(), D::Error>
    where
        D: DrawTarget<Color = C>,
    {
        let display_area = display.bounding_box();
        display.clear(self.menu_style.menu_background_color)?;
        // The display may be part of a larger one, which would not cut off text that does not fit
        let mut display = display.clipped(&display_area);
        let header = menu_tree.data();
        let header_height = self.menu_style.heading_character_style.line_height();
        Text::with_baseline(
            header.label(),
            Point::zero(),
            self.menu_style.heading_character_style,
            Baseline::Top,
        )
        .draw(&mut display)?;

        // No room is left for items if the display is shorter than the heading
        let mut remaining_item_area = display_area.resized_height(
            display_area.size().height.saturating_sub(header_height),
            AnchorY::Bottom,
        );

        let highlighted_item = self.menu_state.highlighted_item();
        let skip_count = Self::first_item_to_draw(
            menu_tree,
            highlighted_item,
            remaining_item_area.size().height,
        );

        let menu_iter = menu_tree.iter().skip(skip_count);

        for (id, menu_item) in menu_iter.enumerate() {
            let item_height = menu_item.data().size().height;
            if item_height > remaining_item_area.size().height {
                break;
            }

            let mut item_display = display.cropped(&remaining_item_area);
            // A section is only highlighted in a menu of nothing but sections. Draw it as normal.
            if id + skip_count == highlighted_item && !self.is_section_highlighted() {
                menu_item.data().draw_highlighted(&mut item_display)?;
            } else {
                menu_item.data().draw(&mut item_display)?;
            }

            remaining_item_area = remaining_item_area.resized_height(
                remaining_item_area.size().height - item_height,
                AnchorY::Bottom,
            );
        }

        Ok(())
    }
}

impl<C, T> Drawable for Menu<'_, C, T>
where
    C: PixelColor,
    T: Copy + Clone + Sized,
{
    type Color = C;
    type Output = ();

    fn draw<D>(&self, display: &mut D) -> Result<Self::Output, D::Error>
    where
        D: DrawTarget<Color = Self::Color>,
    {
        let active_tree = self.get_active_submenu();
        self.draw_menu(display, active_tree)?;

        Ok(())
    }
}

impl<'a, C, T> From<Menu<'a, C, T>> for Tree<MenuItems<'a, C, T>>
where
    C: PixelColor,
    T: Copy + Clone + Sized,
{
    fn from(menu: Menu<'a, C, T>) -> Tree<MenuItems<'a, C, T>> {
        menu.menu_tree_root
    }
}

#[derive(Debug, PartialEq, Clone, Copy)]
pub struct MenuStyle<'a, C> {
    pub(crate) menu_background_color: C,
    pub(crate) heading_character_style: MonoTextStyle<'a, C>,
    pub(crate) item_character_style: MonoTextStyle<'a, C>,
    pub(crate) indicator_fill_color: C,
    pub(crate) highlight_item_color: C,
    pub(crate) highlight_text_style: MonoTextStyle<'a, C>,
    pub(crate) highlight_indicator_fill_color: C,
}

impl<'a, C> MenuStyle<'a, C>
where
    C: PixelColor,
{
    pub fn new(
        menu_background_color: C,
        heading_character_style: MonoTextStyle<'a, C>,
        item_character_style: MonoTextStyle<'a, C>,
        indicator_fill_color: C,
        highlight_item_color: C,
        highlight_text_style: MonoTextStyle<'a, C>,
        highlight_indicator_fill_color: C,
    ) -> Self {
        Self {
            menu_background_color,
            heading_character_style,
            item_character_style,
            indicator_fill_color,
            highlight_item_color,
            highlight_text_style,
            highlight_indicator_fill_color,
        }
    }
}

struct MenuState {
    highlighted_item: usize,
    item_count: usize,
}

impl MenuState {
    pub fn new() -> Self {
        Self {
            highlighted_item: 0,
            item_count: 0,
        }
    }
    pub fn update_item_count(&mut self, item_count: usize) {
        self.item_count = item_count;
    }
    pub fn move_down(&mut self) {
        self.highlighted_item += 1;
        if self.highlighted_item >= self.item_count {
            self.highlighted_item = 0;
        }
    }

    pub fn move_up(&mut self) {
        if self.highlighted_item == 0 {
            // An empty menu has no last item, so stay at 0
            self.highlighted_item = self.item_count.saturating_sub(1);
        } else {
            self.highlighted_item -= 1;
        }
    }

    pub fn highlighted_item(&self) -> usize {
        self.highlighted_item
    }

    pub fn item_count(&self) -> usize {
        self.item_count
    }
}
