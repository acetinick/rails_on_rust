# frozen_string_literal: true

require "cases/helper"

module ActiveRecord
  class ResultTest < ActiveRecord::TestCase
    def result
      Result.new(["col_1", "col_2"], [
        ["row 1 col 1", "row 1 col 2"],
        ["row 2 col 1", "row 2 col 2"],
        ["row 3 col 1", "row 3 col 2"],
      ], affected_rows: 3)
    end

    test "includes_column?" do
      assert result.includes_column?("col_1")
      assert_not result.includes_column?("foo")
    end

    test "length" do
      assert_equal 3, result.length
    end

    test "to_a returns row_hashes" do
      assert_equal [
        { "col_1" => "row 1 col 1", "col_2" => "row 1 col 2" },
        { "col_1" => "row 2 col 1", "col_2" => "row 2 col 2" },
        { "col_1" => "row 3 col 1", "col_2" => "row 3 col 2" },
      ], result.to_a
    end

    test "to_a preserves duplicate columns, short rows, and object identity in large results" do
      value = Object.new
      rows = Array.new(32) { ["ignored", value] }
      result = Result.new(["duplicate", "duplicate", "missing"], rows)

      hashes = result.to_a
      assert_equal Array.new(32) { { "duplicate" => value, "missing" => nil } }, hashes
      assert_equal ["duplicate", "missing"], hashes.first.keys
      assert_same value, hashes.first["duplicate"]
      assert_same result.columns.first, hashes.first.keys.first
      assert_same hashes, result.to_a
      assert_not_same hashes.first, hashes.last
      assert_not hashes.first.frozen?
      assert_not_same hashes, result.dup.to_a
    end

    test "to_a dispatches custom row indexers in input order" do
      requested_indexes = []
      row = ["unused", "unused"]
      row.define_singleton_method(:[]) do |index|
        requested_indexes << index
        index * 2
      end
      rows = [row] + Array.new(31) { [2, 4] }

      assert_equal [{ "first" => 0, "second" => 2 }] + Array.new(31) { { "first" => 2, "second" => 4 } },
        Result.new(%w(first second), rows).to_a
      assert_equal [0, 1], requested_indexes
    end

    test "to_a dispatches custom row collection mapping" do
      rows = Array.new(32) { [1] }
      rows.define_singleton_method(:map) { |&block| [block.call([2])] }

      assert_equal [{ "value" => 2 }], Result.new(["value"], rows).to_a
    end

    test "first returns first row as a hash" do
      assert_equal(
        { "col_1" => "row 1 col 1", "col_2" => "row 1 col 2" }, result.first)
      assert_equal [
        { "col_1" => "row 1 col 1", "col_2" => "row 1 col 2" },
      ], result.first(1)
      assert_equal [
        { "col_1" => "row 1 col 1", "col_2" => "row 1 col 2" },
        { "col_1" => "row 2 col 1", "col_2" => "row 2 col 2" },
      ], result.first(2)
      assert_equal [
        { "col_1" => "row 1 col 1", "col_2" => "row 1 col 2" },
        { "col_1" => "row 2 col 1", "col_2" => "row 2 col 2" },
        { "col_1" => "row 3 col 1", "col_2" => "row 3 col 2" },
      ], result.first(3)
    end

    test "last returns last row as a hash" do
      assert_equal(
        { "col_1" => "row 3 col 1", "col_2" => "row 3 col 2" }, result.last)
      assert_equal [
        { "col_1" => "row 3 col 1", "col_2" => "row 3 col 2" },
      ], result.last(1)
      assert_equal [
        { "col_1" => "row 2 col 1", "col_2" => "row 2 col 2" },
        { "col_1" => "row 3 col 1", "col_2" => "row 3 col 2" },
      ], result.last(2)
      assert_equal [
        { "col_1" => "row 1 col 1", "col_2" => "row 1 col 2" },
        { "col_1" => "row 2 col 1", "col_2" => "row 2 col 2" },
        { "col_1" => "row 3 col 1", "col_2" => "row 3 col 2" },
      ], result.last(3)
    end

    test "each with block returns row hashes" do
      result.each do |row|
        assert_equal ["col_1", "col_2"], row.keys
      end
    end

    test "each without block returns an enumerator" do
      result.each.with_index do |row, index|
        assert_equal ["col_1", "col_2"], row.keys
        assert_kind_of Integer, index
      end
    end

    test "each without block returns a sized enumerator" do
      assert_equal 3, result.each.size
    end

    test "cast_values returns rows after type casting" do
      values = [["1.1", "2.2"], ["3.3", "4.4"]]
      columns = ["col1", "col2"]
      types = [Type::Integer.new, Type::Float.new]
      result = Result.new(columns, values, types)

      assert_equal [[1, 2.2], [3, 4.4]], result.cast_values
    end

    test "cast_values uses identity type for unknown types" do
      values = [["1.1", "2.2"], ["3.3", "4.4"]]
      columns = ["col1", "col2"]
      types = [Type::Integer.new]
      result = Result.new(columns, values, types)

      assert_equal [[1, "2.2"], [3, "4.4"]], result.cast_values
    end

    test "cast_values returns single dimensional array if single column" do
      values = [["1.1"], ["3.3"]]
      columns = ["col1"]
      types = [Type::Integer.new]
      result = Result.new(columns, values, types)

      assert_equal [1, 3], result.cast_values
    end

    test "cast_values can receive types to use instead" do
      values = [["1.1", "2.2"], ["3.3", "4.4"]]
      columns = ["col1", "col2"]
      types = [Type::Integer.new, Type::Float.new]
      result = Result.new(columns, values, types)

      assert_equal [[1.1, 2.2], [3.3, 4.4]], result.cast_values("col1" => Type::Float.new)
    end

    test "cast_values preserves native integer values and copies each projected row" do
      type = Type::Integer.new
      large_integer = 2**80
      rows = Array.new(32) { [large_integer, nil] }
      rows << [1]
      result = Result.new(%w(first second), rows, [type, type])

      projected = result.cast_values
      assert_equal rows, projected
      assert_same large_integer, projected.first.first
      assert_not_same rows.first, projected.first
      projected.first[0] = 0
      assert_equal large_integer, rows.first.first
    end

    test "cast_values handles integer strings and custom deserializers in large results" do
      rows = Array.new(32) { [2] } << ["9"] << []
      type = Type::Integer.new
      result = Result.new(["amount"], rows, [type])
      assert_equal Array.new(32, 2) + [9, nil], result.cast_values

      custom_type = Type::Integer.new
      custom_type.define_singleton_method(:deserialize) { |value| "custom #{value}" }
      assert_equal Array.new(32, "custom 2") + ["custom 9", "custom "], result.cast_values([custom_type])
    end

    test "each when two columns have the same name" do
      result = Result.new(["foo", "foo"], [
        ["col 1", "col 2"],
        ["col 1", "col 2"],
        ["col 1", "col 2"],
      ])

      assert_equal 2, result.columns.size
      result.each do |row|
        assert_equal 1, row.size
        assert_equal "col 2", row["foo"]
      end
    end

    test "dup preserve all attributes" do
      a = result
      b = a.dup

      assert_equal a.column_types, b.column_types
      assert_equal a.columns, b.columns
      assert_equal a.rows, b.rows
      assert_equal a.column_indexes, b.column_indexes
      assert_equal a.affected_rows, b.affected_rows

      # Second round in case of mutation
      b = b.dup

      assert_equal a.column_types, b.column_types
      assert_equal a.columns, b.columns
      assert_equal a.rows, b.rows
      assert_equal a.column_indexes, b.column_indexes
      assert_equal a.affected_rows, b.affected_rows
    end

    test "column_types handles nil types in the column_types array" do
      values = [["1.1", "2.2"], ["3.3", "4.4"]]
      columns = ["col1", "col2"]
      types = [Type::Integer.new, nil]  # Deliberately nil type for col2
      result = Result.new(columns, values, types)

      assert_not_nil result.column_types["col1"]
      assert_not_nil result.column_types["col2"]

      assert_instance_of ActiveRecord::Type::Value, result.column_types["col2"]

      assert_nothing_raised do
        result.column_types["col2"].deserialize("test value")
      end
    end
  end
end
