use hnsw_rs::prelude::*;
use std::collections::HashMap;
use crate::annotating::AnnotatedFile;

#[derive(Clone)]
pub struct HnswConfig {
    pub max_elements: usize,
    pub max_nb_connection: usize,
    pub max_layer: usize,
    pub ef_construction: usize,
    pub distance_fn: DistCosine, 
}

impl Default for HnswConfig {
    fn default() -> Self {
        Self {
            max_elements: 10_000,
            max_nb_connection: 16,
            max_layer: 16,
            ef_construction: 200,
            distance_fn: DistCosine,
        }
    }
}

impl HnswConfig {
    pub fn build_index<'a>(&self) -> Hnsw<'a, f32, DistCosine> {
        Hnsw::new(
            self.max_nb_connection,
            self.max_elements,
            self.max_layer,
            self.ef_construction,
            self.distance_fn,
        )
    }
}

pub struct EmbeddingIndex<'a> {
    pub hnsw: Hnsw<'a, f32, DistCosine>,
    pub id_map: HashMap<u8, AnnotatedFile>,
    next_id: u8,
}

impl<'a> EmbeddingIndex<'a> {
    pub fn new() -> Self {
        let config = HnswConfig::default();
        let hnsw_index = config.build_index();

        Self {
            hnsw: hnsw_index,
            id_map: HashMap::new(),
            next_id: 0,
        }
    }

    pub fn add(&mut self, embedding: Vec<f32>, file: AnnotatedFile) {
        let external_id = self.next_id;
        self.hnsw.insert((&embedding, external_id as usize));
        self.id_map.insert(external_id, file);
        self.next_id += 1;
    }

    pub fn query(&self, embedding: &[f32], k: usize, ef: usize) -> Vec<&AnnotatedFile> {
            let neighbors = self.hnsw.search(embedding, k, ef);
            neighbors
                .iter()
                .filter_map(|n| self.id_map.get(&n.p_id.0))
                .clone()
                .collect()
    }
}
