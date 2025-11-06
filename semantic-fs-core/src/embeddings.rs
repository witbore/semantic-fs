use pyo3::prelude::*;
use pyo3::types::PyList;
use std::sync::Mutex;

static MODEL_INSTANCE: Mutex<Option<Py<PyAny>>> = Mutex::new(None);

fn get_model(py: Python<'_>) -> PyResult<Py<PyAny>> {
    let mut maybe_model = MODEL_INSTANCE.lock().unwrap();
    if maybe_model.is_none() {
        let transformer = py.import("sentence_transformers")?;
        let model_class = transformer.getattr("SentenceTransformer")?;
        let model = model_class.call1(("intfloat/multilingual-e5-small",))?;
        *maybe_model = Some(model.into());
    }
    Ok(maybe_model.as_ref().unwrap().clone_ref(py))
}

pub fn embed_annotations(annotations: Vec<&str>) -> PyResult<Vec<Vec<f32>>> {
    Python::attach(|py| {
        let model = get_model(py)?;
        let py_texts = PyList::new(py, &annotations)?;
        let embeddings = model.call_method1(py, "encode", (py_texts,))?;
        Ok(embeddings.extract(py)?)
    })
}

