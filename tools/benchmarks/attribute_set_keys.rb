# frozen_string_literal: true

# Run with `bundle exec ruby --yjit tools/benchmarks/attribute_set_keys.rb`.
# For a comparison, run the same script by absolute path from another Rails checkout.

require "active_record"
require "active_model/attribute_set"

require "json"

integer = ActiveModel::Type::Integer.new
names = (1..80).map { |i| "column_#{i}" }
types = names.index_with(integer)
raw_values = (1..80).map(&:to_s)
eager = ActiveModel::AttributeSet.new(names.zip(raw_values).to_h do |name, value|
  [name, ActiveModel::Attribute.from_database(name, value, integer)]
end)

builder = ActiveModel::AttributeSet::Builder.new(types)
row = ActiveRecord::Result.new(names.dup, [raw_values]).indexed_rows.first
partial_names = names.reverse.first(12)
partial_row = ActiveRecord::Result.new(partial_names.dup, [raw_values.reverse.first(12)]).indexed_rows.first
warm = builder.build_from_database(row)

cases = {
  "populated_keys" => [20_000, proc { eager.keys }, names],
  "populated_attributes" => [15_000, proc { eager.to_h.keys }, names],
  "database_keys_warm" => [20_000, proc { warm.keys }, names],
  "database_attributes_warm" => [12_000, proc { warm.to_h.keys }, names],
  "database_attributes_cold" => [2_000, proc { builder.build_from_database(row).to_h.keys }, names],
  "database_partial_keys_cold" => [3_000, proc { builder.build_from_database(partial_row).keys }, partial_names],
}

cases.each do |name, (iterations, operation, expected_keys)|
  raise "unexpected keys for #{name}" unless operation.call == expected_keys
  1_000.times(&operation)

  3.times do |round|
    GC.start
    allocations_before = GC.stat(:total_allocated_objects)
    started_at = Process.clock_gettime(Process::CLOCK_MONOTONIC, :nanosecond)
    iterations.times(&operation)
    elapsed = Process.clock_gettime(Process::CLOCK_MONOTONIC, :nanosecond) - started_at
    allocations = GC.stat(:total_allocated_objects) - allocations_before
    puts JSON.generate(
      sample: name,
      round: round + 1,
      ns_per_operation: elapsed.fdiv(iterations),
      allocations_per_operation: allocations.fdiv(iterations),
    )
  end
end
