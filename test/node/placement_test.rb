# frozen_string_literal: true

require "test_helper"

# comrak's formatters panic on some nodes that are not inside the node they
# belong in, and Ruby cannot rescue a panic. Rendering such a node raises
# instead.
class NodePlacementTest < Minitest::Test
  TABLE = { extension: { table: true } }.freeze
  DESCRIPTION_LISTS = { extension: { description_lists: true } }.freeze

  # Nodes that belong inside another node, the nodes they belong inside, and a
  # few that hold anything.
  NODES = [
    [:document],
    [:block_quote],
    [:paragraph],
    [:list, { type: :bullet }],
    [:item],
    [:taskitem],
    [:description_list],
    [:description_item],
    [:description_term],
    [:description_details],
    [:table, { alignments: [:left], num_columns: 1, num_rows: 1, num_nonempty_cells: 1 }],
    [:table_row, { header: true }],
    [:table_row, { header: false }],
    [:table_cell],
  ].freeze

  def test_item_outside_a_list_cannot_become_commonmark
    item = Commonmarker.parse("- one\n").first_child.first_child

    error = assert_raises(RuntimeError) { item.to_commonmark }

    assert_equal("cannot convert into commonmark: an item node must be the child of a list node", error.message)
    assert_equal("<li>\n<p>one</p>\n</li>\n", item.to_html)
  end

  def test_item_moved_out_of_its_list_cannot_become_commonmark
    document = Commonmarker.parse("- one\n")
    document.append_child(document.first_child.first_child)

    assert_raises(RuntimeError) { document.to_commonmark }
    assert_raises(RuntimeError) { Commonmarker.new.to_commonmark(document) }
  end

  def test_description_nodes_outside_their_list_cannot_become_commonmark
    list = Commonmarker.parse("term\n\n: details\n", options: DESCRIPTION_LISTS).first_child
    item = list.first_child

    error = assert_raises(RuntimeError) { item.to_commonmark }

    assert_equal(
      "cannot convert into commonmark: a description_item node must be the child of a description_list node",
      error.message,
    )

    error = assert_raises(RuntimeError) { item.last_child.to_commonmark }

    assert_equal(
      "cannot convert into commonmark: a description_details node must be the child of a description_item node",
      error.message,
    )
    assert_equal("term\n", item.first_child.to_commonmark)
    assert_equal("term\n\n: details\n", list.to_commonmark)
  end

  def test_table_cell_outside_a_table_cannot_become_html
    table = Commonmarker.parse("| a | b |\n| - | - |\n| c | d |\n", options: TABLE).first_child
    row = table.last_child

    [table.first_child, row, row.first_child].each do |node|
      error = assert_raises(RuntimeError) { node.to_html }

      assert_equal(
        "cannot convert into html: a table_cell node must be the child of a table_row node in a table node",
        error.message,
      )
    end

    assert_includes(table.to_html, "<td>c</td>")
  end

  def test_table_cell_outside_a_table_cannot_become_commonmark
    table = Commonmarker.parse("| a | b |\n| - | - |\n| c | d |\n", options: TABLE).first_child
    header = table.first_child
    row = table.last_child

    error = assert_raises(RuntimeError) { header.to_commonmark(options: TABLE) }

    assert_equal("cannot convert into commonmark: a table_header node must be the child of a table node", error.message)

    error = assert_raises(RuntimeError) { row.first_child.to_commonmark(options: TABLE) }

    assert_equal("cannot convert into commonmark: a table_cell node must be the child of a table_row node", error.message)

    # A row under the header needs nothing from the table.
    assert_equal("| c | d |\n", row.to_commonmark(options: TABLE))
    # Without the table extension, table nodes are passed over.
    assert_equal("a\n\nb\n", header.to_commonmark)
    assert_equal("| a | b |\n| --- | --- |\n| c | d |\n", table.to_commonmark(options: TABLE))
  end

  # A panic cannot be rescued, so one here ends the whole test run.
  def test_no_placement_ends_the_process
    renders = [:to_html, :to_commonmark].product([{}, TABLE])
    survived = 0

    NODES.product(NODES, NODES) do |specs|
      outer, middle, inner = specs.map { |type, arguments| Commonmarker::Node.new(type, **arguments.to_h) }
      inner.append_child(Commonmarker::Node.new(:text, content: "x"))
      middle.append_child(inner)
      outer.append_child(middle)

      renders.each do |renderer, options|
        outer.public_send(renderer, options: options)
      rescue RuntimeError => e
        assert_match(/\Acannot convert into (html|commonmark): an? \w+ node must be the child of /, e.message)
      ensure
        survived += 1
      end
    end

    assert_equal((NODES.size**3) * renders.size, survived)
  end
end
