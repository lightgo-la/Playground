# Third-party notices

Coffee Roastery is licensed under the Apache License 2.0 (see `LICENSE`). The
parts below come from other projects and keep their own licenses.

## Included in this repository

| Component | Files | License |
|---|---|---|
| [Ruby on Rails](https://github.com/rails/rails) 8.1 | Files created by its generators: `bin/`, most of `config/`, `public/*.html`, `app/controllers/concerns/authentication.rb` | MIT |

## Sent to the browser

| Component | License |
|---|---|
| [Turbo](https://github.com/hotwired/turbo), from the `turbo-rails` gem | MIT |
| [Stimulus](https://github.com/hotwired/stimulus), from the `stimulus-rails` gem | MIT |
| [Importmap for Rails](https://github.com/rails/importmap-rails) | MIT |

## Installed by Bundler

The gems in `Gemfile.lock` are not part of this repository. Those used in
production are offered under the MIT, BSD, Ruby or Apache 2.0 license. Where a
gem offers a choice that includes the GPL, such as `rdoc`, the other license is
used.

A Docker image built from this repository does contain the gems, together with
the license files they ship, under `/usr/local/bundle`. Keep those files when
you pass the image on.

Two development tools have other terms. They are never loaded by the running
app, and the Docker image leaves them out:

- `bundler-audit`: GPL 3.0 or later.
- `brakeman`: [Brakeman Public Use License](https://github.com/presidentbeef/brakeman/blob/main/LICENSE.md).
  Checking your own software is free. Using it in a commercial service or
  product needs a paid license.

## Trademarks

V60 is a trademark of HARIO Co., Ltd. This project is not connected with HARIO.
The name appears only in the source code, as the key of a brewing method.

## License texts (MIT)

```
Ruby on Rails:          Copyright (c) David Heinemeier Hansson
Importmap for Rails:    Copyright (c) 2022 Basecamp
turbo-rails:            Copyright (c) 2020 Basecamp
Turbo:                  Copyright (c) 37signals
stimulus-rails:         Copyright (c) 2021 Basecamp
Stimulus:               Copyright (c) 2021 Basecamp, LLC

Permission is hereby granted, free of charge, to any person obtaining
a copy of this software and associated documentation files (the
"Software"), to deal in the Software without restriction, including
without limitation the rights to use, copy, modify, merge, publish,
distribute, sublicense, and/or sell copies of the Software, and to
permit persons to whom the Software is furnished to do so, subject to
the following conditions:

The above copyright notice and this permission notice shall be
included in all copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND,
EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF
MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND
NONINFRINGEMENT. IN NO EVENT SHALL THE AUTHORS OR COPYRIGHT HOLDERS BE
LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY, WHETHER IN AN ACTION
OF CONTRACT, TORT OR OTHERWISE, ARISING FROM, OUT OF OR IN CONNECTION
WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE SOFTWARE.
```
