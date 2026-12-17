<img width="1462" height="1056" alt="Window Seat" src="https://github.com/user-attachments/assets/27418b84-6c5a-45a5-9de2-caa5d7a00c76" />

# Hours

A one-page coffee shop site. The view through the shop window follows the
visitor's clock, from morning to night, and the drink picked from the menu is
poured into the glass on the table.

No photos, no trackers and no outside requests: the scene is SVG and CSS, and the
fonts are served from this folder.

## Run it

Open `index.html`, or use the dev server (Node.js 22.15 or later):

```sh
npm install
npm start
```

`npm run build` writes the site to `dist`.

## Make it yours

The name, menu, prices, opening hours and address are samples. They do not
describe a real business. Replace them before you publish a site.

| What | Where |
|---|---|
| Shop name | `<title>`, `og:title` and `<h1>` in `index.html`, and `site.webmanifest` |
| Drinks and prices | The menu rows in `index.html`. `data-layers` sets the colours in the glass |
| Opening hours | The `#hours` list in `index.html`. Change the text and `data-open` / `data-close` together |
| Colours for each time of day | The `[data-time]` blocks at the top of `css/style.css` |

## License

Copyright 2026 yhlee. Licensed under the [Apache License 2.0](LICENSE).

The fonts (SIL Open Font License 1.1) and the files from HTML5 Boilerplate (MIT)
keep their own licenses. See [THIRD-PARTY-NOTICES.md](THIRD-PARTY-NOTICES.md).
