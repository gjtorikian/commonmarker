use std::sync::LazyLock;

use magnus::value::ReprValue;
use magnus::TryConvert;
use magnus::{r_hash::ForEach, Error, RHash, Ruby, Symbol, Value};

use crate::nesting::DEFAULT_MAX_NESTING_DEPTH;

/// Commonmarker's defaults are comrak's
/// A `nil` option value also means "the default", so the two never disagree.
pub static DEFAULT_OPTIONS: LazyLock<comrak::Options> = LazyLock::new(comrak::Options::default);

const PARSE: &str = "parse";
const RENDER: &str = "render";
const EXTENSION: &str = "extension";

const PARSE_SMART: &str = "smart";
const PARSE_DEFAULT_INFO_STRING: &str = "default_info_string";
const PARSE_RELAXED_TASKLIST_MATCHING: &str = "relaxed_tasklist_matching";
const PARSE_RELAXED_AUTOLINKS: &str = "relaxed_autolinks";
const PARSE_LEAVE_FOOTNOTE_DEFINITIONS: &str = "leave_footnote_definitions";
const PARSE_IGNORE_SETEXT: &str = "ignore_setext";
const PARSE_SOURCEPOS_CHARS: &str = "sourcepos_chars";
const PARSE_MAX_NESTING_DEPTH: &str = "max_nesting_depth";
const PARSE_TASKLIST_IN_TABLE: &str = "tasklist_in_table";
const PARSE_ESCAPED_CHAR_SPANS: &str = "escaped_char_spans";

const RENDER_HARDBREAKS: &str = "hardbreaks";
const RENDER_GITHUB_PRE_LANG: &str = "github_pre_lang";
const RENDER_FULL_INFO_STRING: &str = "full_info_string";
const RENDER_WIDTH: &str = "width";
const RENDER_UNSAFE: &str = "unsafe";
const RENDER_ESCAPE: &str = "escape";
const RENDER_SOURCEPOS: &str = "sourcepos";
const RENDER_ESCAPED_CHAR_SPANS: &str = "escaped_char_spans";
const RENDER_IGNORE_EMPTY_LINKS: &str = "ignore_empty_links";
const RENDER_GFM_QUIRKS: &str = "gfm_quirks";
const RENDER_PREFER_FENCED: &str = "prefer_fenced";
const RENDER_TASKLIST_CLASSES: &str = "tasklist_classes";
const RENDER_COMPACT_HTML: &str = "compact_html";
const RENDER_ALERT_STYLE: &str = "alert_style";
const RENDER_LIST_STYLE: &str = "list_style";
const RENDER_FIGURE_WITH_CAPTION: &str = "figure_with_caption";
const RENDER_OL_WIDTH: &str = "ol_width";
const RENDER_EXPERIMENTAL_MINIMIZE_COMMONMARK: &str = "experimental_minimize_commonmark";
const RENDER_ATTRIBUTES: &str = "attributes";

/// The Symbols `alert_style` accepts.
const ALERT_STYLES: &[&str] = &["specific", "semantic"];
/// The Symbols `list_style` accepts.
const LIST_STYLES: &[&str] = &["dash", "plus", "star"];

const EXTENSION_STRIKETHROUGH: &str = "strikethrough";
const EXTENSION_TABLE: &str = "table";
const EXTENSION_AUTOLINK: &str = "autolink";
const EXTENSION_TASKLIST: &str = "tasklist";
const EXTENSION_SUPERSCRIPT: &str = "superscript";
const EXTENSION_HEADER_IDS: &str = "header_ids";
const EXTENSION_HEADER_ID_PREFIX_IN_HREF: &str = "header_id_prefix_in_href";
const EXTENSION_FOOTNOTES: &str = "footnotes";
const EXTENSION_INLINE_FOOTNOTES: &str = "inline_footnotes";
const EXTENSION_DESCRIPTION_LISTS: &str = "description_lists";
const EXTENSION_FRONT_MATTER_DELIMITER: &str = "front_matter_delimiter";
const EXTENSION_MULTILINE_BLOCK_QUOTES: &str = "multiline_block_quotes";
const EXTENSION_MATH_DOLLARS: &str = "math_dollars";
const EXTENSION_MATH_CODE: &str = "math_code";
const EXTENSION_MATH_LATEX: &str = "math_latex";
const EXTENSION_SHORTCODES: &str = "shortcodes";
const EXTENSION_WIKILINKS_TITLE_AFTER_PIPE: &str = "wikilinks_title_after_pipe";
const EXTENSION_WIKILINKS_TITLE_BEFORE_PIPE: &str = "wikilinks_title_before_pipe";
const EXTENSION_UNDERLINE: &str = "underline";
const EXTENSION_SPOILER: &str = "spoiler";
const EXTENSION_GREENTEXT: &str = "greentext";
const EXTENSION_SUBSCRIPT: &str = "subscript";
const EXTENSION_SUBTEXT: &str = "subtext";
const EXTENSION_ALERTS: &str = "alerts";
const EXTENSION_CJK_FRIENDLY_EMPHASIS: &str = "cjk_friendly_emphasis";
const EXTENSION_HIGHLIGHT: &str = "highlight";
const EXTENSION_INSERT: &str = "insert";
const EXTENSION_BLOCK_DIRECTIVE: &str = "block_directive";
const EXTENSION_MATH_DOLLARS_BLOCK: &str = "math_dollars_block";
const EXTENSION_WIKILINKS_IGNORE_EMBEDS: &str = "wikilinks_ignore_embeds";
const EXTENSION_OFM_CALLOUTS: &str = "ofm_callouts";
const EXTENSION_OFM_COMMENTS: &str = "ofm_comments";
const EXTENSION_OFM_BLOCK_IDS: &str = "ofm_block_ids";
const EXTENSION_HEADER_ATTRIBUTES: &str = "header_attributes";
const EXTENSION_FENCED_CODE_ATTRIBUTES: &str = "fenced_code_attributes";
const EXTENSION_INLINE_CODE_ATTRIBUTES: &str = "inline_code_attributes";
const EXTENSION_LINK_ATTRIBUTES: &str = "link_attributes";

/// Applies a validated option: on `Ok` sets the field, on `Err` records the
/// error in `error` and stops iteration. Expands inside an `RHash::foreach`
/// closure; pass the closure's `error` local as the first argument.
macro_rules! opt {
    ($error:expr, $field:expr, $result:expr) => {
        match $result {
            Ok(v) => $field = v,
            Err(e) => {
                *$error = Some(e);
                return Ok(ForEach::Stop);
            }
        }
    };
}

/// Validates a boolean option value.
/// Returns the value if valid (true or false), default_for_nil if nil, Err if invalid type.
fn validate_bool(
    ruby: &Ruby,
    value: Value,
    key: &str,
    category: &str,
    default_for_nil: bool,
) -> Result<bool, Error> {
    if value.is_nil() {
        return Ok(default_for_nil);
    }
    // Strictly check for TrueClass or FalseClass, reject other types
    let class_name = crate::utils::get_classname(value);
    match class_name.as_ref() {
        "TrueClass" => Ok(true),
        "FalseClass" => Ok(false),
        _ => Err(Error::new(
            ruby.exception_type_error(),
            format!(
                "{} option `{}` must be Boolean; got {}",
                category,
                format_args!(":{}", key),
                class_name
            ),
        )),
    }
}

/// Validates a non-negative integer option value.
/// Returns the value if valid, default_for_nil if nil, Err if invalid type or negative.
fn validate_usize(
    ruby: &Ruby,
    value: Value,
    key: &str,
    category: &str,
    default_for_nil: usize,
) -> Result<usize, Error> {
    if value.is_nil() {
        return Ok(default_for_nil);
    }
    let n: i64 = TryConvert::try_convert(value).map_err(|_| {
        Error::new(
            ruby.exception_type_error(),
            format!(
                "{} option `{}` must be Integer; got {}",
                category,
                format_args!(":{}", key),
                crate::utils::get_classname(value)
            ),
        )
    })?;
    usize::try_from(n).map_err(|_| {
        Error::new(
            ruby.exception_arg_error(),
            format!(
                "{} option `{}` must be a non-negative Integer; got {}",
                category,
                format_args!(":{}", key),
                n
            ),
        )
    })
}

/// Validates an optional string option value (for Option<String> fields).
/// nil means None (disable the feature), valid string means Some(string).
fn validate_optional_string(
    ruby: &Ruby,
    value: Value,
    key: &str,
    category: &str,
) -> Result<Option<String>, Error> {
    if value.is_nil() {
        return Ok(None); // nil means disable the feature
    }
    let s: String = TryConvert::try_convert(value).map_err(|_| {
        Error::new(
            ruby.exception_type_error(),
            format!(
                "{} option `{}` must be String; got {}",
                category,
                format_args!(":{}", key),
                crate::utils::get_classname(value)
            ),
        )
    })?;
    Ok(Some(s))
}

/// Validates an option that takes one of a fixed set of Symbols (for enum-like
/// fields such as `list_style`). nil means "keep the default". Returns the
/// matched name, or Err if the value is not a Symbol or is not one of
/// `allowed`.
fn validate_enum(
    ruby: &Ruby,
    value: Value,
    key: &str,
    category: &str,
    allowed: &[&str],
) -> Result<Option<String>, Error> {
    if value.is_nil() {
        return Ok(None);
    }
    let Some(symbol) = Symbol::from_value(value) else {
        return Err(Error::new(
            ruby.exception_type_error(),
            format!(
                "{} option `{}` must be Symbol; got {}",
                category,
                format_args!(":{}", key),
                crate::utils::get_classname(value)
            ),
        ));
    };
    let name = symbol.name()?.into_owned();
    if allowed.contains(&name.as_str()) {
        return Ok(Some(name));
    }
    Err(Error::new(
        ruby.exception_arg_error(),
        format!(
            "{} option `{}` must be one of {}; got :{}",
            category,
            format_args!(":{}", key),
            allowed
                .iter()
                .map(|a| format!(":{a}"))
                .collect::<Vec<_>>()
                .join(", "),
            name
        ),
    ))
}

/// The options Commonmarker accepts: comrak's own, plus `max_nesting_depth`,
/// which Commonmarker enforces itself (see `crate::nesting`).
pub struct Options {
    pub comrak: comrak::Options<'static>,
    pub max_nesting_depth: usize,
}

impl Options {
    /// comrak's defaults, plus Commonmarker's own nesting limit.
    fn defaults() -> Self {
        Options {
            comrak: DEFAULT_OPTIONS.clone(),
            max_nesting_depth: DEFAULT_MAX_NESTING_DEPTH,
        }
    }
}

/// Formats and validates options from Ruby, merging with defaults.
/// Accepts Option<Value> and returns Options.
///
/// Logic:
/// - If no options: use DEFAULT_OPTIONS (comrak's defaults)
/// - If options provided but category absent: use DEFAULT_OPTIONS for that category
/// - If category provided: start with the defaults, apply non-nil values from user
///   (nil values mean "keep default for this field")
pub fn format_options(ruby: &Ruby, rb_options: Option<Value>) -> Result<Options, Error> {
    let rb_options = match rb_options {
        None => return Ok(Options::defaults()),
        Some(v) if v.is_nil() => return Ok(Options::defaults()),
        Some(v) => v,
    };

    let options_hash: RHash = TryConvert::try_convert(rb_options).map_err(|_| {
        Error::new(
            ruby.exception_type_error(),
            format!(
                "options must be a Hash; got {}",
                crate::utils::get_classname(rb_options)
            ),
        )
    })?;

    if options_hash.is_empty() {
        return Ok(Options::defaults());
    }

    // Start with the defaults
    let mut options = Options::defaults();

    // Process parse options
    match options_hash.get(ruby.to_symbol(PARSE)) {
        None => {
            // Category not provided, keep the defaults (already set)
        }
        Some(parse_value) if parse_value.is_nil() => {
            // Category explicitly nil, keep the defaults (already set)
        }
        Some(parse_value) => {
            // Category provided, apply user values over the defaults
            let parse_hash: RHash = TryConvert::try_convert(parse_value).map_err(|_| {
                Error::new(
                    ruby.exception_type_error(),
                    format!(
                        "parse options must be a Hash; got {}",
                        crate::utils::get_classname(parse_value)
                    ),
                )
            })?;
            iterate_parse_options_with_validation(
                ruby,
                &mut options.comrak.parse,
                &mut options.max_nesting_depth,
                parse_hash,
            )?;
        }
    }

    // Process render options
    match options_hash.get(ruby.to_symbol(RENDER)) {
        None => {
            // Keep the defaults (already set)
        }
        Some(render_value) if render_value.is_nil() => {
            // Category explicitly nil, keep the defaults (already set)
        }
        Some(render_value) => {
            let render_hash: RHash = TryConvert::try_convert(render_value).map_err(|_| {
                Error::new(
                    ruby.exception_type_error(),
                    format!(
                        "render options must be a Hash; got {}",
                        crate::utils::get_classname(render_value)
                    ),
                )
            })?;
            iterate_render_options_with_validation(ruby, &mut options.comrak.render, render_hash)?;
        }
    }

    // Process extension options
    match options_hash.get(ruby.to_symbol(EXTENSION)) {
        None => {
            // Keep the defaults (already set)
        }
        Some(extension_value) if extension_value.is_nil() => {
            // Category explicitly nil, keep the defaults (already set)
        }
        Some(extension_value) => {
            let extension_hash: RHash = TryConvert::try_convert(extension_value).map_err(|_| {
                Error::new(
                    ruby.exception_type_error(),
                    format!(
                        "extension options must be a Hash; got {}",
                        crate::utils::get_classname(extension_value)
                    ),
                )
            })?;
            iterate_extension_options_with_validation(
                ruby,
                &mut options.comrak.extension,
                extension_hash,
            )?;
        }
    }

    Ok(options)
}

fn iterate_parse_options_with_validation(
    ruby: &Ruby,
    comrak_options: &mut comrak::options::Parse,
    max_nesting_depth: &mut usize,
    options_hash: RHash,
) -> Result<(), Error> {
    let mut error: Option<Error> = None;
    let defaults = &DEFAULT_OPTIONS.parse;

    options_hash
        .foreach(|key: Symbol, value: Value| {
            match key.name()?.as_ref() {
                PARSE_SMART => opt!(
                    &mut error,
                    comrak_options.smart,
                    validate_bool(ruby, value, PARSE_SMART, "parse", defaults.smart)
                ),
                PARSE_DEFAULT_INFO_STRING => opt!(
                    &mut error,
                    comrak_options.default_info_string,
                    validate_optional_string(ruby, value, PARSE_DEFAULT_INFO_STRING, "parse")
                ),
                PARSE_RELAXED_TASKLIST_MATCHING => opt!(
                    &mut error,
                    comrak_options.relaxed_tasklist_matching,
                    validate_bool(
                        ruby,
                        value,
                        PARSE_RELAXED_TASKLIST_MATCHING,
                        "parse",
                        defaults.relaxed_tasklist_matching,
                    )
                ),
                PARSE_IGNORE_SETEXT => opt!(
                    &mut error,
                    comrak_options.ignore_setext,
                    validate_bool(
                        ruby,
                        value,
                        PARSE_IGNORE_SETEXT,
                        "parse",
                        defaults.ignore_setext,
                    )
                ),
                PARSE_RELAXED_AUTOLINKS => opt!(
                    &mut error,
                    comrak_options.relaxed_autolinks,
                    validate_bool(
                        ruby,
                        value,
                        PARSE_RELAXED_AUTOLINKS,
                        "parse",
                        defaults.relaxed_autolinks,
                    )
                ),
                PARSE_LEAVE_FOOTNOTE_DEFINITIONS => opt!(
                    &mut error,
                    comrak_options.leave_footnote_definitions,
                    validate_bool(
                        ruby,
                        value,
                        PARSE_LEAVE_FOOTNOTE_DEFINITIONS,
                        "parse",
                        defaults.leave_footnote_definitions,
                    )
                ),
                PARSE_SOURCEPOS_CHARS => opt!(
                    &mut error,
                    comrak_options.sourcepos_chars,
                    validate_bool(
                        ruby,
                        value,
                        PARSE_SOURCEPOS_CHARS,
                        "parse",
                        defaults.sourcepos_chars,
                    )
                ),
                PARSE_MAX_NESTING_DEPTH => opt!(
                    &mut error,
                    *max_nesting_depth,
                    validate_usize(
                        ruby,
                        value,
                        PARSE_MAX_NESTING_DEPTH,
                        "parse",
                        DEFAULT_MAX_NESTING_DEPTH,
                    )
                ),
                PARSE_TASKLIST_IN_TABLE => opt!(
                    &mut error,
                    comrak_options.tasklist_in_table,
                    validate_bool(
                        ruby,
                        value,
                        PARSE_TASKLIST_IN_TABLE,
                        "parse",
                        defaults.tasklist_in_table,
                    )
                ),
                PARSE_ESCAPED_CHAR_SPANS => opt!(
                    &mut error,
                    comrak_options.escaped_char_spans,
                    validate_bool(
                        ruby,
                        value,
                        PARSE_ESCAPED_CHAR_SPANS,
                        "parse",
                        defaults.escaped_char_spans,
                    )
                ),
                _ => {}
            }
            Ok(ForEach::Continue)
        })
        .unwrap();

    match error {
        Some(e) => Err(e),
        None => Ok(()),
    }
}

fn iterate_render_options_with_validation(
    ruby: &Ruby,
    comrak_options: &mut comrak::options::Render,
    options_hash: RHash,
) -> Result<(), Error> {
    let mut error: Option<Error> = None;
    let defaults = &DEFAULT_OPTIONS.render;

    options_hash
        .foreach(|key: Symbol, value: Value| {
            match key.name()?.as_ref() {
                RENDER_HARDBREAKS => opt!(
                    &mut error,
                    comrak_options.hardbreaks,
                    validate_bool(
                        ruby,
                        value,
                        RENDER_HARDBREAKS,
                        "render",
                        defaults.hardbreaks,
                    )
                ),
                RENDER_GITHUB_PRE_LANG => opt!(
                    &mut error,
                    comrak_options.github_pre_lang,
                    validate_bool(
                        ruby,
                        value,
                        RENDER_GITHUB_PRE_LANG,
                        "render",
                        defaults.github_pre_lang,
                    )
                ),
                RENDER_FULL_INFO_STRING => opt!(
                    &mut error,
                    comrak_options.full_info_string,
                    validate_bool(
                        ruby,
                        value,
                        RENDER_FULL_INFO_STRING,
                        "render",
                        defaults.full_info_string,
                    )
                ),
                RENDER_WIDTH => opt!(
                    &mut error,
                    comrak_options.width,
                    validate_usize(ruby, value, RENDER_WIDTH, "render", defaults.width)
                ),
                RENDER_UNSAFE => opt!(
                    &mut error,
                    comrak_options.r#unsafe,
                    validate_bool(ruby, value, RENDER_UNSAFE, "render", defaults.r#unsafe)
                ),
                RENDER_ESCAPE => opt!(
                    &mut error,
                    comrak_options.escape,
                    validate_bool(ruby, value, RENDER_ESCAPE, "render", defaults.escape)
                ),
                RENDER_SOURCEPOS => opt!(
                    &mut error,
                    comrak_options.sourcepos,
                    validate_bool(ruby, value, RENDER_SOURCEPOS, "render", defaults.sourcepos)
                ),
                RENDER_ESCAPED_CHAR_SPANS => opt!(
                    &mut error,
                    comrak_options.escaped_char_spans,
                    validate_bool(
                        ruby,
                        value,
                        RENDER_ESCAPED_CHAR_SPANS,
                        "render",
                        defaults.escaped_char_spans,
                    )
                ),
                RENDER_IGNORE_EMPTY_LINKS => opt!(
                    &mut error,
                    comrak_options.ignore_empty_links,
                    validate_bool(
                        ruby,
                        value,
                        RENDER_IGNORE_EMPTY_LINKS,
                        "render",
                        defaults.ignore_empty_links,
                    )
                ),
                RENDER_GFM_QUIRKS => opt!(
                    &mut error,
                    comrak_options.gfm_quirks,
                    validate_bool(
                        ruby,
                        value,
                        RENDER_GFM_QUIRKS,
                        "render",
                        defaults.gfm_quirks,
                    )
                ),
                RENDER_PREFER_FENCED => opt!(
                    &mut error,
                    comrak_options.prefer_fenced,
                    validate_bool(
                        ruby,
                        value,
                        RENDER_PREFER_FENCED,
                        "render",
                        defaults.prefer_fenced,
                    )
                ),
                RENDER_TASKLIST_CLASSES => opt!(
                    &mut error,
                    comrak_options.tasklist_classes,
                    validate_bool(
                        ruby,
                        value,
                        RENDER_TASKLIST_CLASSES,
                        "render",
                        defaults.tasklist_classes,
                    )
                ),
                RENDER_COMPACT_HTML => opt!(
                    &mut error,
                    comrak_options.compact_html,
                    validate_bool(
                        ruby,
                        value,
                        RENDER_COMPACT_HTML,
                        "render",
                        defaults.compact_html,
                    )
                ),
                RENDER_ALERT_STYLE => {
                    match validate_enum(ruby, value, RENDER_ALERT_STYLE, "render", ALERT_STYLES) {
                        Ok(v) => {
                            comrak_options.alert_style = match v.as_deref() {
                                Some("semantic") => comrak::options::AlertStyleType::Semantic,
                                Some(_) => comrak::options::AlertStyleType::Specific,
                                None => defaults.alert_style,
                            }
                        }
                        Err(e) => {
                            error = Some(e);
                            return Ok(ForEach::Stop);
                        }
                    }
                }
                RENDER_LIST_STYLE => {
                    match validate_enum(ruby, value, RENDER_LIST_STYLE, "render", LIST_STYLES) {
                        Ok(v) => {
                            comrak_options.list_style = match v.as_deref() {
                                Some("plus") => comrak::options::ListStyleType::Plus,
                                Some("star") => comrak::options::ListStyleType::Star,
                                Some(_) => comrak::options::ListStyleType::Dash,
                                None => defaults.list_style,
                            }
                        }
                        Err(e) => {
                            error = Some(e);
                            return Ok(ForEach::Stop);
                        }
                    }
                }
                RENDER_FIGURE_WITH_CAPTION => opt!(
                    &mut error,
                    comrak_options.figure_with_caption,
                    validate_bool(
                        ruby,
                        value,
                        RENDER_FIGURE_WITH_CAPTION,
                        "render",
                        defaults.figure_with_caption,
                    )
                ),
                RENDER_OL_WIDTH => opt!(
                    &mut error,
                    comrak_options.ol_width,
                    validate_usize(ruby, value, RENDER_OL_WIDTH, "render", defaults.ol_width)
                ),
                RENDER_EXPERIMENTAL_MINIMIZE_COMMONMARK => opt!(
                    &mut error,
                    comrak_options.experimental_minimize_commonmark,
                    validate_bool(
                        ruby,
                        value,
                        RENDER_EXPERIMENTAL_MINIMIZE_COMMONMARK,
                        "render",
                        defaults.experimental_minimize_commonmark,
                    )
                ),
                RENDER_ATTRIBUTES => opt!(
                    &mut error,
                    comrak_options.attributes,
                    validate_bool(
                        ruby,
                        value,
                        RENDER_ATTRIBUTES,
                        "render",
                        defaults.attributes,
                    )
                ),
                _ => {}
            }
            Ok(ForEach::Continue)
        })
        .unwrap();

    match error {
        Some(e) => Err(e),
        None => Ok(()),
    }
}

fn iterate_extension_options_with_validation(
    ruby: &Ruby,
    comrak_options: &mut comrak::options::Extension,
    options_hash: RHash,
) -> Result<(), Error> {
    let mut error: Option<Error> = None;
    let defaults = &DEFAULT_OPTIONS.extension;

    options_hash
        .foreach(|key: Symbol, value: Value| {
            match key.name()?.as_ref() {
                EXTENSION_STRIKETHROUGH => opt!(
                    &mut error,
                    comrak_options.strikethrough,
                    validate_bool(
                        ruby,
                        value,
                        EXTENSION_STRIKETHROUGH,
                        "extension",
                        defaults.strikethrough,
                    )
                ),
                EXTENSION_TABLE => opt!(
                    &mut error,
                    comrak_options.table,
                    validate_bool(ruby, value, EXTENSION_TABLE, "extension", defaults.table)
                ),
                EXTENSION_AUTOLINK => opt!(
                    &mut error,
                    comrak_options.autolink,
                    validate_bool(
                        ruby,
                        value,
                        EXTENSION_AUTOLINK,
                        "extension",
                        defaults.autolink,
                    )
                ),
                EXTENSION_TASKLIST => opt!(
                    &mut error,
                    comrak_options.tasklist,
                    validate_bool(
                        ruby,
                        value,
                        EXTENSION_TASKLIST,
                        "extension",
                        defaults.tasklist,
                    )
                ),
                EXTENSION_SUPERSCRIPT => opt!(
                    &mut error,
                    comrak_options.superscript,
                    validate_bool(
                        ruby,
                        value,
                        EXTENSION_SUPERSCRIPT,
                        "extension",
                        defaults.superscript,
                    )
                ),
                EXTENSION_HEADER_IDS => opt!(
                    &mut error,
                    comrak_options.header_id_prefix,
                    validate_optional_string(ruby, value, EXTENSION_HEADER_IDS, "extension")
                ),
                EXTENSION_HEADER_ID_PREFIX_IN_HREF => opt!(
                    &mut error,
                    comrak_options.header_id_prefix_in_href,
                    validate_bool(
                        ruby,
                        value,
                        EXTENSION_HEADER_ID_PREFIX_IN_HREF,
                        "extension",
                        defaults.header_id_prefix_in_href,
                    )
                ),
                EXTENSION_FOOTNOTES => opt!(
                    &mut error,
                    comrak_options.footnotes,
                    validate_bool(
                        ruby,
                        value,
                        EXTENSION_FOOTNOTES,
                        "extension",
                        defaults.footnotes,
                    )
                ),
                EXTENSION_INLINE_FOOTNOTES => opt!(
                    &mut error,
                    comrak_options.inline_footnotes,
                    validate_bool(
                        ruby,
                        value,
                        EXTENSION_INLINE_FOOTNOTES,
                        "extension",
                        defaults.inline_footnotes,
                    )
                ),
                EXTENSION_DESCRIPTION_LISTS => opt!(
                    &mut error,
                    comrak_options.description_lists,
                    validate_bool(
                        ruby,
                        value,
                        EXTENSION_DESCRIPTION_LISTS,
                        "extension",
                        defaults.description_lists,
                    )
                ),
                EXTENSION_FRONT_MATTER_DELIMITER => opt!(
                    &mut error,
                    comrak_options.front_matter_delimiter,
                    validate_optional_string(
                        ruby,
                        value,
                        EXTENSION_FRONT_MATTER_DELIMITER,
                        "extension",
                    )
                ),
                EXTENSION_MULTILINE_BLOCK_QUOTES => opt!(
                    &mut error,
                    comrak_options.multiline_block_quotes,
                    validate_bool(
                        ruby,
                        value,
                        EXTENSION_MULTILINE_BLOCK_QUOTES,
                        "extension",
                        defaults.multiline_block_quotes,
                    )
                ),
                EXTENSION_MATH_DOLLARS => opt!(
                    &mut error,
                    comrak_options.math_dollars,
                    validate_bool(
                        ruby,
                        value,
                        EXTENSION_MATH_DOLLARS,
                        "extension",
                        defaults.math_dollars,
                    )
                ),
                EXTENSION_MATH_CODE => opt!(
                    &mut error,
                    comrak_options.math_code,
                    validate_bool(
                        ruby,
                        value,
                        EXTENSION_MATH_CODE,
                        "extension",
                        defaults.math_code,
                    )
                ),
                EXTENSION_MATH_LATEX => opt!(
                    &mut error,
                    comrak_options.math_latex,
                    validate_bool(
                        ruby,
                        value,
                        EXTENSION_MATH_LATEX,
                        "extension",
                        defaults.math_latex,
                    )
                ),
                EXTENSION_SHORTCODES => opt!(
                    &mut error,
                    comrak_options.shortcodes,
                    validate_bool(
                        ruby,
                        value,
                        EXTENSION_SHORTCODES,
                        "extension",
                        defaults.shortcodes,
                    )
                ),
                EXTENSION_WIKILINKS_TITLE_AFTER_PIPE => opt!(
                    &mut error,
                    comrak_options.wikilinks_title_after_pipe,
                    validate_bool(
                        ruby,
                        value,
                        EXTENSION_WIKILINKS_TITLE_AFTER_PIPE,
                        "extension",
                        defaults.wikilinks_title_after_pipe,
                    )
                ),
                EXTENSION_WIKILINKS_TITLE_BEFORE_PIPE => opt!(
                    &mut error,
                    comrak_options.wikilinks_title_before_pipe,
                    validate_bool(
                        ruby,
                        value,
                        EXTENSION_WIKILINKS_TITLE_BEFORE_PIPE,
                        "extension",
                        defaults.wikilinks_title_before_pipe,
                    )
                ),
                EXTENSION_UNDERLINE => opt!(
                    &mut error,
                    comrak_options.underline,
                    validate_bool(
                        ruby,
                        value,
                        EXTENSION_UNDERLINE,
                        "extension",
                        defaults.underline,
                    )
                ),
                EXTENSION_SPOILER => opt!(
                    &mut error,
                    comrak_options.spoiler,
                    validate_bool(
                        ruby,
                        value,
                        EXTENSION_SPOILER,
                        "extension",
                        defaults.spoiler,
                    )
                ),
                EXTENSION_GREENTEXT => opt!(
                    &mut error,
                    comrak_options.greentext,
                    validate_bool(
                        ruby,
                        value,
                        EXTENSION_GREENTEXT,
                        "extension",
                        defaults.greentext,
                    )
                ),
                EXTENSION_SUBSCRIPT => opt!(
                    &mut error,
                    comrak_options.subscript,
                    validate_bool(
                        ruby,
                        value,
                        EXTENSION_SUBSCRIPT,
                        "extension",
                        defaults.subscript,
                    )
                ),
                EXTENSION_SUBTEXT => opt!(
                    &mut error,
                    comrak_options.subtext,
                    validate_bool(
                        ruby,
                        value,
                        EXTENSION_SUBTEXT,
                        "extension",
                        defaults.subtext,
                    )
                ),
                EXTENSION_ALERTS => opt!(
                    &mut error,
                    comrak_options.alerts,
                    validate_bool(ruby, value, EXTENSION_ALERTS, "extension", defaults.alerts)
                ),
                EXTENSION_CJK_FRIENDLY_EMPHASIS => opt!(
                    &mut error,
                    comrak_options.cjk_friendly_emphasis,
                    validate_bool(
                        ruby,
                        value,
                        EXTENSION_CJK_FRIENDLY_EMPHASIS,
                        "extension",
                        defaults.cjk_friendly_emphasis,
                    )
                ),
                EXTENSION_HIGHLIGHT => opt!(
                    &mut error,
                    comrak_options.highlight,
                    validate_bool(
                        ruby,
                        value,
                        EXTENSION_HIGHLIGHT,
                        "extension",
                        defaults.highlight,
                    )
                ),
                EXTENSION_INSERT => opt!(
                    &mut error,
                    comrak_options.insert,
                    validate_bool(ruby, value, EXTENSION_INSERT, "extension", defaults.insert)
                ),
                EXTENSION_BLOCK_DIRECTIVE => opt!(
                    &mut error,
                    comrak_options.block_directive,
                    validate_bool(
                        ruby,
                        value,
                        EXTENSION_BLOCK_DIRECTIVE,
                        "extension",
                        defaults.block_directive,
                    )
                ),
                EXTENSION_MATH_DOLLARS_BLOCK => opt!(
                    &mut error,
                    comrak_options.math_dollars_block,
                    validate_bool(
                        ruby,
                        value,
                        EXTENSION_MATH_DOLLARS_BLOCK,
                        "extension",
                        defaults.math_dollars_block,
                    )
                ),
                EXTENSION_WIKILINKS_IGNORE_EMBEDS => opt!(
                    &mut error,
                    comrak_options.wikilinks_ignore_embeds,
                    validate_bool(
                        ruby,
                        value,
                        EXTENSION_WIKILINKS_IGNORE_EMBEDS,
                        "extension",
                        defaults.wikilinks_ignore_embeds,
                    )
                ),
                EXTENSION_OFM_CALLOUTS => opt!(
                    &mut error,
                    comrak_options.ofm_callouts,
                    validate_bool(
                        ruby,
                        value,
                        EXTENSION_OFM_CALLOUTS,
                        "extension",
                        defaults.ofm_callouts,
                    )
                ),
                EXTENSION_OFM_COMMENTS => opt!(
                    &mut error,
                    comrak_options.ofm_comments,
                    validate_bool(
                        ruby,
                        value,
                        EXTENSION_OFM_COMMENTS,
                        "extension",
                        defaults.ofm_comments,
                    )
                ),
                EXTENSION_OFM_BLOCK_IDS => opt!(
                    &mut error,
                    comrak_options.ofm_block_ids,
                    validate_bool(
                        ruby,
                        value,
                        EXTENSION_OFM_BLOCK_IDS,
                        "extension",
                        defaults.ofm_block_ids,
                    )
                ),
                EXTENSION_HEADER_ATTRIBUTES => opt!(
                    &mut error,
                    comrak_options.header_attributes,
                    validate_bool(
                        ruby,
                        value,
                        EXTENSION_HEADER_ATTRIBUTES,
                        "extension",
                        defaults.header_attributes,
                    )
                ),
                EXTENSION_FENCED_CODE_ATTRIBUTES => opt!(
                    &mut error,
                    comrak_options.fenced_code_attributes,
                    validate_bool(
                        ruby,
                        value,
                        EXTENSION_FENCED_CODE_ATTRIBUTES,
                        "extension",
                        defaults.fenced_code_attributes,
                    )
                ),
                EXTENSION_INLINE_CODE_ATTRIBUTES => opt!(
                    &mut error,
                    comrak_options.inline_code_attributes,
                    validate_bool(
                        ruby,
                        value,
                        EXTENSION_INLINE_CODE_ATTRIBUTES,
                        "extension",
                        defaults.inline_code_attributes,
                    )
                ),
                EXTENSION_LINK_ATTRIBUTES => opt!(
                    &mut error,
                    comrak_options.link_attributes,
                    validate_bool(
                        ruby,
                        value,
                        EXTENSION_LINK_ATTRIBUTES,
                        "extension",
                        defaults.link_attributes,
                    )
                ),
                _ => {}
            }
            Ok(ForEach::Continue)
        })
        .unwrap();

    match error {
        Some(e) => Err(e),
        None => Ok(()),
    }
}

/// Returns the default options as a Ruby Hash for introspection. String
/// options that are off by default appear as `nil`, which is also how they are
/// turned off when passed back in.
pub fn default_options_to_hash(ruby: &Ruby) -> Result<RHash, Error> {
    let options = ruby.hash_new();

    // Parse options
    let parse = ruby.hash_new();
    parse.aset(ruby.to_symbol(PARSE_SMART), DEFAULT_OPTIONS.parse.smart)?;
    parse.aset(
        ruby.to_symbol(PARSE_DEFAULT_INFO_STRING),
        DEFAULT_OPTIONS.parse.default_info_string.as_deref(),
    )?;
    parse.aset(
        ruby.to_symbol(PARSE_RELAXED_TASKLIST_MATCHING),
        DEFAULT_OPTIONS.parse.relaxed_tasklist_matching,
    )?;
    parse.aset(
        ruby.to_symbol(PARSE_RELAXED_AUTOLINKS),
        DEFAULT_OPTIONS.parse.relaxed_autolinks,
    )?;
    parse.aset(
        ruby.to_symbol(PARSE_LEAVE_FOOTNOTE_DEFINITIONS),
        DEFAULT_OPTIONS.parse.leave_footnote_definitions,
    )?;
    parse.aset(
        ruby.to_symbol(PARSE_IGNORE_SETEXT),
        DEFAULT_OPTIONS.parse.ignore_setext,
    )?;
    parse.aset(
        ruby.to_symbol(PARSE_SOURCEPOS_CHARS),
        DEFAULT_OPTIONS.parse.sourcepos_chars,
    )?;
    parse.aset(
        ruby.to_symbol(PARSE_MAX_NESTING_DEPTH),
        DEFAULT_MAX_NESTING_DEPTH,
    )?;
    parse.aset(
        ruby.to_symbol(PARSE_TASKLIST_IN_TABLE),
        DEFAULT_OPTIONS.parse.tasklist_in_table,
    )?;
    parse.aset(
        ruby.to_symbol(PARSE_ESCAPED_CHAR_SPANS),
        DEFAULT_OPTIONS.parse.escaped_char_spans,
    )?;
    options.aset(ruby.to_symbol(PARSE), parse)?;

    // Render options
    let render = ruby.hash_new();
    render.aset(
        ruby.to_symbol(RENDER_HARDBREAKS),
        DEFAULT_OPTIONS.render.hardbreaks,
    )?;
    render.aset(
        ruby.to_symbol(RENDER_GITHUB_PRE_LANG),
        DEFAULT_OPTIONS.render.github_pre_lang,
    )?;
    render.aset(
        ruby.to_symbol(RENDER_FULL_INFO_STRING),
        DEFAULT_OPTIONS.render.full_info_string,
    )?;
    render.aset(ruby.to_symbol(RENDER_WIDTH), DEFAULT_OPTIONS.render.width)?;
    render.aset(
        ruby.to_symbol(RENDER_UNSAFE),
        DEFAULT_OPTIONS.render.r#unsafe,
    )?;
    render.aset(ruby.to_symbol(RENDER_ESCAPE), DEFAULT_OPTIONS.render.escape)?;
    render.aset(
        ruby.to_symbol(RENDER_SOURCEPOS),
        DEFAULT_OPTIONS.render.sourcepos,
    )?;
    render.aset(
        ruby.to_symbol(RENDER_ESCAPED_CHAR_SPANS),
        DEFAULT_OPTIONS.render.escaped_char_spans,
    )?;
    render.aset(
        ruby.to_symbol(RENDER_IGNORE_EMPTY_LINKS),
        DEFAULT_OPTIONS.render.ignore_empty_links,
    )?;
    render.aset(
        ruby.to_symbol(RENDER_GFM_QUIRKS),
        DEFAULT_OPTIONS.render.gfm_quirks,
    )?;
    render.aset(
        ruby.to_symbol(RENDER_PREFER_FENCED),
        DEFAULT_OPTIONS.render.prefer_fenced,
    )?;
    render.aset(
        ruby.to_symbol(RENDER_TASKLIST_CLASSES),
        DEFAULT_OPTIONS.render.tasklist_classes,
    )?;
    render.aset(
        ruby.to_symbol(RENDER_COMPACT_HTML),
        DEFAULT_OPTIONS.render.compact_html,
    )?;
    render.aset(
        ruby.to_symbol(RENDER_ALERT_STYLE),
        ruby.to_symbol(match DEFAULT_OPTIONS.render.alert_style {
            comrak::options::AlertStyleType::Semantic => "semantic",
            _ => "specific",
        }),
    )?;
    render.aset(
        ruby.to_symbol(RENDER_LIST_STYLE),
        ruby.to_symbol(match DEFAULT_OPTIONS.render.list_style {
            comrak::options::ListStyleType::Plus => "plus",
            comrak::options::ListStyleType::Star => "star",
            _ => "dash",
        }),
    )?;
    render.aset(
        ruby.to_symbol(RENDER_FIGURE_WITH_CAPTION),
        DEFAULT_OPTIONS.render.figure_with_caption,
    )?;
    render.aset(
        ruby.to_symbol(RENDER_OL_WIDTH),
        DEFAULT_OPTIONS.render.ol_width,
    )?;
    render.aset(
        ruby.to_symbol(RENDER_EXPERIMENTAL_MINIMIZE_COMMONMARK),
        DEFAULT_OPTIONS.render.experimental_minimize_commonmark,
    )?;
    render.aset(
        ruby.to_symbol(RENDER_ATTRIBUTES),
        DEFAULT_OPTIONS.render.attributes,
    )?;
    options.aset(ruby.to_symbol(RENDER), render)?;

    // Extension options
    let extension = ruby.hash_new();
    extension.aset(
        ruby.to_symbol(EXTENSION_STRIKETHROUGH),
        DEFAULT_OPTIONS.extension.strikethrough,
    )?;
    extension.aset(
        ruby.to_symbol(EXTENSION_TABLE),
        DEFAULT_OPTIONS.extension.table,
    )?;
    extension.aset(
        ruby.to_symbol(EXTENSION_AUTOLINK),
        DEFAULT_OPTIONS.extension.autolink,
    )?;
    extension.aset(
        ruby.to_symbol(EXTENSION_TASKLIST),
        DEFAULT_OPTIONS.extension.tasklist,
    )?;
    extension.aset(
        ruby.to_symbol(EXTENSION_SUPERSCRIPT),
        DEFAULT_OPTIONS.extension.superscript,
    )?;
    extension.aset(
        ruby.to_symbol(EXTENSION_HEADER_IDS),
        DEFAULT_OPTIONS.extension.header_id_prefix.as_deref(),
    )?;
    extension.aset(
        ruby.to_symbol(EXTENSION_HEADER_ID_PREFIX_IN_HREF),
        DEFAULT_OPTIONS.extension.header_id_prefix_in_href,
    )?;
    extension.aset(
        ruby.to_symbol(EXTENSION_FOOTNOTES),
        DEFAULT_OPTIONS.extension.footnotes,
    )?;
    extension.aset(
        ruby.to_symbol(EXTENSION_INLINE_FOOTNOTES),
        DEFAULT_OPTIONS.extension.inline_footnotes,
    )?;
    extension.aset(
        ruby.to_symbol(EXTENSION_DESCRIPTION_LISTS),
        DEFAULT_OPTIONS.extension.description_lists,
    )?;
    extension.aset(
        ruby.to_symbol(EXTENSION_FRONT_MATTER_DELIMITER),
        DEFAULT_OPTIONS.extension.front_matter_delimiter.as_deref(),
    )?;
    extension.aset(
        ruby.to_symbol(EXTENSION_MULTILINE_BLOCK_QUOTES),
        DEFAULT_OPTIONS.extension.multiline_block_quotes,
    )?;
    extension.aset(
        ruby.to_symbol(EXTENSION_MATH_DOLLARS),
        DEFAULT_OPTIONS.extension.math_dollars,
    )?;
    extension.aset(
        ruby.to_symbol(EXTENSION_MATH_CODE),
        DEFAULT_OPTIONS.extension.math_code,
    )?;
    extension.aset(
        ruby.to_symbol(EXTENSION_MATH_LATEX),
        DEFAULT_OPTIONS.extension.math_latex,
    )?;
    extension.aset(
        ruby.to_symbol(EXTENSION_SHORTCODES),
        DEFAULT_OPTIONS.extension.shortcodes,
    )?;
    extension.aset(
        ruby.to_symbol(EXTENSION_WIKILINKS_TITLE_BEFORE_PIPE),
        DEFAULT_OPTIONS.extension.wikilinks_title_before_pipe,
    )?;
    extension.aset(
        ruby.to_symbol(EXTENSION_WIKILINKS_TITLE_AFTER_PIPE),
        DEFAULT_OPTIONS.extension.wikilinks_title_after_pipe,
    )?;
    extension.aset(
        ruby.to_symbol(EXTENSION_UNDERLINE),
        DEFAULT_OPTIONS.extension.underline,
    )?;
    extension.aset(
        ruby.to_symbol(EXTENSION_SPOILER),
        DEFAULT_OPTIONS.extension.spoiler,
    )?;
    extension.aset(
        ruby.to_symbol(EXTENSION_GREENTEXT),
        DEFAULT_OPTIONS.extension.greentext,
    )?;
    extension.aset(
        ruby.to_symbol(EXTENSION_SUBSCRIPT),
        DEFAULT_OPTIONS.extension.subscript,
    )?;
    extension.aset(
        ruby.to_symbol(EXTENSION_SUBTEXT),
        DEFAULT_OPTIONS.extension.subtext,
    )?;
    extension.aset(
        ruby.to_symbol(EXTENSION_ALERTS),
        DEFAULT_OPTIONS.extension.alerts,
    )?;
    extension.aset(
        ruby.to_symbol(EXTENSION_CJK_FRIENDLY_EMPHASIS),
        DEFAULT_OPTIONS.extension.cjk_friendly_emphasis,
    )?;
    extension.aset(
        ruby.to_symbol(EXTENSION_HIGHLIGHT),
        DEFAULT_OPTIONS.extension.highlight,
    )?;
    extension.aset(
        ruby.to_symbol(EXTENSION_INSERT),
        DEFAULT_OPTIONS.extension.insert,
    )?;
    extension.aset(
        ruby.to_symbol(EXTENSION_BLOCK_DIRECTIVE),
        DEFAULT_OPTIONS.extension.block_directive,
    )?;
    extension.aset(
        ruby.to_symbol(EXTENSION_MATH_DOLLARS_BLOCK),
        DEFAULT_OPTIONS.extension.math_dollars_block,
    )?;
    extension.aset(
        ruby.to_symbol(EXTENSION_WIKILINKS_IGNORE_EMBEDS),
        DEFAULT_OPTIONS.extension.wikilinks_ignore_embeds,
    )?;
    extension.aset(
        ruby.to_symbol(EXTENSION_OFM_CALLOUTS),
        DEFAULT_OPTIONS.extension.ofm_callouts,
    )?;
    extension.aset(
        ruby.to_symbol(EXTENSION_OFM_COMMENTS),
        DEFAULT_OPTIONS.extension.ofm_comments,
    )?;
    extension.aset(
        ruby.to_symbol(EXTENSION_OFM_BLOCK_IDS),
        DEFAULT_OPTIONS.extension.ofm_block_ids,
    )?;
    extension.aset(
        ruby.to_symbol(EXTENSION_HEADER_ATTRIBUTES),
        DEFAULT_OPTIONS.extension.header_attributes,
    )?;
    extension.aset(
        ruby.to_symbol(EXTENSION_FENCED_CODE_ATTRIBUTES),
        DEFAULT_OPTIONS.extension.fenced_code_attributes,
    )?;
    extension.aset(
        ruby.to_symbol(EXTENSION_INLINE_CODE_ATTRIBUTES),
        DEFAULT_OPTIONS.extension.inline_code_attributes,
    )?;
    extension.aset(
        ruby.to_symbol(EXTENSION_LINK_ATTRIBUTES),
        DEFAULT_OPTIONS.extension.link_attributes,
    )?;
    options.aset(ruby.to_symbol(EXTENSION), extension)?;

    Ok(options)
}
