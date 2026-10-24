use crate::generate_invoice_from_time_blocks;
use db_core::types::ObjectDoc;
use thiserror::Error;

pub const GENERATE_INVOICE: &str = "generate_invoice";

#[derive(Debug, Error, PartialEq, Eq)]
pub enum BillbotError {
    #[error("mcp tool is not registered: {tool}")]
    ToolNotRegistered { tool: &'static str },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GenerateInvoiceRequest {
    pub invoice_id: String,
    pub space_id: String,
    pub invoice_number: String,
    pub client_id: String,
    pub hourly_rate_cents: i64,
    pub billable_minutes: u32,
    pub issued_at_ms: i64,
}

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct BillbotMcpRegistry {
    generate_invoice: bool,
}

impl BillbotMcpRegistry {
    pub fn register_generate_invoice(&mut self) {
        self.generate_invoice = true;
    }

    pub fn registered_tool_names(&self) -> Vec<&'static str> {
        if self.generate_invoice {
            vec![GENERATE_INVOICE]
        } else {
            Vec::new()
        }
    }

    pub fn accessible_value(total_cents: i64) -> String {
        format!("{GENERATE_INVOICE}|{total_cents}")
    }

    pub fn generate_invoice(
        &self,
        request: &GenerateInvoiceRequest,
    ) -> Result<ObjectDoc, BillbotError> {
        if !self.generate_invoice {
            return Err(BillbotError::ToolNotRegistered {
                tool: GENERATE_INVOICE,
            });
        }
        Ok(generate_invoice_from_time_blocks(
            request.invoice_id.clone(),
            request.space_id.clone(),
            &request.invoice_number,
            &request.client_id,
            request.hourly_rate_cents,
            request.billable_minutes,
            request.issued_at_ms,
        ))
    }
}
