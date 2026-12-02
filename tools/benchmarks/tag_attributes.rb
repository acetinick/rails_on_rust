# frozen_string_literal: true

# Run with `bundle exec ruby --yjit tools/benchmarks/tag_attributes.rb`.
# For a comparison, run the same script by absolute path from another Rails checkout.

require "action_view"
require "active_support/json"
require "digest"
require "json"

view = ActionView::Base.empty
tag = view.tag
classes = ["card", { selected: true, hidden: false }]
settings = { profile_id: 12, fields: ["name", "role"] }

cases = {
  "link" => proc { tag.a("Open profile", href: "/people/12", class: "row-link", tabindex: 0) },
  "form_input" => proc do
    tag.input(id: "name", type: "text", value: 'Régis & "family"', required: true,
              class: classes, data: { action: "input->form#update", settings: settings },
              aria: { label: "Full name", invalid: false })
  end,
  "table_row" => proc do
    cells = [
      tag.td(tag.a("Régis", href: "/people/12", class: "employee"), class: "name-cell"),
      tag.td("Engineering", class: "department-cell", data: { sort_key: "Engineering" }),
      tag.td(tag.button("Details", aria: { expanded: false }, data: { controls: "profile-12" }), class: "action-cell"),
    ]
    tag.tr(view.safe_join(cells), id: "profile-12", class: classes, aria: { selected: true })
  end,
}

iterations = Integer(ENV.fetch("ITERATIONS", 30_000))
repeats = Integer(ENV.fetch("REPEATS", 5))
warmup = Integer(ENV.fetch("WARMUP", 3_000))
raise ArgumentError, "ITERATIONS, REPEATS, and WARMUP must be positive" unless [iterations, repeats, warmup].all?(&:positive?)

cases.each do |name, render|
  rendered = render.call
  raise "unexpected markup for #{name}" unless rendered.html_safe? && rendered.include?("=")
  signature = Digest::SHA256.hexdigest(rendered)
  warmup.times(&render)

  repeats.times do |round|
    GC.start
    allocations_before = GC.stat(:total_allocated_objects)
    started_at = Process.clock_gettime(Process::CLOCK_MONOTONIC)
    iterations.times(&render)
    elapsed = Process.clock_gettime(Process::CLOCK_MONOTONIC) - started_at
    allocations = GC.stat(:total_allocated_objects) - allocations_before
    puts JSON.generate(
      sample: name,
      round: round + 1,
      result: signature,
      ns_per_render: elapsed * 1_000_000_000 / iterations,
      allocations_per_render: allocations.fdiv(iterations),
    )
  end
end
