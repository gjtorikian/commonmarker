# frozen_string_literal: true

# Released under the MIT License.
# Copyright, 2023, by Samuel Williams.

# require 'markly'
# require 'markly'

require "test_helper"

class NodeCreationTest < Minitest::Test
  def test_it_can_make_all_the_nodes
    node_types = [
      [:document],
      [:block_quote],
      [:footnote_definition, name: "footnote", total_references: 1],
      [:list, type: :bullet],
      [:list, type: :ordered, tight: true],
      [:item],
      [:item, type: :ordered, start: 3],
      [:description_list],
      [:description_item],
      [:description_term],
      [:description_details],
      [:code_block, fenced: true, closed: true],
      [:html_block],
      [:paragraph],
      [:heading, level: 1, setext: false, closed: true],
      [:thematic_break],
      [:table, alignments: [:left, :right], num_columns: 2, num_rows: 2, num_nonempty_cells: 0],
      [:table_row, header: false],
      [:table_cell],
      [:text, content: "wow"],
      [:taskitem],
      [:softbreak],
      [:linebreak],
      [:html_inline],
      [:emph],
      [:strong],
      [:strikethrough],
      [:superscript],
      [:link, url: "www.yetto.app/billy.png"],
      [:image, url: "www.yetto.app/billy.png"],
      [:link_reference_definition, label: "billy", url: "www.yetto.app/billy.png"],
      [:footnote_reference, name: "^1"],
      [:shortcode, code: "troll"],
      [:math, dollar_math: true, display_math: false, literal: "$a+b=2$"],
      [:multiline_block_quote, fence_length: 2, fence_offset: 0],
      [:escaped],
      [:wikilink, url: "www.yetto.app/billy.png"],
      [:raw],
      [:alert, type: :note],
      [:math_block, literal: "x = y"],
      [:callout, type: :tip],
      [:callout, type: :note, metadata: "meta", fold: :collapsed],
      [:callout_title],
      [:block_id, name: "abc123"],
      [:comment, literal: "hidden"],
      [:comment, literal: "hidden", multiline: true],
    ]
    node_types.each do |type, arguments|
      node = arguments.nil? ? Commonmarker::Node.new(type) : Commonmarker::Node.new(type, **arguments)

      assert_equal(type, node.type)
    end
  end

  def test_it_can_build_a_list_from_items
    document = Commonmarker::Node.new(:document)
    list = Commonmarker::Node.new(:list, type: :ordered, start: 3, tight: true)
    ["one", "two"].each do |content|
      paragraph = Commonmarker::Node.new(:paragraph)
      paragraph.append_child(Commonmarker::Node.new(:text, content: content))
      item = Commonmarker::Node.new(:item)
      item.append_child(paragraph)
      list.append_child(item)
    end
    document.append_child(list)

    assert_equal("3. one\n4. two\n", document.to_commonmark)
  end

  def test_a_list_needs_a_type_and_an_item_does_not
    error = assert_raises(ArgumentError) { Commonmarker::Node.new(:list) }

    assert_equal("missing keyword: :type", error.message)
    assert_equal(:item, Commonmarker::Node.new(:item).type)
    assert_raises(ArgumentError) { Commonmarker::Node.new(:item, type: :bar) }
  end

  def test_errors_reported
    node_types = [
      [:list, type: :bar],
      [:heading, level: "wow"],
    ]
    assert_raises(ArgumentError) do
      node_types.each do |type, arguments|
        node = arguments.empty? ? Commonmarker::Node.new(type) : Commonmarker::Node.new(type, **arguments)

        assert_equal(type, node.type)
      end
    end
  end
end
