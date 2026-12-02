# Rails on Rust

Rails on Rust is a Rails 8.1.4.1 fork with the required `rust_native` extension.
It accelerates Active Record's conversion of query results to hashes and integer
`pluck` projections, as well as Active Support's ASCII `underscore` inflection.
Applications use the standard Rails DSL, generators, and database adapters.

## Use the fork in a Rails app

Set the application's Rails source in its `Gemfile` and run `bundle install`.
Bundler builds the extension for the app's Ruby when installing from GitHub.

```ruby
gem "rails", github: "acetinick/rails_on_rust", branch: "rust-native"
```

The build requires CRuby 3.2 or newer, Rust 1.85 or newer, and libclang. Set
`LIBCLANG_PATH` to the directory containing libclang if the build cannot find it.
For a local `path:` dependency or framework development, build the extension
from this checkout with the same CRuby used by the app.

```sh
bin/rust_native_build
```

Rails loads the required extension at startup. The individual native paths
use Rails' Ruby implementations for inputs that need custom Ruby behavior,
including custom deserializers and configured acronym rules.

## Measure the native paths

From the checkout, install the development dependencies and build the extension.
The benchmark compares this checkout with upstream Rails 8.1.4.1 in separate
processes and reports median timings. It measures database projections, model
loading and attribute reads, routed JSON requests, and inflection. Use `--filter`
to select workloads or `--json` to include allocation counts and raw samples.

```sh
git fetch https://github.com/rails/rails.git tag v8.1.4.1
bundle exec ruby --yjit bin/rust_native_benchmark --compare
```

Median times from an Apple Silicon macOS run with CRuby 4.0.5 and YJIT enabled.

| Workload | Rails 8.1.4.1 | Rails on Rust |
| --- | ---: | ---: |
| Convert 1,000 four-column rows to hashes | 108 µs | 72 µs |
| Run a SQLite query and convert 1,000 rows to hashes | 290 µs | 266 µs |
| Pluck two integer columns across 1,000 rows | 187 µs | 127 µs |
| Serve a JSON inventory request using that projection | 224 µs | 164 µs |
| Serve a JSON catalog request with 100 hydrated models | 1,090 µs | 1,029 µs |
| Load 1,000 full Active Record models | 823 µs | 869 µs |
| Convert four ASCII CamelCase names to snake case | 3.06 µs | 0.59 µs |

## Framework CI

GitHub Actions runs the Rails framework and database adapter suites on CRuby
3.2 through 4.0, plus Rack variants, lint, browser tests, and generated app
checks. [View CI runs](https://github.com/acetinick/rails_on_rust/actions/workflows/rust-native-ci.yml)

## Welcome to Rails

## What's Rails?

Rails is a web-application framework that includes everything needed to
create database-backed web applications according to the
[Model-View-Controller (MVC)](https://en.wikipedia.org/wiki/Model-view-controller)
pattern.

Understanding the MVC pattern is key to understanding Rails. MVC divides your
application into three layers: Model, View, and Controller, each with a specific responsibility.

## Model layer

The _**Model layer**_ represents the domain model (such as Account, Product,
Person, Post, etc.) and encapsulates the business logic specific to
your application. In Rails, database-backed model classes are derived from
`ActiveRecord::Base`. [Active Record](activerecord/README.rdoc) allows you to present the data from
database rows as objects and embellish these data objects with business logic
methods.
Although most Rails models are backed by a database, models can also be ordinary
Ruby classes, or Ruby classes that implement a set of interfaces as provided by
the [Active Model](activemodel/README.rdoc) module.

## View layer

The _**View layer**_ is composed of "templates" that are responsible for providing
appropriate representations of your application's resources. Templates can
come in a variety of formats, but most view templates are HTML with embedded
Ruby code (ERB files). Views are typically rendered to generate a controller response
or to generate the body of an email. In Rails, View generation is handled by [Action View](actionview/README.rdoc).

## Controller layer

The _**Controller layer**_ is responsible for handling incoming HTTP requests and
providing a suitable response. Usually, this means returning HTML, but Rails controllers
can also generate XML, JSON, PDFs, mobile-specific views, and more. Controllers load and
manipulate models, and render view templates in order to generate the appropriate HTTP response.
In Rails, incoming requests are routed by Action Dispatch to an appropriate controller, and
controller classes are derived from `ActionController::Base`. Action Dispatch and Action Controller
are bundled together in [Action Pack](actionpack/README.rdoc).

## Frameworks and libraries

[Active Record](activerecord/README.rdoc), [Active Model](activemodel/README.rdoc), [Action Pack](actionpack/README.rdoc), and [Action View](actionview/README.rdoc) can each be used independently outside Rails.

In addition to that, Rails also comes with:

- [Action Mailer](actionmailer/README.rdoc), a library to generate and send emails
- [Action Mailbox](actionmailbox/README.md), a library to receive emails within a Rails application
- [Active Job](activejob/README.md), a framework for declaring jobs and making them run on a variety of queuing backends
- [Action Cable](actioncable/README.md), a framework to integrate WebSockets with a Rails application
- [Active Storage](activestorage/README.md), a library to attach cloud and local files to Rails applications
- [Action Text](actiontext/README.md), a library to handle rich text content
- [Active Support](activesupport/README.rdoc), a collection of utility classes and standard library extensions that are useful for Rails, and may also be used independently outside Rails

## Getting Started

1. Install Rails at the command prompt if you haven't yet:

	```bash
	$ gem install rails
	```

2. At the command prompt, create a new Rails application:

	```bash
	$ rails new myapp
	```

   where "myapp" is the application name.

3. Change directory to `myapp` and start the web server:

	```bash
	$ cd myapp
	$ bin/rails server
	```
   Run with `--help` or `-h` for options.

4. Go to `http://localhost:3000` and you'll see the Rails bootscreen with your Rails and Ruby versions.

5. Follow the guidelines to start developing your application. You may find
   the following resources handy:
    * [Getting Started with Rails](https://guides.rubyonrails.org/getting_started.html)
    * [Ruby on Rails Guides](https://guides.rubyonrails.org)
    * [The API Documentation](https://api.rubyonrails.org)

## Contributing

We encourage you to contribute to Ruby on Rails! Please check out the
[Contributing to Ruby on Rails guide](https://edgeguides.rubyonrails.org/contributing_to_ruby_on_rails.html) for guidelines about how to proceed. [Join us!](https://contributors.rubyonrails.org)

Trying to report a possible security vulnerability in Rails? Please
check out our [security policy](https://rubyonrails.org/security) for
guidelines about how to proceed.

Everyone interacting in Rails and its sub-projects' codebases, issue trackers, chat rooms, and mailing lists is expected to follow the Rails [code of conduct](https://rubyonrails.org/conduct).

## License

Ruby on Rails is released under the [MIT License](https://opensource.org/licenses/MIT).
