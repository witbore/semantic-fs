use crate::config::Config;
use hnsw_rs::api::AnnT;
use semantic_fs_core::annotating::AnnotatedFile;
use semantic_fs_core::embeddings::embed_annotations;
use semantic_fs_core::index::{IndexingSettings, index_dir};
use semantic_fs_core::store::EmbeddingIndex;
use std::env;
use std::sync::{Arc, Mutex};

pub struct Daemon {
    pub config: Config,
    pub index: Arc<Mutex<EmbeddingIndex<'static>>>,
}

impl Daemon {
    pub fn new(config: Config) -> Self {
        let embedding_index = EmbeddingIndex::new();
        Self {
            config,
            index: Arc::new(Mutex::new(embedding_index)),
        }
    }

    pub fn start(&self) {
        self.spawn_indexer();
        self.spawn_tcp_server();
        self.main_loop();
    }

    fn spawn_indexer(&self) {
        let config = self.config.clone();
        let index = self.index.clone();

        std::thread::spawn(move || {
            loop {
                let settings = IndexingSettings {
                    path: config.data.index_path.clone(),
                    ..Default::default()
                };

                let rx = index_dir(settings);

                for file in rx {
                    if let Some(af) = AnnotatedFile::parse_file_index(file) {
                        let emb = embed_annotations(vec![af.annotation.to_string().as_str()]);
                        let vectors = match emb {
                            Ok(vs) => vs,
                            Err(e) => {
                                eprintln!("No embedded annotations: {}", e);
                                break;
                            }
                        };

                        let vector = match vectors.into_iter().next() {
                            Some(v) => v,
                            None => {
                                eprintln!("No next vector iter");
                                break;
                            }
                        };

                        match index.lock() {
                            Ok(mut idx) => idx.add(vector, af),
                            Err(e) => eprintln!("Error locking index: {}", e),
                        }
                    }
                }

                std::thread::sleep(std::time::Duration::from_secs(
                    config.data.poll_interval_sec,
                ));
            }
        });
    }

    fn spawn_tcp_server(&self) {
        let listen = self.config.server.listen_addr.clone();
        let index = self.index.clone();

        std::thread::spawn(move || {
            let listener = std::net::TcpListener::bind(&listen).expect("Failed to bind TCP server");

            for stream in listener.incoming().flatten() {
                handle_client(stream, index.clone());
            }
        });
    }

    fn main_loop(&self) {
        let temp_dir: std::path::PathBuf = env::temp_dir().join("semantic-fs");
        std::fs::create_dir_all(&temp_dir).expect("Failed to create temp file");

        loop {
            std::thread::sleep(std::time::Duration::from_secs(30));

            let idx = match self.index.lock() {
                Ok(g) => g,
                Err(poisoned) => poisoned.into_inner(),
            };

            if let Err(e) = idx.hnsw.file_dump(&temp_dir, "embedding_index") {
                eprintln!("Failed to dump HNSW {}", e);
            }

            if let Err(e) = std::fs::write(
                temp_dir.join("embedding_index.id_map.json"),
                serde_json::to_string(&idx.id_map).unwrap(),
            ) {
                eprintln!("Failed to dump id_map {}", e);
            }
        }
    }
}

fn handle_client(mut stream: std::net::TcpStream, index: Arc<Mutex<EmbeddingIndex<'static>>>) {
    use std::io::{Read, Write};

    let mut buf = String::new();
    let _ = stream.read_to_string(&mut buf);

    if buf.trim().is_empty() {
        return;
    }

    let query: serde_json::Value =
        serde_json::from_str(&buf).unwrap_or_else(|_| serde_json::json!({"cmd":"invalid"}));

    match query["cmd"].as_str().unwrap_or("") {
        "ping" => {
            let _ = stream.write_all(b"{\"status\":\"ok\"}\n");
        }
        "query" => {
            let arr = match query["embedding"].as_array() {
                Some(a) => a,
                None => {
                    let _ =
                        stream.write_all(b"{\"status\":\"error\",\"msg\":\"missing embedding\"}\n");
                    return;
                }
            };

            let mut vec = Vec::with_capacity(arr.len());

            for v in arr {
                match v.as_f64() {
                    Some(num) => vec.push(num as f32),
                    None => {
                        let _ = stream.write_all(
                            b"{\"status\":\"error\",\"msg\":\"invalid embedding value\"}\n",
                        );
                        return;
                    }
                }
            }

            let k = query["k"].as_u64().unwrap_or(5) as usize;

            let Ok(idx) = index.lock() else {
                let _ = stream.write_all(b"{\"status\":\"error\",\"msg\":\"lock failed\"}\n");
                return;
            };

            let res = idx.query(&vec, k, 32);

            let json = serde_json::json!({
                "status": "ok",
                "result": res,
            });

            let _ = stream.write_all(format!("{}\n", json).as_bytes());
        }
        "index_now" => {
            let _ = stream.write_all(b"{\"status\":\"ok\",\"msg\":\"triggered\"}\n");
        }
        _ => {
            let _ = stream.write_all(b"{\"status\":\"error\",\"msg\":\"unknown\"}\n");
        }
    }
}
