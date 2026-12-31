# iOS

Native iOS and iPadOS screens built with SwiftUI, UIKit, React Native, Expo, or Flutter. Open it when the screen runs on Apple hardware. Structure, navigation, and controls follow Apple's Human Interface Guidelines, and the brand shows through tint, type, and theming. Tab bars, back, sheets, gestures, safe areas, and tablets are in [Mobile navigation](mobile-navigation.md).

## Layout and structure

- Build the screen from system parts: a tab bar for top-level sections, a navigation stack for hierarchy, a sheet for a self-contained task. A screen should look like it belongs on an iPhone, not like a web page in a frame.
- Give a top-level screen a large title that collapses to an inline title on scroll. A detail screen deeper in the stack starts with the inline title.
- Keep every control inside the safe area: clear of the notch, the Dynamic Island, the home indicator, and the rounded corners. See Safe areas in [Mobile navigation](mobile-navigation.md).
- Put settings-style content in grouped rows on list cards. The shipped `react/mobile/component-style.md` rule owns the card: card background and radius, with no outer border.
- Each screen has one primary action. See [Buttons](buttons.md).

## Touch targets

- Every tappable control has a touch target of at least 44x44 pt. When the icon or label is smaller, enlarge the touch target (`hitSlop` in React Native) and leave the visual size alone.
- Leave at least 8 pt between neighbouring touch targets.
- Show a pressed state on every tappable element through color or opacity. The pressed state keeps the element's size and position, so nothing around it moves.

## Text and Dynamic Type

- With NativeWind, text sizes come from the project's type scale, the same one the web uses. The shipped `core/frontend/typography.md` rule owns it.
- In SwiftUI or UIKit, use the system text styles, from Large Title to Caption, so text follows the reader's Dynamic Type setting.
- Leave text scaling on for all text. In React Native, `allowFontScaling` stays at its default.
- Lay out for the largest text size: rows grow taller, labels wrap onto a second line, and side-by-side items stack. Truncate only when wrapping can't work.
- The system font carries body text, labels, and controls unless the project's theme sets a typeface.

## Color and materials

- Take every color from a semantic source that changes with the appearance: the theme's tokens with NativeWind, the system colors (label, secondary label, system background, separator) in SwiftUI or UIKit. These follow Dark Mode and Increase Contrast without extra work.
- One tint color marks the interactive elements. The brand color goes there and nowhere decorative.
- Design light and dark together and check both. [Dark mode](dark-mode.md) has the contrast rules.
- Use the system materials for blur and translucency behind bars and sheets. Blur means a layer sits above the content.

## Components and controls

- Use the project's components where they exist. For anything else, use the system control: switch, segmented control, stepper, picker, alert, action sheet, context menu, swipe action.
- Use a sheet for a focused task the reader can leave, and a full-screen cover for a flow that needs the whole screen. Both show a close control, and a sheet also closes on a downward swipe. Ask before closing one that holds unsaved changes.
- The confirm button at the bottom of a sheet or modal is a bare verb, such as `Add` or `Save`. The shipped `react/mobile/component-style.md` rule owns the labels.
- Icons come from the project's icon library; see [Icons](icons.md). In SwiftUI or UIKit with no library chosen, SF Symbols are built in and scale with Dynamic Type.
- Set the keyboard type and content type on every text field, so the right keyboard appears and passwords, codes, and addresses autofill.
- Loading, empty, error, and success states are in [States](states.md).

## Motion

- Keep the system transitions: a pushed screen slides in, a sheet rises, and closing reverses the entrance.
- When Reduce Motion is on, replace slides, scaling, and parallax with a crossfade.
- An animation stops the moment the reader taps or drags, and the screen takes input while it runs. [Motion](motion.md) has the timing and easing rules.

## Accessibility labels

These apply to Android as well; [Android](android.md) adds the TalkBack details.

- Every icon-only control has an accessibility label that names its action, such as "Close" or "Add item".
- Every control reports its role (button, link, switch) and its state (selected, disabled, expanded). Build controls from pressable primitives so the role comes with them.
- Hide decorative icons that sit beside visible text from VoiceOver, so the text is read once.
- Every input has a visible label as well as an accessibility label. A placeholder is a hint, not a label.
- VoiceOver reads the screen in the order it is laid out, and focus lands on the new screen's content after navigation.
- Announce a status that changes on its own, such as "Saved" or a new unread count.
- Contrast, color use, and focus rules are in [Accessibility](accessibility.md).

## Check the build

- A browser can't show a native screen. Boot the app through the project's dev-stack commands and look at it in the Simulator. With no such command, report the screen as unchecked.
- Capture with `xcrun simctl io booted screenshot <path>`. Capture one iPhone, and one iPad when the app ships to iPad.
- Repeat in Dark Mode (`xcrun simctl ui booted appearance dark`) and at the largest text size, which shows the clipped labels a fixed layout hides.
- Say whether the evidence came from the Simulator or a device. Gestures, haptics, and scroll performance need a device.
