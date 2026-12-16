const MARGIN: i32 = 12;
const BUTTON_GAP: i32 = 6;
const BUTTON_WIDTH: i32 = 90;
const CAPTION_GAP: i32 = 8;
const CONTENT_GAP: i32 = 4;
const STATUS_GAP: i32 = 14;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) struct Rect {
    pub(super) x: i32,
    pub(super) y: i32,
    pub(super) width: i32,
    pub(super) height: i32,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) struct Layout {
    pub(super) files_button: Rect,
    pub(super) draft_button: Rect,
    pub(super) caption: Rect,
    pub(super) files_content: Rect,
    pub(super) draft_content: Rect,
    pub(super) status: Rect,
}

fn rect(x: i32, y: i32, width: i32, height: i32) -> Rect {
    Rect {
        x,
        y,
        width,
        height,
    }
}

fn horizontal_track(client_width: i32) -> (i32, i32) {
    let width = client_width.max(0);
    let left = MARGIN.min(width);
    let right = width.saturating_sub(MARGIN).max(left);
    (left, right - left)
}

fn vertical_rect(desired_y: i32, desired_height: i32, floor: i32, client_height: i32) -> Rect {
    let height = client_height.max(0);
    let y = floor.max(desired_y.min(height));
    let available = height.saturating_sub(y);
    rect(0, y, 0, desired_height.min(available).max(0))
}

pub(super) fn layout(client_width: i32, client_height: i32) -> Layout {
    let (left, track_width) = horizontal_track(client_width);
    let button_gap = BUTTON_GAP.min(track_width);
    let button_pair_width = track_width.saturating_sub(button_gap);
    let (files_button_width, draft_button_width) = if button_pair_width >= BUTTON_WIDTH * 2 {
        (BUTTON_WIDTH, BUTTON_WIDTH)
    } else {
        let files_width = button_pair_width / 2;
        (files_width, button_pair_width - files_width)
    };

    let buttons = vertical_rect(MARGIN, 28, MARGIN.min(client_height.max(0)), client_height);
    let caption_floor = buttons.y.saturating_add(buttons.height);
    let caption_y = caption_floor.max(MARGIN.saturating_add(buttons.height + CAPTION_GAP));
    let caption = vertical_rect(caption_y, 22, caption_floor, client_height);
    let caption_bottom = caption.y.saturating_add(caption.height);
    let content_y = caption_bottom.max(caption_y.saturating_add(22 + CONTENT_GAP));
    let content_top = content_y.min(client_height.max(0));
    let status_y = client_height
        .max(0)
        .saturating_sub(MARGIN)
        .saturating_sub(24)
        .max(content_top);
    let status_height = client_height.max(0).saturating_sub(status_y).min(24);
    let content_height = status_y
        .saturating_sub(content_top)
        .saturating_sub(STATUS_GAP)
        .max(0);
    let content = rect(left, content_top, track_width, content_height);

    Layout {
        files_button: rect(left, buttons.y, files_button_width, buttons.height),
        draft_button: rect(
            left + files_button_width + button_gap,
            buttons.y,
            draft_button_width,
            buttons.height,
        ),
        caption: rect(left, caption.y, track_width, caption.height),
        files_content: content,
        draft_content: content,
        status: rect(left, status_y, track_width, status_height),
    }
}

#[cfg(test)]
mod tests {
    use super::{Layout, Rect, layout};

    fn end_x(rect: Rect) -> i32 {
        rect.x.saturating_add(rect.width)
    }

    fn end_y(rect: Rect) -> i32 {
        rect.y.saturating_add(rect.height)
    }

    fn overlaps(left: Rect, right: Rect) -> bool {
        left.width > 0
            && left.height > 0
            && right.width > 0
            && right.height > 0
            && left.x < end_x(right)
            && right.x < end_x(left)
            && left.y < end_y(right)
            && right.y < end_y(left)
    }

    fn visible_controls(layout: Layout) -> [Rect; 5] {
        [
            layout.files_button,
            layout.draft_button,
            layout.caption,
            layout.files_content,
            layout.status,
        ]
    }

    fn assert_bounded_without_overlap(layout: Layout, width: i32, height: i32) {
        let controls = visible_controls(layout);
        for control in controls {
            assert!(control.x >= 0, "{control:?}");
            assert!(control.y >= 0, "{control:?}");
            assert!(control.width >= 0, "{control:?}");
            assert!(control.height >= 0, "{control:?}");
            assert!(end_x(control) <= width, "{control:?} outside width {width}");
            assert!(
                end_y(control) <= height,
                "{control:?} outside height {height}"
            );
        }
        for (index, left) in controls.iter().enumerate() {
            for right in &controls[index + 1..] {
                assert!(!overlaps(*left, *right), "{left:?} overlaps {right:?}");
            }
        }
    }

    #[test]
    fn responsive_width_changes_content_and_preserves_normal_layout() {
        let first_width = 414;
        let second_width = 640;
        let height = 324;
        let first = layout(first_width, height);
        let second = layout(second_width, height);

        eprintln!("normal-geometry first={first:?}");
        eprintln!("normal-geometry second={second:?}");

        assert_eq!(first.files_content, rect(12, 74, 390, 200));
        assert!(second.files_content.width > first.files_content.width);
        assert_eq!(second.files_content.width, second_width - 24);
        assert_eq!(first.files_content, first.draft_content);
        assert_eq!(second.files_content, second.draft_content);
        assert_bounded_without_overlap(first, first_width, height);
        assert_bounded_without_overlap(second, second_width, height);
    }

    #[test]
    fn narrow_bounds_are_nonnegative_with_no_cross_control_overlap() {
        for (width, height) in [(24, 60), (90, 100), (6, 12), (0, 0)] {
            let actual = layout(width, height);
            eprintln!("narrow-geometry {width}x{height}={actual:?}");
            assert_eq!(actual.files_content, actual.draft_content);
            assert_bounded_without_overlap(actual, width, height);
        }
    }

    fn rect(x: i32, y: i32, width: i32, height: i32) -> Rect {
        Rect {
            x,
            y,
            width,
            height,
        }
    }
}
