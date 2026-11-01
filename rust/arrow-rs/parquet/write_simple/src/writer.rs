use std::fs::File;

use arrow_array::record_batch;
use parquet::arrow::arrow_writer::ArrowWriter;

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

fn main() -> Result<()> {
    let file_name = "data.parquet";

    let batch = record_batch!(
        ("name", Utf8, ["A1", "B2", "C3"]),
        ("value", Int32, [11, 22, 33]),
        ("flag", Boolean, [true, false, true])
    )?;

    let file = File::create(file_name)?;

    let mut writer = ArrowWriter::try_new(file, batch.schema(), None)?;

    writer.write(&batch)?;

    writer.close()?;

    println!("create file: {}", file_name);

    Ok(())
}
