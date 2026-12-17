# Third-party notices

Hours is licensed under the Apache License 2.0 (see `LICENSE`). The files below
come from other projects and keep their own licenses.

## Included in this repository

| Component | Files | License |
|---|---|---|
| [HTML5 Boilerplate](https://github.com/h5bp/html5-boilerplate) 9.0.1 | `404.html`, `robots.txt`, `.editorconfig`, `.gitattributes`, `webpack.common.js`, `webpack.config.dev.js` (unchanged); `webpack.config.prod.js`, `package.json`, `site.webmanifest`, `.gitignore`, `index.html` (changed) | MIT |
| [Bagel Fat One](https://github.com/JAMO-TYPEFACE/BagelFat) | `css/fonts/bagel-fat-one.woff2` (Latin subset from `@fontsource/bagel-fat-one` 5.3.1) | SIL OFL 1.1 |
| [Figtree](https://github.com/erikdkennedy/figtree) | `css/fonts/figtree.woff2` (Latin subset from `@fontsource-variable/figtree` 5.3.1) | SIL OFL 1.1 |

The full font licenses are in `css/fonts/bagel-fat-one-OFL.txt` and
`css/fonts/figtree-OFL.txt`. Keep them next to the font files. The fonts may be
bundled with software, but not sold on their own, and modified versions must
stay under the OFL.

## Used only to build

webpack, webpack-cli, webpack-dev-server, webpack-merge, copy-webpack-plugin
and their dependencies are downloaded by `npm`. They are not
part of this repository, and the production build contains none of their code.
The 248 packages in `package-lock.json` use these licenses: MIT, Apache-2.0, ISC,
BSD-2-Clause, BSD-3-Clause, 0BSD, BlueOak-1.0.0 and CC-BY-4.0 (`caniuse-lite`).

## HTML5 Boilerplate license (MIT)

```
Copyright (c) HTML5 Boilerplate

Permission is hereby granted, free of charge, to any person obtaining a copy of
this software and associated documentation files (the "Software"), to deal in
the Software without restriction, including without limitation the rights to
use, copy, modify, merge, publish, distribute, sublicense, and/or sell copies
of the Software, and to permit persons to whom the Software is furnished to do
so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
```
