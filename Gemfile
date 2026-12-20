# frozen_string_literal: true

source "https://rubygems.org/"

gemspec

gem "rake", "~> 13.0"
gem "rake-compiler", "~> 1.2"

group :debug do
  gem "amazing_print"
  gem "debug"
end

group :test do
  gem "minitest", "~> 5.6"
  gem "minitest-focus", "~> 1.1"
end

group :lint do
  # rubocop-sorbet pulls in sorbet-static, which has no Windows build; resolving
  # around it costs Bundler 15+ minutes there. Lint only runs on Linux anyway.
  gem "rubocop-standard", platforms: :ruby
end

group :benchmark do
  gem "benchmark-ips"
  gem "markly"
  gem "kramdown"
  gem "kramdown-parser-gfm"
  gem "redcarpet"
end
