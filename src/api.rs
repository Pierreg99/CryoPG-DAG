//! Version 1 read-only analysis facade.
use crate::{Limits, ir::{Ir,IrError,CriticalPath}};
#[derive(Debug,Clone,PartialEq,Eq)]
pub struct Analysis {pub canonical:String,pub order:Vec<String>,pub critical:CriticalPath}
pub fn analyze_v1(input:&str,limits:Limits)->Result<Analysis,IrError>{
    let ir=Ir::parse(input,limits)?;
    Ok(Analysis{canonical:ir.canonical()?,order:ir.compile()?.order().to_vec(),critical:ir.critical_path()?})
}
