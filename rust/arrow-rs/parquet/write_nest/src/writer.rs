use std::fs::File;
use std::sync::Arc;

use arrow_array::{ArrayRef, Int32Array, RecordBatch, StringArray, StructArray, UInt32Array};
use arrow_schema::{DataType, Field, Fields, Schema};
use parquet::arrow::arrow_writer::ArrowWriter;

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

fn main() -> Result<()> {
    let file_name = "data.parquet";

    let name = Arc::new(Field::new("name", DataType::Utf8, false));
    let value = Arc::new(Field::new("value", DataType::Int32, false));
    let qty = Arc::new(Field::new("qty", DataType::UInt32, false));

    let item = Arc::new(Field::new(
        "item",
        DataType::Struct(Fields::from(vec![name.clone(), value.clone()])),
        false,
    ));

    let schema = Schema::new(vec![item.clone(), qty.clone()]);

    let name_field = StringArray::from(vec!["item-A", "item:B"]);
    let value_field = Int32Array::from(vec![11, 22]);
    let qty_field = UInt32Array::from(vec![151, 282]);

    let item_field = StructArray::from(vec![
        (name.clone(), Arc::new(name_field.clone()) as ArrayRef),
        (value.clone(), Arc::new(value_field.clone()) as ArrayRef),
    ]);

    let batch = RecordBatch::try_new(
        Arc::new(schema.clone()),
        vec![Arc::new(item_field.clone()), Arc::new(qty_field.clone())],
    )?
    .normalize(".", None)?;

    let file = File::create(file_name)?;

    let mut writer = ArrowWriter::try_new(file, batch.schema(), None)?;

    writer.write(&batch)?;

    writer.close()?;

    println!("create file: {}", file_name);

    Ok(())
}
