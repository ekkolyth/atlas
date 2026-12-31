# Mobile navigation

Navigation and gestures in native apps on both platforms: bottom navigation, back, deep links, sheets and modals, gestures, safe areas, haptics, and adapting from phone to tablet. Open it for any native app screen, beside [iOS](ios.md) or [Android](android.md). Web navigation is in [Navigation](navigation.md).

## Structure

- Bottom navigation holds the top-level sections: three to five items, each with an icon and a text label. Extra destinations go on a settings or "more" screen.
- On iOS, top-level navigation is the system tab bar. On Android, it is the Material navigation bar, and a top app bar carries each screen's title, its up arrow, and its actions.
- Bottom navigation items are sections, never actions, and never hold a second level of navigation.
- Use one navigation pattern per level. Top-level sections live in the bottom bar or in a drawer, not both.
- Navigation stays in the same place on every screen, and the top-level sections stay reachable from deep screens.
- Mark the current section with the tint color or the platform's own indicator. Keep the font weight the same across states, as in [Navigation](navigation.md).
- When a screen has more actions than fit in the bar, move the rest into an overflow menu.
- Use a badge on a navigation item only for unread or pending items, and clear it once the reader has opened that section.
- Set destructive entries such as "Log out" and "Delete account" apart from ordinary navigation items.

## Back

- Back goes to the screen the reader came from, every time. The app never empties the navigation stack or jumps to the home screen on its own.
- Going back restores the earlier screen as it was left: scroll position, filters, and typed input.
- Switching sections in the bottom navigation and returning keeps each section's stack and scroll position.
- The system back gestures work everywhere: the left-edge swipe on iOS, and the back gesture and button on Android. [Android](android.md) covers predictive back.

## Deep links

- Every key screen opens from a link, so a notification or a shared link lands on that screen.
- A screen opened from a link gets the stack it would have had through normal navigation, so back leads to its parent.

## Sheets and modals

- A sheet or modal holds one self-contained task: create, edit, confirm, pick. Primary navigation between sections and screens stays in the stack and the bottom navigation.
- Every sheet and modal has a visible close control, and a sheet also closes on a downward swipe. Ask before closing one that holds unsaved changes.
- Multi-step flows show the current step and let the reader go back a step.

## Gestures

- Every action a gesture triggers also has a visible control. Swipe to delete sits beside a delete button or menu item, and drag to reorder sits beside move controls.
- Show that a swipe action exists, with a visible handle, chevron, or label.
- Keep the standard meaning of the standard gestures: swipe from the edge goes back, pinch zooms, pull down refreshes.
- Leave the system gestures alone: the back swipe at the screen edges, the home gesture at the bottom, and the pulls from the top for notifications and system controls.
- One gesture per region. Main content scrolls vertically, and horizontal swipes are for carousels and pagers that sit clear of the screen edges.
- A drag starts only after the finger has moved a small distance, and the dragged element follows the finger.

## Safe areas

- Fixed headers, bottom bars, and bottom action bars sit inside the safe area, clear of the status bar, the notch or cutout, and the gesture bar.
- Scrolling content gets top and bottom insets equal to the fixed bars, so the last row scrolls clear of them.
- An input stays visible above the keyboard when it has focus.
- Check the insets again after every layout change: rotation, split screen, a folded or unfolded device.

## Haptics

- Use a haptic for a confirmation or an important change: a completed action, a failure, a selection snapping into place, the confirm on a destructive action.
- Most taps have no haptic. A haptic always comes with a visible change and is never the only signal.
- Use the system's haptic types, which follow the reader's system settings.

## Phone to tablet and orientation

- Change the structure on a wide screen in place of stretching the phone layout. Drive the change from the size class on iOS or the window size class on Android, not from the device model.
- Bottom navigation becomes a sidebar on iPad, and a navigation rail or drawer on a wide Android window.
- Use the width: a list and its detail side by side, more grid columns, and a popover where the phone used a sheet.
- Split screen can give a tablet a phone-width window. A layout driven by size class handles it without extra work.
- Landscape changes the layout to side-by-side panes and stays fully usable. Lock orientation only when the task needs it.
- On a foldable, check folded, unfolded, and half-open.
- Widen the side margins on larger screens and keep long text at a readable width.
- Translate between platforms; don't carry one platform's controls to the other. A tab bar on iOS is a navigation bar on Android, and an action sheet is a bottom sheet or dialog.

## Before delivering an app screen

- Bottom navigation has at most five items, each with an icon and a label, and the current section is marked.
- Back returns to the previous screen with its scroll position and input intact, by gesture and by button.
- Every sheet and modal has a visible close control.
- Every gesture has a visible control that does the same thing.
- Nothing sits under the notch, the status bar, the gesture bar, or the keyboard, and lists scroll clear of fixed bars.
- Touch targets are at least 44x44 pt on iOS and 48x48 dp on Android.
- Every icon-only control has an accessibility label.
- The screen holds up in light and dark, at the largest text size, and with reduced motion on.
- The screen was checked on a small phone, a large phone, and a tablet when the app ships to tablets, in portrait and landscape.
- The report says whether the check ran on a simulator, an emulator, or a device.
