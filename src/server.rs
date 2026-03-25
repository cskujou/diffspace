//! HTTP server module

use crate::comparator::{self, DiffNode};
use crate::diff::{self, DiffResult};
use crate::logger::{self, Event};
use crate::scanner::{self, FileNode};
use crate::space::{Space, SpaceType};
use anyhow::Result;
use axum::{
    extract::{Path, State},
    response::Json,
    routing::{get, post},
    Router,
};
use parking_lot::RwLock;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr};
use std::path::PathBuf;
use std::sync::Arc;
use tower_http::cors::CorsLayer;
use tower_http::services::ServeDir;
use tracing::error;

/// Application state
pub struct AppState {
    /// Loaded spaces
    spaces: RwLock<HashMap<String, Space>>,
    /// File trees cache
    trees: RwLock<HashMap<String, FileNode>>,
    /// Current selected spaces (A and B)
    selected: RwLock<Option<(String, String)>>,
    /// Root paths for spaces
    root_paths: RwLock<HashMap<String, PathBuf>>,
}

impl AppState {
    fn new() -> Self {
        Self {
            spaces: RwLock::new(HashMap::new()),
            trees: RwLock::new(HashMap::new()),
            selected: RwLock::new(None),
            root_paths: RwLock::new(HashMap::new()),
        }
    }
}

/// Initialize a space from a path
fn init_space(path: PathBuf, _id: &str) -> Result<Space, String> {
    let space = Space::new(&path).map_err(|e| e.to_string())?;
    Ok(space)
}

/// API response wrapper
#[derive(Serialize)]
struct ApiResponse<T> {
    success: bool,
    data: Option<T>,
    error: Option<String>,
}

impl<T> ApiResponse<T> {
    fn ok(data: T) -> Self {
        Self {
            success: true,
            data: Some(data),
            error: None,
        }
    }

    fn err(msg: &str) -> Self {
        Self {
            success: false,
            data: None,
            error: Some(msg.to_string()),
        }
    }
}

// API Routes

/// Get all spaces
async fn get_spaces(State(state): State<Arc<AppState>>) -> Json<ApiResponse<Vec<Space>>> {
    let spaces: Vec<_> = state.spaces.read().values().cloned().collect();
    Json(ApiResponse::ok(spaces))
}

/// Create a new space
async fn create_space(
    State(state): State<Arc<AppState>>,
    Json(payload): Json<CreateSpaceRequest>,
) -> Json<ApiResponse<Space>> {
    let path = PathBuf::from(&payload.path);

    if !path.exists() {
        return Json(ApiResponse::err("Path does not exist"));
    }

    let id = format!("space_{}", state.spaces.read().len());

    match init_space(path, &id) {
        Ok(space) => {
            // Store root path
            state
                .root_paths
                .write()
                .insert(space.id.clone(), space.root_path.clone());

            // Scan directory if folder type
            if space.space_type == SpaceType::Folder {
                let root_path = &space.root_path;
                if let Ok(tree) = scanner::scan_directory(root_path) {
                    state.trees.write().insert(space.id.clone(), tree);
                }
            }

            state.spaces.write().insert(space.id.clone(), space.clone());
            logger::server(
                Event::SpaceCreated,
                &format!("Created space: {} ({})", space.name, space.id),
            );
            Json(ApiResponse::ok(space))
        }
        Err(e) => Json(ApiResponse::err(&e)),
    }
}

#[derive(Deserialize)]
struct CreateSpaceRequest {
    path: String,
}

/// Get file tree for a space
async fn get_space_tree(
    State(state): State<Arc<AppState>>,
    Path(space_id): Path<String>,
) -> Json<ApiResponse<FileNode>> {
    if let Some(tree) = state.trees.read().get(&space_id) {
        Json(ApiResponse::ok(tree.clone()))
    } else {
        Json(ApiResponse::err("Space not found or not a folder space"))
    }
}

/// Compare two spaces
async fn compare_spaces(
    State(state): State<Arc<AppState>>,
    Json(payload): Json<CompareRequest>,
) -> Json<ApiResponse<CompareResponse>> {
    let space_a = payload.space_a;
    let space_b = payload.space_b;

    // Validate spaces exist
    let (tree_a, tree_b) = {
        let trees = state.trees.read();
        let tree_a = trees.get(&space_a).cloned();
        let tree_b = trees.get(&space_b).cloned();
        (tree_a, tree_b)
    };

    match (tree_a, tree_b) {
        (Some(a), Some(b)) => {
            let mut diff_tree = comparator::compare_trees(&a, &b);

            // Update with actual content comparison
            // Build file maps for content comparison
            let mut files_a = std::collections::HashMap::new();
            let mut files_b = std::collections::HashMap::new();
            collect_file_nodes(&a, &mut files_a);
            collect_file_nodes(&b, &mut files_b);
            comparator::update_content_diff(&mut diff_tree, &files_a, &files_b);

            let response = CompareResponse {
                space_a,
                space_b,
                tree: diff_tree,
            };

            Json(ApiResponse::ok(response))
        }
        _ => Json(ApiResponse::err("One or both spaces not found")),
    }
}

#[derive(Deserialize)]
struct CompareRequest {
    space_a: String,
    space_b: String,
}

#[derive(Serialize)]
struct CompareResponse {
    space_a: String,
    space_b: String,
    tree: DiffNode,
}

/// Get file diff between two files
async fn get_file_diff(
    State(state): State<Arc<AppState>>,
    Json(payload): Json<FileDiffRequest>,
) -> Json<ApiResponse<DiffResult>> {
    let root_paths = state.root_paths.read();

    let path_a = root_paths
        .get(&payload.space_a)
        .map(|p| p.join(&payload.path_a));
    let path_b = root_paths
        .get(&payload.space_b)
        .map(|p| p.join(&payload.path_b));

    match (path_a, path_b) {
        (Some(p_a), Some(p_b)) => {
            let content_a =
                crate::file_reader::read_file_text(&p_a, &payload.path_a.to_string_lossy());
            let content_b =
                crate::file_reader::read_file_text(&p_b, &payload.path_b.to_string_lossy());

            match (content_a, content_b) {
                (Ok(a), Ok(b)) => {
                    let result = diff::compute_line_diff(&a, &b);
                    Json(ApiResponse::ok(result))
                }
                (Err(e_a), Err(e_b)) => Json(ApiResponse::err(&format!(
                    "Error reading files: {}, {}",
                    e_a.message, e_b.message
                ))),
                (Ok(a), Err(_e)) => {
                    // One file exists, the other doesn't - treat as all added/removed
                    let result = diff::compute_line_diff("", &a);
                    Json(ApiResponse::ok(result))
                }
                (Err(_e), Ok(b)) => {
                    let result = diff::compute_line_diff(&b, "");
                    Json(ApiResponse::ok(result))
                }
            }
        }
        _ => Json(ApiResponse::err("Space not found")),
    }
}

#[derive(Deserialize)]
struct FileDiffRequest {
    space_a: String,
    space_b: String,
    path_a: PathBuf,
    path_b: PathBuf,
}

/// Health check
async fn health() -> Json<ApiResponse<String>> {
    Json(ApiResponse::ok("OK".to_string()))
}

/// Upload files and create a temporary space
async fn upload_files(
    State(state): State<Arc<AppState>>,
    mut payload: axum::extract::Multipart,
) -> Json<ApiResponse<UploadResponse>> {
    // Get temp directory
    let temp_dir = std::env::temp_dir().join("diffspace_uploads");
    if let Err(e) = std::fs::create_dir_all(&temp_dir) {
        return Json(ApiResponse::err(&format!(
            "Failed to create temp dir: {}",
            e
        )));
    }

    // Generate unique folder name
    let space_id = format!("upload_{}", uuid_v4());
    let space_dir = temp_dir.join(&space_id);

    // Get is_folder flag
    let mut is_folder = false;
    while let Ok(Some(field)) = payload.next_field().await {
        if field.name() == Some("is_folder") {
            if let Ok(text) = field.text().await {
                is_folder = text == "true";
            }
        }
    }

    // Process uploaded files
    let mut file_count = 0;
    let mut dir_name = "uploaded".to_string();

    // Need to re-read multipart - this is a limitation, let's simplify
    // For now, create a single folder with all files
    if let Err(e) = std::fs::create_dir_all(&space_dir) {
        return Json(ApiResponse::err(&format!(
            "Failed to create space dir: {}",
            e
        )));
    }

    // Re-read the multipart to get files
    let mut multipart = payload;
    while let Ok(Some(field)) = multipart.next_field().await {
        if field.name() == Some("files") {
            let filename = field.file_name().unwrap_or("file").to_string();
            if dir_name == "uploaded" && is_folder {
                // Use parent folder name as space name if uploading a folder
                if let Some(parent) = PathBuf::from(&filename).parent() {
                    if !parent.as_os_str().is_empty() {
                        dir_name = parent
                            .components()
                            .next()
                            .map(|c| c.as_os_str().to_string_lossy().to_string())
                            .unwrap_or_else(|| "uploaded".to_string());
                    }
                }
            }

            let file_path = space_dir.join(&filename);

            // Create parent directories if needed
            if let Some(parent) = file_path.parent() {
                let _ = std::fs::create_dir_all(parent);
            }

            // Write file
            if let Ok(bytes) = field.bytes().await {
                if let Err(e) = std::fs::write(&file_path, &bytes) {
                    return Json(ApiResponse::err(&format!("Failed to write file: {}", e)));
                }
                file_count += 1;
            }
        }
    }

    if file_count == 0 {
        return Json(ApiResponse::err("No files uploaded"));
    }

    // Create space from uploaded directory
    let space_path = if is_folder {
        space_dir.clone()
    } else {
        // For files, put them in a subfolder
        let files_dir = temp_dir.join(format!("{}_files", space_id));
        let _ = std::fs::create_dir_all(&files_dir);
        // Move all files to files_dir
        if let Ok(entries) = std::fs::read_dir(&space_dir) {
            for entry in entries.flatten() {
                let dest = files_dir.join(entry.file_name());
                let _ = std::fs::rename(entry.path(), dest);
            }
        }
        let _ = std::fs::remove_dir(&space_dir);
        files_dir
    };

    // Create space
    let space = match Space::new(&space_path) {
        Ok(s) => s,
        Err(e) => return Json(ApiResponse::err(&e.to_string())),
    };

    // Store space
    state
        .root_paths
        .write()
        .insert(space.id.clone(), space.root_path.clone());

    if space.space_type == SpaceType::Folder {
        if let Ok(tree) = scanner::scan_directory(&space.root_path) {
            state.trees.write().insert(space.id.clone(), tree);
        }
    }

    state.spaces.write().insert(space.id.clone(), space.clone());

    logger::server(
        Event::SpaceCreated,
        &format!("Created upload space: {} ({})", space.name, space.id),
    );

    Json(ApiResponse::ok(UploadResponse {
        path: space_path.to_string_lossy().to_string(),
    }))
}

#[derive(Serialize)]
struct UploadResponse {
    path: String,
}

/// Simple UUID v4 generator
fn uuid_v4() -> String {
    use std::time::{SystemTime, UNIX_EPOCH};

    let timestamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();

    format!(
        "{:08x}-{:04x}-4{:03x}-{:04x}-{:012x}",
        (timestamp & 0xffffffff) as u32,
        ((timestamp >> 32) & 0xffff) as u16,
        ((timestamp >> 48) & 0xfff) as u16,
        rand_u16(),
        (timestamp >> 64) as u64
    )
}

fn rand_u16() -> u16 {
    use std::collections::hash_map::RandomState;
    use std::hash::{BuildHasher, Hasher};

    RandomState::new().build_hasher().finish() as u16
}

fn browser_addr_for(addr: SocketAddr) -> SocketAddr {
    match addr.ip() {
        IpAddr::V4(ip) if ip.is_unspecified() => {
            SocketAddr::new(IpAddr::V4(Ipv4Addr::LOCALHOST), addr.port())
        }
        IpAddr::V6(ip) if ip.is_unspecified() => {
            SocketAddr::new(IpAddr::V6(Ipv6Addr::LOCALHOST), addr.port())
        }
        _ => addr,
    }
}

/// Run the HTTP server
pub async fn run_server(addr: SocketAddr, preload_paths: Vec<PathBuf>, open_browser: bool) {
    let state = Arc::new(AppState::new());

    // Preload paths
    for (i, path) in preload_paths.iter().enumerate() {
        if i >= 2 {
            break; // Only first two paths for comparison
        }

        let id = if i == 0 {
            "space_a".to_string()
        } else {
            "space_b".to_string()
        };

        if let Ok(space) = init_space(path.clone(), &id) {
            // Store root path
            state
                .root_paths
                .write()
                .insert(space.id.clone(), space.root_path.clone());

            // Scan directory if folder type
            if space.space_type == SpaceType::Folder {
                if let Ok(tree) = scanner::scan_directory(&space.root_path) {
                    state.trees.write().insert(space.id.clone(), tree);
                }
            }

            state.spaces.write().insert(space.id.clone(), space);
            logger::server(
                Event::SpaceCreated,
                &format!("Preloaded space: {}", path.display()),
            );
        }
    }

    // Set default selected spaces
    if state.spaces.read().len() >= 2 {
        let ids: Vec<_> = state.spaces.read().keys().cloned().collect();
        *state.selected.write() = Some((ids[0].clone(), ids[1].clone()));
    }

    // CORS layer - allow all origins for all routes
    let cors = CorsLayer::new()
        .allow_origin(tower_http::cors::Any)
        .allow_methods(tower_http::cors::Any)
        .allow_headers(tower_http::cors::Any)
        .expose_headers(tower_http::cors::Any);

    // Build router
    let app = Router::new()
        .layer(cors)
        .route("/api/health", get(health))
        .route("/api/upload", post(upload_files))
        .route("/api/spaces", get(get_spaces))
        .route("/api/spaces", post(create_space))
        .route("/api/spaces/:id/tree", get(get_space_tree))
        .route("/api/compare", post(compare_spaces))
        .route("/api/diff", post(get_file_diff))
        .nest_service("/", serve_frontend())
        .fallback_service(serve_frontend())
        .with_state(state.clone());

    let browser_addr = browser_addr_for(addr);
    let browser_url = format!("http://{}", browser_addr);

    // Open browser if requested
    if open_browser {
        let url = browser_url.clone();
        std::thread::spawn(move || {
            std::thread::sleep(std::time::Duration::from_millis(500));
            if let Err(e) = open::that(&url) {
                error!("Failed to open browser: {}", e);
            }
        });
    }

    logger::server(
        Event::Startup,
        &format!("Server listening on http://{}", addr),
    );
    if browser_addr != addr {
        logger::server(
            Event::UserAction,
            &format!("Open the UI in your browser at {}", browser_url),
        );
    }

    match tokio::net::TcpListener::bind(addr).await {
        Ok(listener) => {
            if let Err(e) = axum::serve(listener, app).await {
                error!("HTTP server exited with error: {}", e);
            }
        }
        Err(e) => {
            error!("Failed to bind HTTP server to {}: {}", addr, e);
            if browser_addr != addr {
                error!("For local access, use {}", browser_url);
            }
        }
    }
}

/// Collect file nodes from a tree into a map
fn collect_file_nodes(
    node: &crate::scanner::FileNode,
    files: &mut std::collections::HashMap<PathBuf, crate::scanner::FileNode>,
) {
    if !node.is_dir {
        files.insert(node.path.clone(), node.clone());
    }
    for child in &node.children {
        collect_file_nodes(child, files);
    }
}

/// Serve static frontend files
fn serve_frontend() -> ServeDir {
    // Try multiple possible locations
    let possible_paths = [
        PathBuf::from("frontend/dist"),
        PathBuf::from("../frontend/dist"),
        PathBuf::from("../../frontend/dist"),
    ];

    let dist_path = possible_paths
        .iter()
        .find(|p| p.exists())
        .cloned()
        .unwrap_or_else(|| PathBuf::from("frontend/dist"));

    logger::server(
        Event::UserAction,
        &format!("Serving frontend from: {:?}", dist_path),
    );
    ServeDir::new(dist_path)
}
