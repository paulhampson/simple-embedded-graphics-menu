//! Issue 3: in a menu that starts with section headings, the first selectable item is highlighted
//! and works straight away

mod common;

use common::{
    assert_screen, menu, render_sized, Row, TestMenu, HEADING_HEIGHT, ITEM_HEIGHT, WIDTH,
};
use embedded_graphics::pixelcolor::BinaryColor;
use embedded_graphics::prelude::Size;
use simple_embedded_graphics_menu::items::SelectedData;

const SUBMENU: u32 = 10;
const BACK: u32 = 11;
/// ID of the first item. Each later position has the next ID.
const FIRST_ID: u32 = 100;

#[derive(Clone, Copy, Debug, PartialEq)]
enum Kind {
    Section,
    Action,
}
use Kind::{Action, Section};

fn add(m: &mut TestMenu, kind: Kind, index: usize) {
    let id = FIRST_ID + index as u32;
    match kind {
        Section => m.add_section("section", id),
        Action => m.add_action("action", id),
    }
}

/// What selecting the item at `index` should return
fn data(kind: Kind, index: usize) -> Option<SelectedData<u32>> {
    let id = FIRST_ID + index as u32;
    Some(match kind {
        Section => SelectedData::Section { id },
        Action => SelectedData::Action { id },
    })
}

fn menu_of(label: &'static str, id: u32, kinds: &[Kind]) -> TestMenu {
    let mut m = menu(label, id);
    for (index, &kind) in kinds.iter().enumerate() {
        add(&mut m, kind, index);
    }
    m
}

#[track_caller]
fn assert_opens_submenu(m: &mut TestMenu) {
    assert_eq!(m.select_item(), Some(SelectedData::Submenu { id: SUBMENU }));
}

/// The same items in a root menu, and in an open submenu
fn root_and_submenu(kinds: &[Kind]) -> [(&'static str, TestMenu); 2] {
    let mut parent = menu("Root", 0);
    parent.add_submenu(menu_of("Sub", SUBMENU, kinds));
    assert_opens_submenu(&mut parent);
    [("Root", menu_of("Root", 0, kinds)), ("Sub", parent)]
}

/// `count` section headings, then three actions
fn after_headings(count: usize) -> Vec<Kind> {
    let mut kinds = vec![Section; count];
    kinds.extend([Action; 3]);
    kinds
}

/// Every menu of `len` headings and actions
fn all_menus(len: usize) -> impl Iterator<Item = Vec<Kind>> {
    (0..1 << len).map(move |bits: u32| {
        (0..len)
            .map(|index| {
                if bits >> index & 1 == 0 {
                    Section
                } else {
                    Action
                }
            })
            .collect()
    })
}

/// Index of the item drawn as highlighted, on a display tall enough for `count` items.
/// The top right pixel of a row is always background.
#[track_caller]
fn drawn_highlight(m: &TestMenu, count: usize) -> Option<usize> {
    let height = HEADING_HEIGHT + count as u32 * ITEM_HEIGHT;
    let screen = render_sized(m, Size::new(WIDTH, height));
    let mut highlighted = (0..count).filter(|&row| {
        screen.pixel(WIDTH - 1, HEADING_HEIGHT + row as u32 * ITEM_HEIGHT) == BinaryColor::On
    });
    let first = highlighted.next();
    assert_eq!(highlighted.next(), None, "two rows are highlighted");
    first
}

/// Check that item `index` is both drawn as highlighted and returned by select. A menu of only
/// headings has no highlight, and select returns its first heading.
#[track_caller]
fn assert_highlighted(m: &mut TestMenu, kinds: &[Kind], index: Option<usize>, context: &str) {
    assert_eq!(
        drawn_highlight(m, kinds.len()),
        index,
        "drawn: {context} {kinds:?}"
    );
    let index = index.unwrap_or(0);
    let expected = kinds.get(index).and_then(|&kind| data(kind, index));
    assert_eq!(m.select_item(), expected, "select: {context} {kinds:?}");
}

#[test]
fn first_selectable_item_can_be_selected_straight_away() {
    for count in [1, 2, 4] {
        let kinds = after_headings(count);
        for (place, mut m) in root_and_submenu(&kinds) {
            assert_eq!(
                m.select_item(),
                data(Action, count),
                "{place}, {count} headings"
            );
        }
    }
}

#[test]
fn first_navigate_down_moves_to_the_second_selectable_item() {
    for count in [1, 2, 4] {
        let kinds = after_headings(count);
        for (place, mut m) in root_and_submenu(&kinds) {
            assert_eq!(drawn_highlight(&m, kinds.len()), Some(count));
            m.navigate_down();
            assert_highlighted(&mut m, &kinds, Some(count + 1), place);
        }
    }
}

#[test]
fn navigate_up_from_the_first_selectable_item_wraps_to_the_last() {
    for count in [1, 2, 4] {
        let kinds = after_headings(count);
        for (place, mut m) in root_and_submenu(&kinds) {
            m.navigate_up();
            assert_highlighted(&mut m, &kinds, Some(count + 2), place);
            m.navigate_down();
            assert_highlighted(&mut m, &kinds, Some(count), place);
        }
    }
}

#[test]
fn headings_above_the_first_selectable_item_are_visible() {
    for (label, m) in root_and_submenu(&after_headings(2)) {
        let rows = [
            Row::Section("section"),
            Row::Section("section"),
            Row::Arrow("action"),
            Row::Arrow("action"),
            Row::Arrow("action"),
        ];
        // The highlighted item is in the third row because the whole menu fits
        assert_screen(&m, label, &rows, Some(2));
    }
}

#[test]
fn first_selectable_item_is_visible_after_more_headings_than_fit() {
    let mut kinds = vec![Section; 7];
    kinds.extend([Action; 6]);
    for (label, mut m) in root_and_submenu(&kinds) {
        let mut rows = [Row::Arrow("action"); 5];
        rows[0] = Row::Section("section");
        assert_screen(&m, label, &rows, Some(1));
        assert_eq!(m.select_item(), data(Action, 7));
        m.navigate_down();
        rows[0] = Row::Arrow("action");
        assert_screen(&m, label, &rows, Some(1));
        assert_eq!(m.select_item(), data(Action, 8));
    }
}

/// There is no separate build step, so the menu must work after each item is added
#[test]
fn the_highlight_is_right_after_each_item_is_added() {
    for kinds in all_menus(6) {
        let mut m = menu("Root", 0);
        assert_eq!(m.select_item(), None);
        for (index, &kind) in kinds.iter().enumerate() {
            add(&mut m, kind, index);
            let added = &kinds[..=index];
            let first = added.iter().position(|&kind| kind == Action);
            assert_highlighted(&mut m, added, first, "after add");
        }
    }
}

#[test]
fn navigating_while_there_are_only_headings_does_not_stop_a_later_item_being_highlighted() {
    for navigate in [TestMenu::navigate_down, TestMenu::navigate_up] {
        let kinds = [Section, Section, Action];
        let mut m = menu_of("Root", 0, &kinds[..2]);
        navigate(&mut m);
        add(&mut m, Action, 2);
        assert_highlighted(&mut m, &kinds, Some(2), "after add");
    }
}

#[test]
fn adding_items_does_not_move_the_highlight_from_a_selectable_item() {
    let mut kinds = vec![Section, Action, Action];
    let mut m = menu_of("Root", 0, &kinds);
    m.navigate_down();
    for kind in [Section, Action, Section] {
        add(&mut m, kind, kinds.len());
        kinds.push(kind);
        assert_highlighted(&mut m, &kinds, Some(2), "after add");
    }
}

#[test]
fn adding_to_the_root_does_not_disturb_an_open_submenu() {
    let sub_kinds = [Section, Action, Action, Section];
    let mut sub = menu_of("Sub", SUBMENU, &sub_kinds);
    sub.add_back("Back", BACK);
    let mut m = menu("Root", 0);
    m.add_section("heading", 1);
    m.add_submenu(sub);
    assert_opens_submenu(&mut m);
    m.navigate_down();
    let sub_rows = [
        Row::Section("section"),
        Row::Arrow("action"),
        Row::Arrow("action"),
        Row::Section("section"),
        Row::Arrow("Back"),
    ];

    m.add_section("late heading", 2);
    assert_screen(&m, "Sub", &sub_rows, Some(2));
    m.add_action("late action", 3);
    assert_screen(&m, "Sub", &sub_rows, Some(2));
    assert_eq!(m.select_item(), data(Action, 2));

    m.navigate_down();
    assert_eq!(m.select_item(), Some(SelectedData::Back { id: BACK }));
    let root_rows = [
        Row::Section("heading"),
        Row::Arrow("Sub"),
        Row::Section("late heading"),
        Row::Arrow("late action"),
    ];
    assert_screen(&m, "Root", &root_rows, Some(1));
    m.navigate_down();
    assert_eq!(m.select_item(), Some(SelectedData::Action { id: 3 }));
}

#[test]
fn adding_to_the_root_does_not_disturb_an_open_submenu_of_only_headings() {
    let kinds = [Section; 2];
    let mut m = menu("Root", 0);
    m.add_submenu(menu_of("Sub", SUBMENU, &kinds));
    assert_opens_submenu(&mut m);
    m.add_action("late action", 3);
    assert_highlighted(&mut m, &kinds, None, "submenu");
}

#[test]
fn back_in_the_root_highlights_the_first_selectable_item() {
    let kinds = [Section, Section, Action, Action];
    let mut m = menu_of("Root", 0, &kinds);
    m.add_back("Back", BACK);
    m.navigate_up();
    assert_eq!(m.select_item(), Some(SelectedData::Back { id: BACK }));
    let rows = [
        Row::Section("section"),
        Row::Section("section"),
        Row::Arrow("action"),
        Row::Arrow("action"),
        Row::Arrow("Back"),
    ];
    assert_screen(&m, "Root", &rows, Some(2));
    assert_eq!(m.select_item(), data(Action, 2));
}

#[test]
fn a_submenu_opens_at_its_first_selectable_item_every_time() {
    let mut sub = menu("Sub", SUBMENU);
    sub.add_section("section", 1);
    sub.add_back("Back", BACK);
    sub.add_action("action", 2);
    let mut m = menu("Root", 0);
    m.add_section("heading", 3);
    m.add_section("heading", 3);
    m.add_submenu(sub);
    m.add_action("last", 4);

    for _ in 0..2 {
        assert_opens_submenu(&mut m);
        assert_eq!(m.select_item(), Some(SelectedData::Back { id: BACK }));
        let rows = [
            Row::Section("heading"),
            Row::Section("heading"),
            Row::Arrow("Sub"),
            Row::Arrow("last"),
        ];
        assert_screen(&m, "Root", &rows, Some(2));
    }
}

/// No heading may be left blank, although the state has to be at one of them
#[test]
fn a_menu_of_only_headings_draws_them_all_and_highlights_none() {
    for count in 1..=5 {
        let kinds = vec![Section; count];
        for (label, mut m) in root_and_submenu(&kinds) {
            let rows = vec![Row::Section("section"); count];
            for navigate in [TestMenu::navigate_down, TestMenu::navigate_up] {
                assert_screen(&m, label, &rows, None);
                assert_eq!(m.select_item(), data(Section, 0));
                navigate(&mut m);
            }
            assert_screen(&m, label, &rows, None);
        }
    }
}

#[test]
fn an_empty_menu_has_nothing_to_select() {
    for (label, mut m) in root_and_submenu(&[]) {
        for navigate in [TestMenu::navigate_down, TestMenu::navigate_up] {
            assert_screen(&m, label, &[], None);
            assert_eq!(m.select_item(), None);
            navigate(&mut m);
        }
    }
}

#[test]
fn select_returns_the_item_drawn_as_highlighted() {
    for len in 1..=5 {
        for kinds in all_menus(len) {
            let actions: Vec<_> = (0..len).filter(|&index| kinds[index] == Action).collect();
            for (place, mut m) in root_and_submenu(&kinds) {
                // Past the wrap in each direction
                let mut position = 0;
                let turns = len + 1;
                for step in 0..2 * turns {
                    let expected = actions.get(position).copied();
                    assert_highlighted(&mut m, &kinds, expected, place);
                    let count = actions.len().max(1);
                    if step < turns {
                        m.navigate_down();
                        position = (position + 1) % count;
                    } else {
                        m.navigate_up();
                        position = (position + count - 1) % count;
                    }
                }
            }
        }
    }
}
