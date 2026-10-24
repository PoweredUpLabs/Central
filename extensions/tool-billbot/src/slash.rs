pub const INVOICE_SLASH: &str = "/invoice";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InvoiceSlashEmbed {
    pub command: &'static str,
    pub invoice_ref: String,
}

impl InvoiceSlashEmbed {
    pub fn accessible_value(&self) -> String {
        format!("{}|{}", self.command, self.invoice_ref)
    }

    pub fn accessible_description(&self) -> String {
        format!("{} {}", self.command, self.invoice_ref)
    }
}

/// Parses a leading `/invoice` slash command. `/invoices` and bare `/invoice` are not embeds.
pub fn parse_invoice_slash(input: &str) -> Option<InvoiceSlashEmbed> {
    let trimmed = input.trim();
    let rest = trimmed.strip_prefix(INVOICE_SLASH)?;
    let boundary = rest.chars().next()?;
    if boundary.is_ascii_alphanumeric() {
        return None;
    }
    let invoice_ref = rest.trim().to_string();
    if invoice_ref.is_empty() {
        return None;
    }
    Some(InvoiceSlashEmbed {
        command: INVOICE_SLASH,
        invoice_ref,
    })
}
