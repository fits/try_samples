use std::fs::File;

use arrow_array::{Int32Array, RecordBatchReader, StringArray, UInt32Array};
use parquet::arrow::arrow_reader::ParquetRecordBatchReaderBuilder;

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

fn main() -> Result<()> {
    let file_name = "data.parquet";

    let file = File::open(file_name)?;

    let reader = ParquetRecordBatchReaderBuilder::try_new(file)?.build()?;

    println!("schema={:?}", reader.schema());

    for r in reader {
        let r = r?;

        let name = r
            .column_by_name("item.name")
            .ok_or("no item.name")?
            .as_any()
            .downcast_ref::<StringArray>()
            .ok_or("failed downcast")?;

        println!("item.name: [ {}, {} ]", name.value(0), name.value(1));

        let value = r
            .column_by_name("item.value")
            .ok_or("no item.value")?
            .as_any()
            .downcast_ref::<Int32Array>()
            .ok_or("failed downcast")?;

        println!("item.value: [ {}, {} ]", value.value(0), value.value(1));

        let qty = r
            .column_by_name("qty")
            .ok_or("no qty")?
            .as_any()
            .downcast_ref::<UInt32Array>()
            .ok_or("failed downcast")?;

        println!("qty: [ {}, {} ]", qty.value(0), qty.value(1));
    }

    Ok(())
}
