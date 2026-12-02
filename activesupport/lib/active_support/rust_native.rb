# frozen_string_literal: true

require "rbconfig"

module ActiveSupport
  module RustNative # :nodoc:
    begin
      abi = RbConfig::CONFIG.values_at("ruby_version", "arch").join("/")
      checkout_extension = "rust_native/#{abi}/rust_native.#{RbConfig::CONFIG.fetch('DLEXT')}"
      if File.file?(File.expand_path(checkout_extension, __dir__))
        require_relative checkout_extension
      else
        extension = "active_support/rust_native/rust_native"
        begin
          require extension
        rescue LoadError => error
          # Older RubyGems versions install Cargo extensions at the root of extension_dir.
          spec = Gem.loaded_specs["activesupport"] if defined?(Gem)
          raise unless spec && error.path == extension

          require File.join(spec.extension_dir, "rust_native")
        end
      end
    rescue LoadError => error
      raise LoadError, "rust_native requires its compiled Rust extension. Build it with bin/rust_native_build in a local checkout, or reinstall the gem with Cargo and libclang available. #{error.message}"
    end

    def self.available?
      Ractor.current.equal?(Ractor.main)
    end
  end
end
