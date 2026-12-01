//! Python bindings for `lyrics.py`: generated from the signatures in `port.rs` by rust-anything.
//! Regenerate with `rust-anything refresh` after changing them.

#![allow(clippy::too_many_arguments)]
// Without the module (a front door links the crate as a plain library) nothing calls these.
#![cfg_attr(not(feature = "python-module"), allow(dead_code, unused_imports))]

use pyo3::prelude::*;

pub mod js;
pub mod port;
pub mod pyconv;
pub mod pynum;

#[allow(unused_imports)]
use pynum::Num;

fn error(message: String) -> PyErr {
    use pyo3::exceptions as e;
    const ORIGINAL_PACKAGES: &[&str] = &["lyrics"];
    /// `Err("Kind: text")` for a `Kind` the match below does not know: a built-in exception's name or
    /// `package.module.Class`, called with the text. None when it names no `Exception` subclass or the
    /// class cannot be made from the text alone (its constructor takes more arguments).
    fn named_error(kind: &str, text: &str) -> Option<PyErr> {
        Python::attach(|py| {
            // Each dotted part must be a Python identifier, by Python's own rules (`str.isidentifier`).
            let identifier = |part: &str| {
                pyo3::types::PyString::new(py, part)
                    .call_method0("isidentifier")
                    .and_then(|ok| ok.extract::<bool>())
                    .unwrap_or(false)
            };
            if !kind.split('.').all(identifier) {
                return None;
            }
            let (module, name) = kind.rsplit_once('.').unwrap_or(("builtins", kind));
            let target_mod = if module == "builtins" {
                py.import("builtins").ok()?.into_any()
            } else {
                let sys_modules = py.import("sys").ok()?.getattr("modules").ok()?;
                let top = module.split('.').next().unwrap_or(module);
                match sys_modules.get_item(module) {
                    Ok(loaded) => loaded,
                    Err(_) if ORIGINAL_PACKAGES.contains(&top) => {
                        py.import(module).ok()?.into_any()
                    }
                    Err(_) => return None,
                }
            };
            let class = target_mod.getattr(name).ok()?;
            let class = class.cast_into::<pyo3::types::PyType>().ok()?;
            if !class
                .is_subclass_of::<pyo3::exceptions::PyException>()
                .ok()?
            {
                return None;
            }
            let value = class.call1((text,)).ok()?;
            if !value.is_instance(&class).ok()? {
                return None;
            }
            Some(PyErr::from_value(value))
        })
    }
    let (kind, text) = message.split_once(": ").unwrap_or(("", message.as_str()));
    let text = text.to_string();
    match kind {
        "TypeError" => e::PyTypeError::new_err(text),
        "KeyError" => e::PyKeyError::new_err(text),
        "IndexError" => e::PyIndexError::new_err(text),
        "OverflowError" => e::PyOverflowError::new_err(text),
        "ZeroDivisionError" => e::PyZeroDivisionError::new_err(text),
        "AttributeError" => e::PyAttributeError::new_err(text),
        "RuntimeError" => e::PyRuntimeError::new_err(text),
        "NotImplementedError" => e::PyNotImplementedError::new_err(text),
        "LookupError" => e::PyLookupError::new_err(text),
        "ArithmeticError" => e::PyArithmeticError::new_err(text),
        "UnicodeError" => e::PyUnicodeError::new_err(text),
        "ValueError" => e::PyValueError::new_err(text),
        _ => named_error(kind, &text).unwrap_or_else(|| e::PyValueError::new_err(message)),
    }
}

fn rgb_inner(h: Bound<'_, PyAny>) -> Result<serde_json::Value, String> {
    let h: serde_json::Value = crate::pyconv::FromPy::from_py(&h)?;
    let out = port::rgb(h)?;
    Ok(out)
}

/// `rgb`.
#[pyfunction]
#[pyo3(name = "rgb", signature = (h))]
fn rgb(py: Python<'_>, h: Bound<'_, PyAny>) -> PyResult<Py<PyAny>> {
    rgb_inner(h)
        .map_err(error)
        .and_then(|v| crate::pyconv::ToPy::to_py(&v, py))
}

fn fg_inner(c: Bound<'_, PyAny>) -> Result<serde_json::Value, String> {
    let c: serde_json::Value = crate::pyconv::FromPy::from_py(&c)?;
    let out = port::fg(c)?;
    Ok(out)
}

/// `fg`.
#[pyfunction]
#[pyo3(name = "fg", signature = (c))]
fn fg(py: Python<'_>, c: Bound<'_, PyAny>) -> PyResult<Py<PyAny>> {
    fg_inner(c)
        .map_err(error)
        .and_then(|v| crate::pyconv::ToPy::to_py(&v, py))
}

fn mix_inner(
    a: Bound<'_, PyAny>,
    b: Bound<'_, PyAny>,
    t: Bound<'_, PyAny>,
) -> Result<serde_json::Value, String> {
    let a: serde_json::Value = crate::pyconv::FromPy::from_py(&a)?;
    let b: serde_json::Value = crate::pyconv::FromPy::from_py(&b)?;
    let t: serde_json::Value = crate::pyconv::FromPy::from_py(&t)?;
    let out = port::mix(a, b, t)?;
    Ok(out)
}

/// `mix`.
#[pyfunction]
#[pyo3(name = "mix", signature = (a, b, t))]
fn mix(
    py: Python<'_>,
    a: Bound<'_, PyAny>,
    b: Bound<'_, PyAny>,
    t: Bound<'_, PyAny>,
) -> PyResult<Py<PyAny>> {
    mix_inner(a, b, t)
        .map_err(error)
        .and_then(|v| crate::pyconv::ToPy::to_py(&v, py))
}

fn centre_inner(text: String, cols: i64) -> Result<String, String> {
    let out = port::centre(text, cols)?;
    Ok(out)
}

/// `centre`.
#[pyfunction]
#[pyo3(name = "centre", signature = (text, cols))]
fn centre(text: String, cols: i64) -> PyResult<String> {
    centre_inner(text, cols).map_err(error)
}

fn marquee_inner(text: String, cols: i64, elapsed: f64) -> Result<String, String> {
    let out = port::marquee(text, cols, elapsed)?;
    Ok(out)
}

/// `marquee`.
#[pyfunction]
#[pyo3(name = "marquee", signature = (text, cols, elapsed))]
fn marquee(text: String, cols: i64, elapsed: f64) -> PyResult<String> {
    marquee_inner(text, cols, elapsed).map_err(error)
}

fn parse_lrc_inner(lrc: String) -> Result<Vec<serde_json::Value>, String> {
    let out = port::parse_lrc(lrc)?;
    Ok(out)
}

/// `parse_lrc`.
#[pyfunction]
#[pyo3(name = "parse_lrc", signature = (lrc))]
fn parse_lrc(py: Python<'_>, lrc: String) -> PyResult<Py<PyAny>> {
    parse_lrc_inner(lrc)
        .map_err(error)
        .and_then(|v| crate::pyconv::ToPy::to_py(&v, py))
}

fn clean_title_inner(t: String) -> Result<String, String> {
    let out = port::clean_title(t)?;
    Ok(out)
}

/// `clean_title`.
#[pyfunction]
#[pyo3(name = "clean_title", signature = (t))]
fn clean_title(t: String) -> PyResult<String> {
    clean_title_inner(t).map_err(error)
}

fn candidates_inner(artist: String, title: String) -> Result<serde_json::Value, String> {
    let out = port::candidates(artist, title)?;
    Ok(out)
}

/// `candidates`.
#[pyfunction]
#[pyo3(name = "candidates", signature = (artist, title))]
fn candidates(py: Python<'_>, artist: String, title: String) -> PyResult<Py<PyAny>> {
    candidates_inner(artist, title)
        .map_err(error)
        .and_then(|v| crate::pyconv::ToPy::to_py(&v, py))
}

fn blocks_for_inner(lines: Bound<'_, PyAny>, width: i64) -> Result<Vec<serde_json::Value>, String> {
    let lines: Vec<serde_json::Value> = crate::pyconv::FromPy::from_py(&lines)?;
    let out = port::blocks_for(lines, width)?;
    Ok(out)
}

/// `blocks_for`.
#[pyfunction]
#[pyo3(name = "blocks_for", signature = (lines, width))]
fn blocks_for(py: Python<'_>, lines: Bound<'_, PyAny>, width: i64) -> PyResult<Py<PyAny>> {
    blocks_for_inner(lines, width)
        .map_err(error)
        .and_then(|v| crate::pyconv::ToPy::to_py(&v, py))
}

fn current_index_inner(lines: Bound<'_, PyAny>, pos: i64) -> Result<i64, String> {
    let lines: Vec<serde_json::Value> = crate::pyconv::FromPy::from_py(&lines)?;
    let out = port::current_index(lines, pos)?;
    Ok(out)
}

/// `current_index`.
#[pyfunction]
#[pyo3(name = "current_index", signature = (lines, pos))]
fn current_index(lines: Bound<'_, PyAny>, pos: i64) -> PyResult<i64> {
    current_index_inner(lines, pos).map_err(error)
}

fn scroll_target_inner(
    lines: Bound<'_, PyAny>,
    idx: i64,
    cols: i64,
    rows: i64,
) -> Result<i64, String> {
    let lines: Vec<serde_json::Value> = crate::pyconv::FromPy::from_py(&lines)?;
    let out = port::scroll_target(lines, idx, cols, rows)?;
    Ok(out)
}

/// `scroll_target`.
#[pyfunction]
#[pyo3(name = "scroll_target", signature = (lines, idx, cols, rows))]
fn scroll_target(lines: Bound<'_, PyAny>, idx: i64, cols: i64, rows: i64) -> PyResult<i64> {
    scroll_target_inner(lines, idx, cols, rows).map_err(error)
}

fn ease_inner(disp: f64, target: i64) -> Result<serde_json::Value, String> {
    let out = port::ease(disp, target)?;
    Ok(out)
}

/// `ease`.
#[pyfunction]
#[pyo3(name = "ease", signature = (disp, target))]
fn ease(py: Python<'_>, disp: f64, target: i64) -> PyResult<Py<PyAny>> {
    ease_inner(disp, target)
        .map_err(error)
        .and_then(|v| crate::pyconv::ToPy::to_py(&v, py))
}

fn render_inner(
    cols: i64,
    rows: i64,
    title: String,
    artist: String,
    lines: Option<Bound<'_, PyAny>>,
    loading: bool,
    idx: i64,
    prev_idx: i64,
    disp: f64,
    fade_elapsed: f64,
    marquee_elapsed: f64,
) -> Result<String, String> {
    let lines: Option<Vec<serde_json::Value>> = match &lines {
        None => None,
        Some(v) => Some(crate::pyconv::FromPy::from_py(v)?),
    };
    let out = port::render(
        cols,
        rows,
        title,
        artist,
        lines,
        loading,
        idx,
        prev_idx,
        disp,
        fade_elapsed,
        marquee_elapsed,
    )?;
    Ok(out)
}

/// `render`.
#[pyfunction]
#[pyo3(name = "render", signature = (cols, rows, title, artist, lines, loading, idx, prev_idx, disp, fade_elapsed, marquee_elapsed))]
fn render(
    cols: i64,
    rows: i64,
    title: String,
    artist: String,
    lines: Option<Bound<'_, PyAny>>,
    loading: bool,
    idx: i64,
    prev_idx: i64,
    disp: f64,
    fade_elapsed: f64,
    marquee_elapsed: f64,
) -> PyResult<String> {
    render_inner(
        cols,
        rows,
        title,
        artist,
        lines,
        loading,
        idx,
        prev_idx,
        disp,
        fade_elapsed,
        marquee_elapsed,
    )
    .map_err(error)
}

#[cfg(feature = "python-module")]
#[pymodule]
#[pyo3(name = "_native")]
fn native_module(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(rgb, m)?)?;
    m.add_function(wrap_pyfunction!(fg, m)?)?;
    m.add_function(wrap_pyfunction!(mix, m)?)?;
    m.add_function(wrap_pyfunction!(centre, m)?)?;
    m.add_function(wrap_pyfunction!(marquee, m)?)?;
    m.add_function(wrap_pyfunction!(parse_lrc, m)?)?;
    m.add_function(wrap_pyfunction!(clean_title, m)?)?;
    m.add_function(wrap_pyfunction!(candidates, m)?)?;
    m.add_function(wrap_pyfunction!(blocks_for, m)?)?;
    m.add_function(wrap_pyfunction!(current_index, m)?)?;
    m.add_function(wrap_pyfunction!(scroll_target, m)?)?;
    m.add_function(wrap_pyfunction!(ease, m)?)?;
    m.add_function(wrap_pyfunction!(render, m)?)?;
    Ok(())
}
