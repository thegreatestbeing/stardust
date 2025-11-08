use crate::error::AppError;
use crate::jwt::{Claims, JwtService};
use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    response::Json,
    routing::{delete, get, post, put},
    Router,
};
use base64::engine::general_purpose::STANDARD;
use base64::Engine;
use image::{ImageBuffer, Luma};
use serde::{Deserialize, Serialize};
use sqlx::PgPool;
use uuid::Uuid;

#[derive(Debug, Serialize, Deserialize)]
pub struct CreateProductRequest {
    pub name: String,
    pub description: String,
    pub price: f64,
    pub quantity: i32,
    pub sku: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct UpdateProductRequest {
    pub name: Option<String>,
    pub description: Option<String>,
    pub price: Option<f64>,
    pub quantity: Option<i32>,
    pub sku: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ProductResponse {
    pub id: String,
    pub name: String,
    pub description: String,
    pub price: f64,
    pub quantity: i32,
    pub sku: String,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ListProductsResponse {
    pub products: Vec<ProductResponse>,
    pub total: i64,
    pub page: i32,
    pub page_size: i32,
}

#[derive(Debug, Deserialize)]
pub struct PaginationParams {
    pub page: Option<i32>,
    pub page_size: Option<i32>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct BarcodeResponse {
    pub barcode_image: String, // base64 encoded
    pub format: String,
    pub value: String,
}

#[derive(Debug, Clone)]
pub struct ProductState {
    pub db: PgPool,
    pub jwt_service: JwtService,
}

pub fn product_routes(state: ProductState) -> Router {
    Router::new()
        .route("/", post(create_product))
        .route("/", get(list_products))
        .route("/:id", get(get_product))
        .route("/:id", put(update_product))
        .route("/:id", delete(delete_product))
        .route("/:id/barcode", post(generate_barcode))
        .with_state(state)
}

async fn create_product(
    State(state): State<ProductState>,
    Json(payload): Json<CreateProductRequest>,
) -> Result<Json<ProductResponse>, AppError> {
    // Validate input
    if payload.name.is_empty() || payload.sku.is_empty() {
        return Err(AppError::Validation("Name and SKU are required".to_string()));
    }

    if payload.price < 0.0 {
        return Err(AppError::Validation("Price must be non-negative".to_string()));
    }

    // Check if SKU exists
    let existing = sqlx::query_as::<_, (String,)>(
        "SELECT id FROM products WHERE sku = $1",
    )
    .bind(&payload.sku)
    .fetch_optional(&state.db)
    .await
    .map_err(|e| AppError::Internal(anyhow::anyhow!("Database error: {}", e)))?;

    if existing.is_some() {
        return Err(AppError::Validation("Product with this SKU already exists".to_string()));
    }

    let product_id = Uuid::new_v4().to_string();
    let now = chrono::Utc::now().to_rfc3339();

    sqlx::query(
        "INSERT INTO products (id, name, description, price, quantity, sku, created_at, updated_at) 
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8)",
    )
    .bind(&product_id)
    .bind(&payload.name)
    .bind(&payload.description)
    .bind(&payload.price)
    .bind(&payload.quantity)
    .bind(&payload.sku)
    .bind(&now)
    .bind(&now)
    .execute(&state.db)
    .await
    .map_err(|e| AppError::Internal(anyhow::anyhow!("Database error: {}", e)))?;

    Ok(Json(ProductResponse {
        id: product_id,
        name: payload.name,
        description: payload.description,
        price: payload.price,
        quantity: payload.quantity,
        sku: payload.sku,
        created_at: now.clone(),
        updated_at: now,
    }))
}

async fn get_product(
    State(state): State<ProductState>,
    Path(id): Path<String>,
) -> Result<Json<ProductResponse>, AppError> {
    let product = sqlx::query_as::<_, (String, String, String, f64, i32, String, String, String)>(
        "SELECT id, name, description, price, quantity, sku, created_at, updated_at 
         FROM products WHERE id = $1",
    )
    .bind(&id)
    .fetch_optional(&state.db)
    .await
    .map_err(|e| AppError::Internal(anyhow::anyhow!("Database error: {}", e)))?
    .ok_or_else(|| AppError::NotFound("Product not found".to_string()))?;

    Ok(Json(ProductResponse {
        id: product.0,
        name: product.1,
        description: product.2,
        price: product.3,
        quantity: product.4,
        sku: product.5,
        created_at: product.6,
        updated_at: product.7,
    }))
}

async fn list_products(
    State(state): State<ProductState>,
    Query(params): Query<PaginationParams>,
) -> Result<Json<ListProductsResponse>, AppError> {
    let page = params.page.unwrap_or(1).max(1);
    let page_size = params.page_size.unwrap_or(10).max(1).min(100);
    let offset = (page - 1) * page_size;

    let products = sqlx::query_as::<_, (String, String, String, f64, i32, String, String, String)>(
        "SELECT id, name, description, price, quantity, sku, created_at, updated_at 
         FROM products 
         ORDER BY created_at DESC 
         LIMIT $1 OFFSET $2",
    )
    .bind(page_size)
    .bind(offset)
    .fetch_all(&state.db)
    .await
    .map_err(|e| AppError::Internal(anyhow::anyhow!("Database error: {}", e)))?;

    let total = sqlx::query_as::<_, (i64,)>(
        "SELECT COUNT(*) FROM products",
    )
    .fetch_one(&state.db)
    .await
    .map_err(|e| AppError::Internal(anyhow::anyhow!("Database error: {}", e)))?
    .0;

    let product_responses: Vec<ProductResponse> = products
        .into_iter()
        .map(|p| ProductResponse {
            id: p.0,
            name: p.1,
            description: p.2,
            price: p.3,
            quantity: p.4,
            sku: p.5,
            created_at: p.6,
            updated_at: p.7,
        })
        .collect();

    Ok(Json(ListProductsResponse {
        products: product_responses,
        total,
        page,
        page_size,
    }))
}

async fn update_product(
    State(state): State<ProductState>,
    Path(id): Path<String>,
    Json(payload): Json<UpdateProductRequest>,
) -> Result<Json<ProductResponse>, AppError> {
    // Check if product exists
    let existing = sqlx::query_as::<_, (String,)>(
        "SELECT id FROM products WHERE id = $1",
    )
    .bind(&id)
    .fetch_optional(&state.db)
    .await
    .map_err(|e| AppError::Internal(anyhow::anyhow!("Database error: {}", e)))?
    .ok_or_else(|| AppError::NotFound("Product not found".to_string()))?;

    // Build update query dynamically
    let mut updates = Vec::new();
    let mut bind_index = 1;

    if let Some(ref name) = payload.name {
        updates.push(format!("name = ${}", bind_index));
        bind_index += 1;
    }
    if let Some(ref description) = payload.description {
        updates.push(format!("description = ${}", bind_index));
        bind_index += 1;
    }
    if let Some(ref price) = payload.price {
        updates.push(format!("price = ${}", bind_index));
        bind_index += 1;
    }
    if let Some(ref quantity) = payload.quantity {
        updates.push(format!("quantity = ${}", bind_index));
        bind_index += 1;
    }
    if let Some(ref sku) = payload.sku {
        updates.push(format!("sku = ${}", bind_index));
        bind_index += 1;
    }

    if updates.is_empty() {
        return get_product(State(state), Path(id)).await;
    }

    updates.push(format!("updated_at = ${}", bind_index));
    let update_query = format!(
        "UPDATE products SET {} WHERE id = ${}",
        updates.join(", "),
        bind_index + 1
    );

    let mut query = sqlx::query(&update_query);
    
    if let Some(ref name) = payload.name {
        query = query.bind(name);
    }
    if let Some(ref description) = payload.description {
        query = query.bind(description);
    }
    if let Some(ref price) = payload.price {
        query = query.bind(price);
    }
    if let Some(ref quantity) = payload.quantity {
        query = query.bind(quantity);
    }
    if let Some(ref sku) = payload.sku {
        query = query.bind(sku);
    }
    query = query.bind(chrono::Utc::now().to_rfc3339());
    query = query.bind(&id);

    query
        .execute(&state.db)
        .await
        .map_err(|e| AppError::Internal(anyhow::anyhow!("Database error: {}", e)))?;

    get_product(State(state), Path(id)).await
}

async fn delete_product(
    State(state): State<ProductState>,
    Path(id): Path<String>,
) -> Result<StatusCode, AppError> {
    let result = sqlx::query("DELETE FROM products WHERE id = $1")
        .bind(&id)
        .execute(&state.db)
        .await
        .map_err(|e| AppError::Internal(anyhow::anyhow!("Database error: {}", e)))?;

    if result.rows_affected() == 0 {
        return Err(AppError::NotFound("Product not found".to_string()));
    }

    Ok(StatusCode::NO_CONTENT)
}

async fn generate_barcode(
    State(state): State<ProductState>,
    Path(id): Path<String>,
) -> Result<Json<BarcodeResponse>, AppError> {
    // Get product
    let product = sqlx::query_as::<_, (String, String)>(
        "SELECT id, sku FROM products WHERE id = $1",
    )
    .bind(&id)
    .fetch_optional(&state.db)
    .await
    .map_err(|e| AppError::Internal(anyhow::anyhow!("Database error: {}", e)))?
    .ok_or_else(|| AppError::NotFound("Product not found".to_string()))?;

    let sku = product.1;

    // Generate Code128 barcode using barcoders
    use barcoders::sym::code128::Code128;
    use barcoders::Barcode;
    
    let barcode = Code128::new(sku.as_bytes())
        .map_err(|e| AppError::Internal(anyhow::anyhow!("Barcode generation error: {}", e)))?;

    // Create image
    let width = 200;
    let height = 100;
    let mut image = ImageBuffer::<Luma<u8>, Vec<u8>>::new(width, height);

    // Fill with white
    for pixel in image.pixels_mut() {
        *pixel = Luma([255u8]);
    }

    // Draw barcode
    let encoded = barcode.encode();
    let bar_width = width / (encoded.len() as u32);
    
    for (i, &bit) in encoded.iter().enumerate() {
        if bit {
            let x = (i as u32) * bar_width;
            for y in 0..height {
                for dx in 0..bar_width.min(width - x) {
                    if x + dx < width {
                        image.put_pixel(x + dx, y, Luma([0u8]));
                    }
                }
            }
        }
    }

    // Convert to base64
    let mut buffer = Vec::new();
    {
        let mut cursor = std::io::Cursor::new(&mut buffer);
        image::codecs::png::PngEncoder::new(&mut cursor)
            .encode(
                &image,
                width,
                height,
                image::ColorType::L8,
            )
            .map_err(|e| AppError::Internal(anyhow::anyhow!("Image encoding error: {}", e)))?;
    }

    let base64_image = STANDARD.encode(&buffer);

    Ok(Json(BarcodeResponse {
        barcode_image: format!("data:image/png;base64,{}", base64_image),
        format: "Code128".to_string(),
        value: sku,
    }))
}

