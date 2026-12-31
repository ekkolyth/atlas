# Charts

Choosing a chart for the data, and the rules every chart follows. Use the charting library the project already has; a new one is the user's call. Stat grids and metric cards live in [Dashboards](dashboards.md).

## Choosing a chart

Start from the shape of the data and the question the reader has. When the last column applies, use the alternative it names, or a table.

| Data shape | Chart | Use something else when |
|---|---|---|
| Change over time | Line, or area | Fewer than 4 points (show the number); more than 6 series; no time axis |
| Comparing categories | Bar; horizontal from about 20 categories | The data runs over time (line); it shows shares of a whole (stacked bar); more than about 50 categories (table) |
| Parts of a whole | Pie or donut, up to 5 slices | More than 5 slices or slices within 5% of each other (stacked bar); exact values matter |
| Relationship between two measures | Scatter; bubble for a third measure | The variables are categories (grouped bar); fewer than 20 points; the screen is phone-first |
| Intensity across a grid, such as hour by day | Heat map | Fewer than 20 cells (bar); the reader needs exact values |
| Values by region | Choropleth or bubble map | Regions differ widely in size (bar); the values are raw counts (show a rate, or sized symbols) |
| Drop-off through ordered stages | Funnel | Stages have no order; values don't fall from stage to stage (bar); fewer than 3 stages |
| One measure against a target | Gauge or bullet chart | There is no target; several measures are shown (bullet chart grid) |
| Several measures against targets in little space | Bullet chart grid | One measure needs emphasis (gauge); there is no target range; fewer than 3 measures |
| A forecast with its uncertainty | Line with a confidence band | There is no history to show; the confidence is too low to act on |
| Outliers in a time series | Line with marked points | The anomalies are categories known in advance (bar with a highlight); live data has no pause control |
| Sizes within a hierarchy | Treemap | Deeper than 3 levels; siblings need exact comparison |
| Nested proportions | Sunburst | Deeper than 3 levels; exact values matter; the screen is phone-first |
| Quantities moving between sources and targets | Sankey | Flows loop back (network graph); fewer than 3 flows; the screen is phone-first |
| Gains and losses adding up to a total | Waterfall | The changes don't add up; more than 12 bars (group the small ones) |
| Several items across the same attributes | Radar | More than 8 axes; more than 3 items; exact comparison (grouped bar) |
| Open, high, low, and close prices | Candlestick | The audience isn't a trading one; only one price per period exists (line) |
| Connections between entities | Network graph | More than 500 nodes without clustering; exact counts matter; the screen is phone-first |
| Spread, median, and outliers | Box plot | Fewer than 20 points per group; the audience doesn't read statistical charts |
| How full a whole is | Waffle, a 10 by 10 grid | More than 5 categories (stacked bar); exact values matter |
| A measure broken into its contributing factors | Decomposition tree | The factors have no parent and child relation; the reader wants a summary |
| Measurements in three dimensions | 3D scatter or surface | Two dimensions show the same thing; an ordinary business dashboard; the screen is phone-first |
| Live data updating every second or faster | Streaming area | Updates come less than once a minute (a line that refreshes); there is no reduced-motion path |
| Word frequency and sentiment in text | Word cloud | Exact values matter; fewer than 50 items |
| Paths through an event log | Process map | There is no event log; the reader expects a fixed flowchart; more than 100 nodes unfiltered |

## Reading the chart

- Keep the legend next to the chart, visible without scrolling. For a small set of series or values, label them directly on the chart and drop the legend.
- Label each axis and give its unit. On a time axis, say what one step is: day, week, or month.
- Space the axis ticks so the labels stay readable, and show fewer ticks on a narrow screen. Format numbers, dates, and currency for the reader's locale.
- Draw gridlines in the theme's border token so they sit behind the data. Leave heavy gradients and shadows off the marks.
- Show one idea per chart. Split a crowded chart into several.
- On a narrow screen the chart reflows or simplifies: horizontal bars in place of vertical ones, fewer ticks.
- Above about 1,000 points, aggregate or sample the data and let the reader drill into the detail.

## Color

- Series colors come from the project's shared color module, as the shipped `core/frontend/colors.md` rule requires. Chart text and axes use the theme's semantic tokens.
- Color is never the only way to tell series apart. Add a direct label, a pattern, a line style, or a marker shape. Red against green alone fails for many readers.
- Marks reach 3:1 against the background and text labels 4.5:1. See [Accessibility](accessibility.md).

## Interaction

- Exact values are available on hover and by keyboard: points, bars, and slices can take focus and show the same tooltip.
- A tappable mark has a touch target that follows [Buttons](buttons.md), or the nearest mark is picked on touch.
- Give the chart a short text summary of what it shows, and offer the same data as a table.
- An entrance animation is optional. The data is readable at once, and the animation follows [Motion](motion.md).

## States

- Loading: a skeleton the size of the chart, with no empty axes.
- Empty: a message that says there is no data yet and what will produce some.
- Error: a message with a retry. A failed chart never looks like an empty one. See [States](states.md).
