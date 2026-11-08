use arrow_array::{RecordBatch, StringArray};
use iceberg::arrow::schema_to_arrow_schema;
use iceberg::io::FileIO;
use iceberg::memory::MemoryCatalogBuilder;
use iceberg::spec::{DataFileFormat, NestedField, PrimitiveType, Schema, Type};
use iceberg::writer::base_writer::data_file_writer::DataFileWriterBuilder;
use iceberg::writer::file_writer::ParquetWriterBuilder;
use iceberg::writer::file_writer::location_generator::{
    DefaultFileNameGenerator, DefaultLocationGenerator,
};
use iceberg::writer::file_writer::rolling_writer::RollingFileWriterBuilder;
use iceberg::writer::{IcebergWriter, IcebergWriterBuilder};
use iceberg::{Catalog, CatalogBuilder, NamespaceIdent, Result, TableCreation, TableIdent};

use std::collections::HashMap;
use std::sync::Arc;

#[tokio::main]
async fn main() -> Result<()> {
    use iceberg::memory::MEMORY_CATALOG_WAREHOUSE;

    let props = HashMap::from([(
        MEMORY_CATALOG_WAREHOUSE.to_string(),
        "memory:///simple".to_string(),
    )]);

    let catalog = MemoryCatalogBuilder::default()
        .load("memory", props)
        .await?;

    let simple = NamespaceIdent::new("simple".into());

    catalog.create_namespace(&simple, HashMap::new()).await?;

    let schema = Schema::builder()
        .with_fields(vec![
            NestedField::required(1, "name", Type::Primitive(PrimitiveType::String)).into(),
        ])
        .build()?;

    let creation = TableCreation::builder()
        .name("items".into())
        .schema(schema)
        .build();

    catalog.create_table(&simple, creation).await?;

    let table = catalog
        .load_table(&TableIdent::from_strs(["simple", "items"])?)
        .await?;

    println!("* table = {}", table.identifier());
    println!("* schema = {}", table.current_schema_ref());

    let location_gen = DefaultLocationGenerator::new(table.metadata())?;
    let file_name_gen = DefaultFileNameGenerator::new("s1".into(), None, DataFileFormat::Parquet);

    let parquet_writer_builder = ParquetWriterBuilder::from_table_properties(
        &table.metadata().table_properties(),
        table.current_schema_ref(),
    )?;

    let rolling_writer_builder = RollingFileWriterBuilder::new_with_default_file_size(
        parquet_writer_builder,
        FileIO::new_with_memory(),
        location_gen,
        file_name_gen,
    );

    let mut writer = DataFileWriterBuilder::new(rolling_writer_builder)
        .build(None)
        .await?;

    let arrow_schema = Arc::new(schema_to_arrow_schema(&table.current_schema_ref())?);

    println!("* arrow schema: {}", arrow_schema);

    let data_array = StringArray::from(vec!["item-A", "itemB", "item_C"]);

    let input = RecordBatch::try_new(arrow_schema, vec![Arc::new(data_array)])?;

    println!("* input = {:?}", input);

    writer.write(input).await?;

    let w_res = writer.close().await?;

    println!("* write result = {:?}", w_res);

    Ok(())
}
