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

## What changed

- **Active Record result hashes.** Rust reads the adapter rows in batches. For
  narrow results, it inserts each row's key-value pairs together and avoids
  creating a Ruby transform block per row. Wider results use a Rust callback
  with Rails' existing hash transformation.
- **Active Record integer projections.** For batches of already-decoded
  integers and SQL nulls, Rust preserves the returned values and skips repeated
  identity deserialization. Multi-column projections still return independent
  row arrays. Other values and custom types use Rails' deserializers.
- **Active Support inflection.** Rust converts ASCII CamelCase and namespace
  separators in one pass when the application uses the default acronym rules.
- **Active Model attribute enumeration.** A single Ruby array union combines
  attribute keys while preserving their order. This reduces allocations when
  reading all the attributes of a hydrated model.

## Benchmarks

From the checkout, install the development dependencies and build the extension.
The comparison resolves the upstream tag, prepares its dependencies, and runs
both checkouts with the same Ruby and YJIT settings. Use `--filter` to select
workloads or `--json` to save timings and allocation counts from each process.

```sh
git fetch https://github.com/rails/rails.git tag v8.1.4.1
bundle exec ruby --yjit bin/rust_native_benchmark --compare
bundle exec ruby --yjit bin/rust_native_benchmark --compare --filter 'GET |pluck' --json
```

The December 2, 2026 run used Apple Silicon macOS, CRuby 4.0.5 with YJIT, and
SQLite in memory. Each process warms up the workloads and takes five samples.
The comparison alternates between fresh processes and reports the median per
operation. The two HTTP workloads exercise Rails routing, controller rendering,
Active Record, and JSON in-process. Allocations count Ruby objects per operation.

| Workload | Rails 8.1.4.1 (µs) | Rails on Rust (µs) | Time change | Allocations (Rails → fork) |
| --- | ---: | ---: | ---: | ---: |
| Convert one eight-column row to a hash | 0.666 | 0.679 | +2.0% | 4 → 4 |
| Convert 16 eight-column rows to hashes | 3.35 | 2.78 | −17.0% | 19 → 38 |
| Convert 1,000 four-column rows to hashes | 108.47 | 71.63 | −34.0% | 1,003 → 1,007 |
| Convert 1,000 twelve-column rows to hashes | 311.55 | 193.42 | −37.9% | 1,003 → 2,006 |
| Convert 1,000 thirty-two-column rows to hashes | 657.58 | 436.78 | −33.6% | 1,003 → 2,006 |
| Run a SQLite query and convert 1,000 rows to hashes | 290.49 | 266.17 | −8.4% | 3,034 → 3,038 |
| Pluck two integer columns across 1,000 rows | 187.31 | 126.89 | −32.3% | 2,079 → 2,088 |
| Load 1,000 full Active Record models | 822.88 | 869.47 | +5.7% | 15,078 → 15,078 |
| Load 1,000 models with four selected columns | 412.10 | 420.76 | +2.1% | 8,085 → 8,085 |
| Load 1,000 models and read four typed fields each | 1,468.37 | 1,515.46 | +3.2% | 19,079 → 19,079 |
| Load 1,000 models and read all attributes | 5,613.40 | 5,211.98 | −7.2% | 45,079.5 → 43,079.5 |
| `GET /inventory` with 1,000 projected rows and JSON | 224.03 | 164.49 | −26.6% | 2,219 → 2,228 |
| `GET /products` with 100 hydrated models and JSON | 1,089.88 | 1,029.48 | −5.5% | 5,377 → 5,177 |
| Convert four ASCII CamelCase names to snake case | 3.060 | 0.586 | −80.8% | 22 → 4 |
| Run `underscore` on a snake_case name | 0.057 | 0.060 | +5.2% | 1 → 1 |

For performance changes, update the description and rerun the comparison on the
same runtime. Record elapsed time and allocations for the affected workload and
any end-to-end workloads it changes.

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
