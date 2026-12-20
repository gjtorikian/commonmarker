# frozen_string_literal: true

require "pp"

class Commonmarker
  class Node
    module Inspect
      PP_INDENT_SIZE = 2

      def inspect
        PP.pp(self, +"", Float::INFINITY)
      end

      # @param printer [PrettyPrint] pp
      def pretty_print(printer)
        printer.group(PP_INDENT_SIZE, "#<#{self.class}(#{type}):", ">") do
          printer.breakable

          attrs = [
            :source_position,
            :string_content,
            :label,
            :url,
            :title,
            :header_level,
            :list_type,
            :list_start,
            :list_tight,
            :fence_info,
            :alert_type,
            :callout_type,
          ].filter_map do |name|
            [name, __send__(name)] if respond_to?(name)
          end

          printer.seplist(attrs) do |name, value|
            printer.text("#{name}=")
            printer.pp(value)
          end

          # Show each child's type rather than recursively pretty-printing
          # the full subtree. See GHSA-c4fj-h48v-9fxp: the tree walk, copy, and
          # teardown were all made iterative so deeply nested input cannot
          # overflow the native stack, but `printer.pp` on an array of Node
          # objects re-enters `pretty_print` once per nesting level and still
          # could. Collecting types keeps the output shallow and safe.
          if first_child
            printer.breakable
            children = []
            node = first_child
            while node
              children << node.type
              node = node.next_sibling
            end
            printer.text("children=")
            printer.pp(children)
          end
        end
      end
    end
  end
end
