use crate::grpc::products;
use crate::jwt::JwtService;
use sqlx::PgPool;
use std::sync::Arc;
use tonic::{Request, Response, Status};

pub struct ProductServiceImpl {
    db: Arc<PgPool>,
    jwt_service: Arc<JwtService>,
}

impl ProductServiceImpl {
    pub fn new(db: PgPool, jwt_service: JwtService) -> Self {
        Self {
            db: Arc::new(db),
            jwt_service: Arc::new(jwt_service),
        }
    }
}

#[tonic::async_trait]
impl products::product_service_server::ProductService for ProductServiceImpl {
    async fn create_product(
        &self,
        request: Request<products::CreateProductRequest>,
    ) -> Result<Response<products::ProductResponse>, Status> {
        let req = request.into_inner();

        // Validate input
        if req.name.is_empty() || req.sku.is_empty() {
            return Err(Status::invalid_argument("Name and SKU are required"));
        }

        if req.price < 0.0 {
            return Err(Status::invalid_argument("Price must be non-negative"));
        }

        // Check if SKU exists
        let existing = sqlx::query_as::<_, (String,)>(
            "SELECT id FROM products WHERE sku = $1",
        )
        .bind(&req.sku)
        .fetch_optional(self.db.as_ref())
        .await
        .map_err(|e| Status::internal(format!("Database error: {}", e)))?;

        if existing.is_some() {
            return Err(Status::already_exists("Product with this SKU already exists"));
        }

        let product_id = uuid::Uuid::new_v4().to_string();
        let now = chrono::Utc::now().to_rfc3339();

        sqlx::query(
            "INSERT INTO products (id, name, description, price, quantity, sku, created_at, updated_at) 
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8)",
        )
        .bind(&product_id)
        .bind(&req.name)
        .bind(&req.description)
        .bind(&req.price)
        .bind(&req.quantity)
        .bind(&req.sku)
        .bind(&now)
        .bind(&now)
        .execute(self.db.as_ref())
        .await
        .map_err(|e| Status::internal(format!("Database error: {}", e)))?;

        Ok(Response::new(products::ProductResponse {
            product: Some(products::Product {
                id: product_id,
                name: req.name,
                description: req.description,
                price: req.price,
                quantity: req.quantity,
                sku: req.sku,
                created_at: now.clone(),
                updated_at: now,
            }),
        }))
    }

    async fn get_product(
        &self,
        request: Request<products::GetProductRequest>,
    ) -> Result<Response<products::ProductResponse>, Status> {
        let req = request.into_inner();

        let product = sqlx::query_as::<_, (String, String, String, f64, i32, String, String, String)>(
            "SELECT id, name, description, price, quantity, sku, created_at, updated_at 
             FROM products WHERE id = $1",
        )
        .bind(&req.id)
        .fetch_optional(self.db.as_ref())
        .await
        .map_err(|e| Status::internal(format!("Database error: {}", e)))?
        .ok_or_else(|| Status::not_found("Product not found"))?;

        Ok(Response::new(products::ProductResponse {
            product: Some(products::Product {
                id: product.0,
                name: product.1,
                description: product.2,
                price: product.3,
                quantity: product.4,
                sku: product.5,
                created_at: product.6,
                updated_at: product.7,
            }),
        }))
    }

    async fn list_products(
        &self,
        request: Request<products::ListProductsRequest>,
    ) -> Result<Response<products::ListProductsResponse>, Status> {
        let req = request.into_inner();

        let page = req.page.max(1);
        let page_size = req.page_size.max(1).min(100);
        let offset = (page - 1) * page_size;

        let products = sqlx::query_as::<_, (String, String, String, f64, i32, String, String, String)>(
            "SELECT id, name, description, price, quantity, sku, created_at, updated_at 
             FROM products 
             ORDER BY created_at DESC 
             LIMIT $1 OFFSET $2",
        )
        .bind(page_size)
        .bind(offset)
        .fetch_all(self.db.as_ref())
        .await
        .map_err(|e| Status::internal(format!("Database error: {}", e)))?;

        let total = sqlx::query_as::<_, (i64,)>(
            "SELECT COUNT(*) FROM products",
        )
        .fetch_one(self.db.as_ref())
        .await
        .map_err(|e| Status::internal(format!("Database error: {}", e)))?
        .0;

        let product_list: Vec<products::Product> = products
            .into_iter()
            .map(|p| products::Product {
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

        Ok(Response::new(products::ListProductsResponse {
            products: product_list,
            total,
            page,
            page_size,
        }))
    }

    async fn update_product(
        &self,
        request: Request<products::UpdateProductRequest>,
    ) -> Result<Response<products::ProductResponse>, Status> {
        let req = request.into_inner();

        // Check if product exists
        let existing = sqlx::query_as::<_, (String,)>(
            "SELECT id FROM products WHERE id = $1",
        )
        .bind(&req.id)
        .fetch_optional(self.db.as_ref())
        .await
        .map_err(|e| Status::internal(format!("Database error: {}", e)))?
        .ok_or_else(|| Status::not_found("Product not found"))?;

        // Build update query
        let mut updates = Vec::new();
        let mut bind_index = 1;

        if let Some(ref name) = req.name {
            updates.push(format!("name = ${}", bind_index));
            bind_index += 1;
        }
        if let Some(ref description) = req.description {
            updates.push(format!("description = ${}", bind_index));
            bind_index += 1;
        }
        if let Some(ref price) = req.price {
            updates.push(format!("price = ${}", bind_index));
            bind_index += 1;
        }
        if let Some(ref quantity) = req.quantity {
            updates.push(format!("quantity = ${}", bind_index));
            bind_index += 1;
        }
        if let Some(ref sku) = req.sku {
            updates.push(format!("sku = ${}", bind_index));
            bind_index += 1;
        }

        if !updates.is_empty() {
            updates.push(format!("updated_at = ${}", bind_index));
            let update_query = format!(
                "UPDATE products SET {} WHERE id = ${}",
                updates.join(", "),
                bind_index + 1
            );

            let mut query = sqlx::query(&update_query);
            
            if let Some(ref name) = req.name {
                query = query.bind(name);
            }
            if let Some(ref description) = req.description {
                query = query.bind(description);
            }
            if let Some(ref price) = req.price {
                query = query.bind(price);
            }
            if let Some(ref quantity) = req.quantity {
                query = query.bind(quantity);
            }
            if let Some(ref sku) = req.sku {
                query = query.bind(sku);
            }
            query = query.bind(chrono::Utc::now().to_rfc3339());
            query = query.bind(&req.id);

            query
                .execute(self.db.as_ref())
                .await
                .map_err(|e| Status::internal(format!("Database error: {}", e)))?;
        }

        // Return updated product
        let product = sqlx::query_as::<_, (String, String, String, f64, i32, String, String, String)>(
            "SELECT id, name, description, price, quantity, sku, created_at, updated_at 
             FROM products WHERE id = $1",
        )
        .bind(&req.id)
        .fetch_one(self.db.as_ref())
        .await
        .map_err(|e| Status::internal(format!("Database error: {}", e)))?;

        Ok(Response::new(products::ProductResponse {
            product: Some(products::Product {
                id: product.0,
                name: product.1,
                description: product.2,
                price: product.3,
                quantity: product.4,
                sku: product.5,
                created_at: product.6,
                updated_at: product.7,
            }),
        }))
    }

    async fn delete_product(
        &self,
        request: Request<products::DeleteProductRequest>,
    ) -> Result<Response<products::DeleteProductResponse>, Status> {
        let req = request.into_inner();

        let result = sqlx::query("DELETE FROM products WHERE id = $1")
            .bind(&req.id)
            .execute(self.db.as_ref())
            .await
            .map_err(|e| Status::internal(format!("Database error: {}", e)))?;

        Ok(Response::new(products::DeleteProductResponse {
            success: result.rows_affected() > 0,
        }))
    }

    async fn generate_barcode(
        &self,
        request: Request<products::GenerateBarcodeRequest>,
    ) -> Result<Response<products::BarcodeResponse>, Status> {
        let req = request.into_inner();

        // Get product
        let product = sqlx::query_as::<_, (String, String)>(
            "SELECT id, sku FROM products WHERE id = $1",
        )
        .bind(&req.product_id)
        .fetch_optional(self.db.as_ref())
        .await
        .map_err(|e| Status::internal(format!("Database error: {}", e)))?
        .ok_or_else(|| Status::not_found("Product not found"))?;

        let sku = product.1;

        // Generate barcode image
        let barcode_image = generate_barcode_image(&sku)
            .map_err(|e| Status::internal(format!("Barcode generation error: {}", e)))?;

        Ok(Response::new(products::BarcodeResponse {
            barcode_image,
            format: req.format,
            value: sku,
        }))
    }
}

fn generate_barcode_image(sku: &str) -> Result<Vec<u8>, Box<dyn std::error::Error>> {
    use barcoders::sym::{code128::Code128, Barcode};
    use image::{ImageBuffer, Luma};
    use image::codecs::png::PngEncoder;
    use std::io::Cursor;

    // Generate Code128 barcode
    let barcode = Code128::new(sku)
        .map_err(|e| format!("Barcode generation error: {}", e))?;

    // Encode to bits
    let encoded = barcode.encode();

    // Create image
    let width = 400;
    let height = 100;
    let bar_width = width / (encoded.len() as u32);
    let mut image = ImageBuffer::<Luma<u8>, Vec<u8>>::new(width, height);

    // Fill white background
    for pixel in image.pixels_mut() {
        *pixel = Luma([255u8]);
    }

    // Draw black bars
    for (i, &bit) in encoded.iter().enumerate() {
        if bit == 1 {
            let x = (i as u32) * bar_width;
            for y in 0..height {
                for dx in 0..bar_width.min(width - x) {
                    image.put_pixel(x + dx, y, Luma([0u8]));
                }
            }
        }
    }

    // Encode as PNG
    let mut buffer = Vec::new();
    {
        let mut cursor = Cursor::new(&mut buffer);
        let encoder = PngEncoder::new(&mut cursor);
        encoder.write_image(&image, width, height, image::ColorType::L8)?;
    }

    Ok(buffer)
}
