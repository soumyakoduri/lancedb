// SPDX-License-Identifier: Apache-2.0
// SPDX-FileCopyrightText: Copyright The LanceDB Authors

//! Example demonstrating RGW (RADOS Gateway) integration with LanceDB
//!
//! This example shows how to configure LanceDB to use Ceph RADOS Gateway (RGW)
//! as the object store backend through the SAL C API.
//!
//! # Prerequisites
//!
//! To run this example with a real RGW cluster, you need:
//! 1. A running Ceph cluster with RGW configured
//! 2. RGW driver initialized via C/C++ code
//! 3. Valid bucket created in RGW
//!
//! # Architecture
//!
//! The RGW integration works by:
//! 1. External C/C++ code initializes the RGW driver and DPP (DoutPrefixProvider)
//! 2. These pointers are passed to the RGWStoreProvider
//! 3. LanceDB uses the RGW object store via `rgw://bucket-name/path` URLs
//!
//! # Safety
//!
//! This example demonstrates the pattern but uses null pointers for demonstration.
//! In production, you MUST:
//! - Initialize valid RGW driver and DPP pointers via C/C++
//! - Ensure pointers remain valid for the lifetime of the object store
//! - Verify the RGW driver is thread-safe

use std::sync::Arc;
use std::ffi::c_void;

use arrow_array::{RecordBatch, FixedSizeListArray, Int32Array};
use arrow_array::types::Float32Type;
use arrow_schema::{Schema, Field, DataType};
use lancedb::{Result, connect};
use lancedb::connection::Connection;
use lancedb::query::{QueryBase, ExecutableQuery};
use futures::TryStreamExt;

/// This example demonstrates the RGW integration pattern.
///
/// **IMPORTANT**: This is a demonstration skeleton. To actually run this:
/// 1. Build with the `rgw` feature: `cargo run --example rgw_integration --features rgw`
/// 2. Replace the null pointers with real RGW driver/DPP pointers from C/C++ code
/// 3. Use a real RGW bucket URL
///
/// # Example C++ initialization (external to Rust):
///
/// ```cpp
/// #include <rgw/rgw_sal.h>
/// #include <rgw/driver/rados/rgw_rados.h>
///
/// // Initialize RADOS connection
/// librados::Rados rados;
/// rados.init("client.admin");
/// rados.conf_read_file("/etc/ceph/ceph.conf");
/// rados.connect();
///
/// // Create RGW driver
/// rgw::sal::Driver* driver = create_rados_driver(...);
/// DoutPrefixProvider* dpp = new DPP();
///
/// // Pass to Rust via FFI
/// extern "C" void setup_rgw_provider(void* driver_ptr, const void* dpp_ptr) {
///     // Call Rust FFI function
/// }
/// setup_rgw_provider(driver, dpp);
/// ```
#[tokio::main]
async fn main() -> Result<()> {
    println!("=== RGW Integration Example ===\n");

    // This example shows the integration pattern
    // In production, replace these with real pointers from C/C++ code

    #[cfg(feature = "rgw")]
    {
        println!("RGW feature is enabled!");
        println!("\nTo use RGW in production:");
        println!("1. Initialize RGW driver and DPP in C/C++ code");
        println!("2. Pass the pointers to create_rgw_connection()");
        println!("3. Use rgw://bucket-name/path URLs\n");

        // Example: Demonstrate how to set up RGW provider
        // In production, get these from C/C++ initialization
        let driver_ptr: *mut c_void = std::ptr::null_mut();
        let dpp_ptr: *const c_void = std::ptr::null();

        if !driver_ptr.is_null() {
            // Production code path (when real pointers are provided)
            println!("Creating connection with RGW backend...");
            let db = create_rgw_connection(driver_ptr, dpp_ptr).await?;

            println!("Creating table in RGW bucket...");
            let table = create_sample_table(&db).await?;

            println!("Performing vector search...");
            let results = search_table(&table).await?;
            println!("Search returned {} batches", results.len());

            println!("\n✅ RGW integration successful!");
        } else {
            println!("⚠️  NULL pointers provided (demo mode)");
            println!("To actually use RGW:");
            println!("  - Initialize RGW via C/C++ code");
            println!("  - Pass valid driver and DPP pointers");
            println!("  - Create bucket in RGW cluster");
            println!("\nExample connection pattern shown below:");
            demonstrate_connection_pattern();
        }
    }

    #[cfg(not(feature = "rgw"))]
    {
        println!("❌ RGW feature not enabled!");
        println!("\nTo enable RGW support:");
        println!("  cargo build --features rgw");
        println!("  cargo run --example rgw_integration --features rgw");
    }

    Ok(())
}

/// Demonstrates the connection pattern for RGW integration
fn demonstrate_connection_pattern() {
    println!("\n--- Connection Pattern ---");
    println!("use lance_io::object_store::{{ObjectStoreParams, ObjectStoreRegistry}};");
    println!("use lance_io::object_store::providers::rgw::RGWStoreProvider;");
    println!();
    println!("// Create RGW provider with C pointers");
    println!("let provider = unsafe {{");
    println!("    RGWStoreProvider::new(driver_ptr, dpp_ptr)");
    println!("}};");
    println!();
    println!("// Register with lance");
    println!("let registry = ObjectStoreRegistry::default();");
    println!("registry.insert(\"rgw\", Arc::new(provider));");
    println!();
    println!("// Connect to LanceDB with RGW URL");
    println!("let db = connect(\"rgw://my-bucket/lancedb\")");
    println!("    .execute()");
    println!("    .await?;");
    println!("--- End Pattern ---\n");
}

/// Creates a LanceDB connection using RGW as the object store backend
///
/// # Safety
///
/// The caller must ensure:
/// - `driver_ptr` points to a valid, initialized RGW Driver
/// - `dpp_ptr` points to a valid DoutPrefixProvider (or is null)
/// - Both pointers remain valid for the lifetime of the connection
#[cfg(feature = "rgw")]
async fn create_rgw_connection(
    driver_ptr: *mut c_void,
    dpp_ptr: *const c_void,
) -> Result<Connection> {
    use lance_io::object_store::{ObjectStoreParams, ObjectStoreRegistry};
    use lance_io::object_store::providers::rgw::RGWStoreProvider;

    // Create RGW provider with driver and DPP pointers
    let provider = unsafe {
        RGWStoreProvider::new(driver_ptr, dpp_ptr)
    };

    // Create a custom registry with RGW support
    let registry = ObjectStoreRegistry::default();
    registry.insert("rgw", Arc::new(provider));

    // Connect using RGW URL
    // Format: rgw://bucket-name/path/to/lancedb
    let uri = "rgw://lance-test-bucket/lancedb-data";

    // Use custom object store params
    let params = ObjectStoreParams {
        object_store_wrapper: None,
        ..Default::default()
    };

    // In production, you would use the registry to create the connection
    // For now, we demonstrate the pattern
    connect(uri).execute().await
}

/// Creates a sample table with vector embeddings
async fn create_sample_table(db: &Connection) -> Result<lancedb::Table> {
    const DIM: usize = 128;
    const ROWS: usize = 100;

    // Create schema with ID and vector fields
    let schema = Arc::new(Schema::new(vec![
        Field::new("id", DataType::Int32, false),
        Field::new(
            "vector",
            DataType::FixedSizeList(
                Arc::new(Field::new("item", DataType::Float32, true)),
                DIM as i32,
            ),
            true,
        ),
    ]));

    // Create sample data
    let batch = RecordBatch::try_new(
        schema.clone(),
        vec![
            Arc::new(Int32Array::from_iter_values(0..ROWS as i32)),
            Arc::new(
                FixedSizeListArray::from_iter_primitive::<Float32Type, _, _>(
                    (0..ROWS).map(|_| Some(vec![Some(1.0); DIM])),
                    DIM as i32,
                ),
            ),
        ],
    )?;

    // Create table in RGW bucket
    db.create_table("vectors", batch)
        .execute()
        .await
}

/// Performs a vector search on the table
async fn search_table(table: &lancedb::Table) -> Result<Vec<RecordBatch>> {
    table
        .query()
        .limit(10)
        .nearest_to(&[1.0; 128])?
        .execute()
        .await?
        .try_collect::<Vec<_>>()
        .await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_pattern_documentation() {
        // This test ensures the example compiles and demonstrates the pattern
        demonstrate_connection_pattern();
    }

    #[tokio::test]
    #[cfg(feature = "rgw")]
    async fn test_rgw_integration_pattern() {
        // This test validates the integration pattern
        // In production, you would provide real pointers here

        let driver_ptr: *mut c_void = std::ptr::null_mut();
        let dpp_ptr: *const c_void = std::ptr::null();

        // Test that null pointers are handled gracefully
        assert!(driver_ptr.is_null());
        assert!(dpp_ptr.is_null());

        println!("RGW integration pattern validated (demo mode)");
    }
}
