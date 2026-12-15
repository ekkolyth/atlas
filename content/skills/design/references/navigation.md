# Navigation

Sidebar nav, header nav, mobile menus, tabs, tab bars, vertical menus, active states, and current-page indicators.

- Every app has a mobile navigation menu below `lg`, whether the desktop nav is a header or a sidebar. Use a dialog or disclosure panel with a hamburger toggle. Hide a header nav or a sidebar nav below `lg` with `max-lg:hidden`, and hide the toggle and menu at desktop widths with `lg:hidden`.
- Never give an active nav item a high-contrast or primary-color background. Use darker text, a soft muted background, or both.
- Never change `font-weight` between nav item states (default, hover, active). Change only color and background.
- Horizontal menus (tabs, tab bars, pill navs) never overflow their parent. Scroll horizontally when items don't fit.
- Use text-only links in the top header navigation. No icons.
- To center nav links on the page, not just between side items, use three sections. The left section is `<div class="flex flex-1 items-center">` with the logo. The nav links sit between at their natural width, with no `flex-1`. The right section is `<div class="flex flex-1 items-center justify-end">` with the actions. The matching `flex-1` gutters put the links at the true page center. Center a logo the same way: keep it at natural width and give the side sections `flex-1`.
