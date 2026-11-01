use std::fs::File;

use arrow_array::RecordBatchReader;
use parquet::arrow::arrow_reader::ParquetRecordBatchReaderBuilder;

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

fn main() -> Result<()> {
    let file_name = "data.parquet";

    let file = File::open(file_name)?;

    let reader = ParquetRecordBatchReaderBuilder::try_new(file)?.build()?;

    println!("schema={:?}", reader.schema());

    for r in reader {
        let r = r?;

        for f in r.schema().fields() {
            let name = f.name();

            let col = r.column_by_name(name);

            if let Some(col) = col {
                println!("column name={}, data={:?}", name, col);
            }
        }
    }

    Ok(())
}
