# frozen_string_literal: true

require "rbconfig"

module ActiveSupport
  module RustNative # :nodoc:
    AVAILABLE = if RUBY_ENGINE == "ruby" && ENV["RUST_NATIVE"] != "0"
      begin
        abi = RbConfig::CONFIG.values_at("ruby_version", "arch").join("/")
        require_relative "rust_native/#{abi}/rust_native"
        true
      rescue LoadError
        raise if ENV["RUST_NATIVE"] == "1"
        false
      end
    else
      false
    end
    private_constant :AVAILABLE

    def self.available?
      AVAILABLE && Ractor.current.equal?(Ractor.main)
    end
  end
end
