# Android

Native Android screens built with Jetpack Compose, Views, React Native, Expo, or Flutter. Open it when the screen runs on Android hardware. Structure, navigation, and controls follow Material Design, and the brand shows through Material's theme: color roles, type, and shape. Navigation bars, sheets, gestures, safe areas, and tablets are in [Mobile navigation](mobile-navigation.md).

## Material structure

- Build the screen from Material parts: a top app bar for the screen's title and actions, a navigation bar for top-level destinations, a bottom sheet or dialog for a self-contained task. A screen should look like it belongs on Android, not like an iOS screen with different colors.
- Draw edge to edge and apply the window insets for the status bar, the navigation bar, the display cutout, and the keyboard, so content stays clear of all four. See Safe areas in [Mobile navigation](mobile-navigation.md).
- A screen with one main action can show it as a floating action button. Use one per screen, for that action only. See [Buttons](buttons.md).
- Put settings-style content in grouped rows on list cards. The shipped `react/mobile/component-style.md` rule owns the card: card background and radius, with no outer border.

## Theming

- Take every color from a role that changes with the theme: the theme's tokens with NativeWind, the Material color roles (primary, on-primary, surface, outline, error) in Compose or Views. Roles resolve the light, dark, and high-contrast variants.
- Design the light and dark themes together and check both. [Dark mode](dark-mode.md) has the contrast rules.
- Show elevation with Material's surface tones, one step lighter per level, in place of ad-hoc drop shadows.
- When the project turns on dynamic color, which builds the scheme from the wallpaper on Android 12 and later, keep a static scheme as the fallback.

## Touch targets

- Every tappable control has a touch target of at least 48x48 dp. When the icon or label is smaller, enlarge the touch target (`hitSlop` in React Native) and leave the visual size alone.
- Leave at least 8 dp between neighbouring touch targets.
- Show a pressed state on every tappable element: the Material ripple, or a color or opacity change. The pressed state keeps the element's size and position.

## Text and font scale

- With NativeWind, text sizes come from the project's type scale, the same one the web uses. The shipped `core/frontend/typography.md` rule owns it.
- In Compose or Views, map text to the Material type roles (display, headline, title, body, label) and size it in `sp`, so it follows the system font size.
- Leave text scaling on, and lay out for a large font scale the way [iOS](ios.md) describes for Dynamic Type: rows grow, labels wrap, side-by-side items stack.
- The system font carries body text, labels, and controls unless the project's theme sets a typeface.

## Components

- Use the project's components where they exist. For anything else, use the Material component: filled, tonal, outlined, and text buttons, switch, chip, bottom sheet, dialog, date and time pickers.
- Show brief feedback, such as "Saved" or an undo, in a snackbar. Use a dialog only for a decision that has to interrupt.
- The confirm button at the bottom of a sheet or dialog is a bare verb, such as `Add` or `Save`. The shipped `react/mobile/component-style.md` rule owns the labels.
- Icons come from the project's icon library; see [Icons](icons.md).
- Set the keyboard type and autofill hints on every text field.
- Loading, empty, error, and success states are in [States](states.md).

## Predictive back

- The system back gesture and back button work on every screen and do what the reader expects: close the sheet, then leave the screen. The back rules both platforms share are in [Mobile navigation](mobile-navigation.md).
- Support predictive back, where the reader sees the destination before finishing the swipe. Route back handling through the framework's back callback so the system can animate it, and handle back yourself only while there is something to close, such as an open sheet or unsaved edits.
- Leave both screen edges free of custom horizontal drags, because the back gesture starts there.

## Motion

- Use the Material transitions: container transform when an item opens into a screen, shared axis between sibling screens, fade through between unrelated destinations.
- When the system "Remove animations" setting is on, switch to a crossfade or no animation.
- [Motion](motion.md) has the timing and easing rules.

## TalkBack labels

- The label, role, state, reading-order, and announcement rules under Accessibility labels in [iOS](ios.md) apply here, with TalkBack as the screen reader.
- In Compose or Views, the label is the content description. A decorative image takes a null content description so TalkBack skips it.
- In React Native, set `importantForAccessibility='no'` on a decorative icon, and use `accessibilityLiveRegion` for a status that changes on its own.
- Contrast, color use, and focus rules are in [Accessibility](accessibility.md).

## Check the build

- A browser can't show a native screen. Boot the app through the project's dev-stack commands and look at it in the emulator or on a connected device. With no such command, report the screen as unchecked.
- Capture with `adb exec-out screencap -p > <path>`, adding `-s <serial>` when more than one device is attached. Capture one phone, and one tablet when the app ships to tablets.
- Repeat in the dark theme (`adb shell cmd uimode night yes`) and at a larger font scale (`adb shell settings put system font_scale 1.3`). Read both settings first and restore them afterwards.
- Say whether the evidence came from the emulator or a device. Gestures, refresh rate, and scroll performance need a device.
