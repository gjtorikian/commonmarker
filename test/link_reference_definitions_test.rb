# frozen_string_literal: true

require "test_helper"

class LinkReferenceDefinitionsTest < Minitest::Test
  MARKDOWN = <<~MARKDOWN
    [comrak]: https://comrak.ee "Comrak"

    See [comrak].
  MARKDOWN
  LEAVE = { parse: { leave_link_reference_definitions: true } }.freeze

  def test_definitions_are_removed_by_default
    doc = Commonmarker.parse(MARKDOWN)

    assert_equal([:document, :paragraph, :text, :link, :text, :text], doc.walk.map(&:type))
  end

  def test_leave_link_reference_definitions_option
    doc = Commonmarker.parse(MARKDOWN, options: LEAVE)

    assert_equal(
      [:document, :link_reference_definition, :paragraph, :text, :link, :text, :text],
      doc.walk.map(&:type),
    )
  end

  def test_definition_reports_its_label_url_title_and_position
    definition = Commonmarker.parse(MARKDOWN, options: LEAVE).first_child

    assert_equal("comrak", definition.label)
    assert_equal("https://comrak.ee", definition.url)
    assert_equal("Comrak", definition.title)
    assert_equal(
      { start_line: 1, start_column: 1, end_line: 1, end_column: 36 },
      definition.source_position,
    )
    assert_includes(definition.inspect, 'label="comrak", url="https://comrak.ee", title="Comrak"')
  end

  def test_definitions_are_left_out_of_html_and_written_back_as_commonmark
    doc = Commonmarker.parse(MARKDOWN, options: LEAVE)

    assert_equal("<p>See <a href=\"https://comrak.ee\" title=\"Comrak\">comrak</a>.</p>\n", doc.to_html)
    assert_equal(
      "[comrak]: https://comrak.ee \"Comrak\"\n\nSee [comrak](https://comrak.ee \"Comrak\").\n",
      doc.to_commonmark,
    )
  end

  def test_definition_can_be_changed
    doc = Commonmarker.parse(MARKDOWN, options: LEAVE)
    definition = doc.first_child

    definition.label = "Foo\n  Bar"
    definition.url = "https://example.com"
    definition.title = "Example"

    # whitespace in a label is collapsed, as it is when one is parsed
    assert_equal("Foo Bar", definition.label)
    assert_equal("foo bar", definition.normalized_label)
    assert_equal("[Foo Bar]: https://example.com \"Example\"\n", definition.to_commonmark)

    # links were resolved when the document was parsed, so they keep their destination
    assert_equal("<p>See <a href=\"https://comrak.ee\" title=\"Comrak\">comrak</a>.</p>\n", doc.to_html)
  end

  def test_can_build_a_definition
    doc = Commonmarker::Node.new(:document)
    doc.append_child(Commonmarker::Node.new(:link_reference_definition, label: "comrak", url: "https://comrak.ee", title: "Comrak"))
    doc.append_child(Commonmarker::Node.new(:link_reference_definition, label: "empty", url: ""))

    assert_equal("[comrak]: https://comrak.ee \"Comrak\"\n\n[empty]: <>\n", doc.to_commonmark)
    assert_equal("", doc.to_html)
  end

  def test_a_definition_needs_a_label_and_a_url
    err = assert_raises(ArgumentError) { Commonmarker::Node.new(:link_reference_definition, label: "comrak") }
    assert_equal("missing keyword: :url", err.message)
  end

  def test_label_is_only_for_definitions
    paragraph = Commonmarker::Node.new(:paragraph)
    definition = Commonmarker::Node.new(:link_reference_definition, label: "comrak", url: "https://comrak.ee")

    refute_respond_to(paragraph, :label)
    assert_respond_to(definition, :label)
    assert_respond_to(definition, :url)
    assert_respond_to(definition, :title)

    err = assert_raises(TypeError) { paragraph.label }
    assert_equal("node is not a link reference definition node", err.message)
  end

  def test_links_and_images_report_the_reference_they_were_resolved_through
    markdown = "[Foo]: /url\n\n[a][FOO] ![b][foo] [Foo] [c](/inline) <http://auto>\n"

    # the label is case-folded, and is there whether or not definitions are left in the tree
    [{}, LEAVE].each do |options|
      doc = Commonmarker.parse(markdown, options: options)
      links = doc.walk.select { |node| node.type == :link || node.type == :image }

      assert_equal(["foo", "foo", "foo", nil, nil], links.map(&:reference))
    end
  end

  def test_a_reference_matches_the_normalized_label_of_its_definition
    doc = Commonmarker.parse("[Foo  Bar]: /one\n[ẞ]: /two\n\n[a][FOO BAR] [b][SS]\n", options: LEAVE)
    definitions = doc.walk.select { |node| node.type == :link_reference_definition }
    links = doc.walk.select { |node| node.type == :link }

    assert_equal(["Foo Bar", "ẞ"], definitions.map(&:label))
    assert_equal(["foo bar", "ss"], definitions.map(&:normalized_label))
    assert_equal(definitions.map(&:normalized_label), links.map(&:reference))
    assert_equal(["/one", "/two"], links.map(&:url))
  end

  def test_normalized_label_is_read_only_and_only_for_definitions
    paragraph = Commonmarker::Node.new(:paragraph)
    definition = Commonmarker::Node.new(:link_reference_definition, label: "Comrak", url: "https://comrak.ee")

    refute_respond_to(paragraph, :normalized_label)
    assert_respond_to(definition, :normalized_label)
    refute_respond_to(definition, :normalized_label=)
    assert_equal("comrak", definition.normalized_label)

    err = assert_raises(TypeError) { paragraph.normalized_label }
    assert_equal("node is not a link reference definition node", err.message)
  end

  def test_reference_is_only_for_links_and_images
    paragraph = Commonmarker::Node.new(:paragraph)
    link = Commonmarker::Node.new(:link, url: "/url")

    refute_respond_to(paragraph, :reference)
    assert_respond_to(link, :reference)
    refute_respond_to(link, :reference=)
    assert_nil(link.reference)

    err = assert_raises(TypeError) { paragraph.reference }
    assert_equal("node is not an image or link node", err.message)
  end
end
