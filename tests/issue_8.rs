//! Issue 8: navigation must skip every section heading, including several in a row

mod common;

use common::{menu, TestMenu};
use simple_embedded_graphics_menu::items::SelectedData;

const A: SelectedData<u32> = SelectedData::Action { id: 1 };
const B: SelectedData<u32> = SelectedData::Action { id: 2 };
const SUBMENU: u32 = 10;
/// ID of a heading that is the first item. Each later position has the next ID.
const FIRST_SECTION: u32 = 100;

/// Add an action for each id, or a section heading where the id is 0
fn fill(m: &mut TestMenu, ids: &[u32]) {
    for (section_id, &id) in (FIRST_SECTION..).zip(ids) {
        if id == 0 {
            m.add_section("section", section_id);
        } else {
            m.add_action("action", id);
        }
    }
}

/// The same items in a root menu, and in an open submenu of a root that has no headings
fn root_and_submenu(ids: &[u32]) -> [TestMenu; 2] {
    let mut root = menu("Root", 0);
    fill(&mut root, ids);

    let mut sub = menu("Sub", SUBMENU);
    fill(&mut sub, ids);
    let mut parent = menu("Root", 0);
    parent.add_submenu(sub);
    assert_eq!(
        parent.select_item(),
        Some(SelectedData::Submenu { id: SUBMENU })
    );

    [root, parent]
}

/// Navigate repeatedly from the start, checking the item reached each time
#[track_caller]
fn check(ids: &[u32], navigate: fn(&mut TestMenu), expected: &[SelectedData<u32>]) {
    for (mut m, place) in root_and_submenu(ids).into_iter().zip(["root", "submenu"]) {
        for (step, &item) in expected.iter().enumerate() {
            navigate(&mut m);
            assert_eq!(m.select_item(), Some(item), "{place} {ids:?}, step {step}");
        }
    }
}

#[test]
fn down_skips_adjacent_sections() {
    check(&[1, 0, 0, 2], TestMenu::navigate_down, &[B, A, B]);
    check(&[1, 0, 0, 0, 0, 2], TestMenu::navigate_down, &[B, A, B]);
}

#[test]
fn up_skips_adjacent_sections() {
    check(&[1, 0, 0, 2], TestMenu::navigate_up, &[B, A, B]);
    check(&[1, 0, 0, 0, 0, 2], TestMenu::navigate_up, &[B, A, B]);
}

#[test]
fn down_skips_adjacent_sections_across_the_wrap() {
    check(&[1, 2, 0, 0], TestMenu::navigate_down, &[B, A, B]);
    check(&[0, 0, 1, 2], TestMenu::navigate_down, &[B, A, B, A]);
    check(&[0, 0, 1, 2, 0, 0], TestMenu::navigate_down, &[B, A, B, A]);
}

#[test]
fn up_skips_adjacent_sections_across_the_wrap() {
    check(&[1, 2, 0, 0], TestMenu::navigate_up, &[B, A, B]);
    check(&[0, 0, 1, 2], TestMenu::navigate_up, &[B, A, B, A]);
    check(&[0, 0, 1, 2, 0, 0], TestMenu::navigate_up, &[B, A, B, A]);
}

/// This needs the whole pass: every other item is a heading
#[test]
fn only_selectable_item_stays_selected_among_sections() {
    for navigate in [TestMenu::navigate_down, TestMenu::navigate_up] {
        check(&[1, 0, 0, 0], navigate, &[A, A]);
        check(&[0, 0, 1, 0], navigate, &[A, A]);
    }
}

#[test]
fn navigating_a_menu_of_only_sections_stays_on_the_same_section() {
    for navigate in [TestMenu::navigate_down, TestMenu::navigate_up] {
        for count in 1..=4 {
            check(
                &vec![0; count],
                navigate,
                &[SelectedData::Section { id: FIRST_SECTION }; 3],
            );
        }
    }
}
