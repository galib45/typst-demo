use anyhow::Context;
use std::result::Result::Ok;
use typst::diag::Warned;
use typst_pdf::{PdfStandard, PdfStandards};

pub mod source;
pub mod world;

fn pdf_options() -> typst_pdf::PdfOptions {
    let local_datetime = typst_kit::datetime::Time::system().today(None).unwrap();
    typst_pdf::PdfOptions {
        ident: typst::foundations::Smart::Auto,
        creator: typst::foundations::Smart::Auto,
        timestamp: typst_pdf::Timestamp::new_local(local_datetime, 0),
        page_ranges: None,
        standards: PdfStandards::new(&[PdfStandard::V_1_4]).unwrap(),
        tagged: true,
        pretty: true,
    }
}

pub fn compile() -> anyhow::Result<()> {
    let environment = world::World::new();
    let Warned { output, warnings } = typst::compile::<typst_layout::PagedDocument>(&environment);
    if !warnings.is_empty() {
        dbg!(warnings);
    }

    match output {
        Ok(document) => {
            let options = pdf_options();
            let bytes = typst_pdf::pdf(&document, &options)
                .map_err(|errors| anyhow::anyhow!("failed to generate PDF: {errors:#?}"))?;
            std::fs::write("output.pdf", bytes).with_context(|| format!("failed to write PDF"))?;
            println!("wrote output.pdf");
        }
        Err(errors) => {
            dbg!(errors);
        }
    }
    Ok(())
}
