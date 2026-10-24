use crate::{DoubleEntryPosting, LedgerError};

pub const CATEGORIZE_TRANSACTIONS: &str = "categorize_transactions";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CategorizedTransaction {
    pub transaction_id: String,
    pub category: String,
    pub tax_deductible_1099: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CategorizeTransactionsOutcome {
    pub tool: &'static str,
    pub transactions: Vec<CategorizedTransaction>,
}

impl CategorizeTransactionsOutcome {
    pub fn accessible_value(&self) -> String {
        let category = self
            .transactions
            .first()
            .map(|transaction| transaction.category.as_str())
            .unwrap_or("");
        let deductible = self
            .transactions
            .first()
            .map(|transaction| transaction.tax_deductible_1099)
            .unwrap_or(false);
        let flag = if deductible { "1099:yes" } else { "1099:no" };
        format!("{}|{category}|{flag}", self.tool)
    }
}

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct LedgerMcpRegistry {
    categorize_transactions: bool,
}

impl LedgerMcpRegistry {
    pub fn register_categorize_transactions(&mut self) {
        self.categorize_transactions = true;
    }

    pub fn registered_tool_names(&self) -> Vec<&'static str> {
        if self.categorize_transactions {
            vec![CATEGORIZE_TRANSACTIONS]
        } else {
            Vec::new()
        }
    }

    pub fn categorize_transactions(
        &self,
        postings: &[DoubleEntryPosting],
    ) -> Result<CategorizeTransactionsOutcome, LedgerError> {
        if !self.categorize_transactions {
            return Err(LedgerError::ToolNotRegistered {
                tool: CATEGORIZE_TRANSACTIONS,
            });
        }
        let mut transactions = Vec::with_capacity(postings.len());
        for posting in postings {
            let (category, tax_deductible_1099) = categorize_one(posting)?;
            transactions.push(CategorizedTransaction {
                transaction_id: posting.transaction_id.clone(),
                category,
                tax_deductible_1099,
            });
        }
        Ok(CategorizeTransactionsOutcome {
            tool: CATEGORIZE_TRANSACTIONS,
            transactions,
        })
    }
}

fn categorize_one(posting: &DoubleEntryPosting) -> Result<(String, bool), LedgerError> {
    posting.validate_balanced()?;
    let description = posting.description.to_lowercase();
    let deductible = posting.auto_categorize_1099();
    let category = if description.contains("software")
        || description.contains("cloud")
        || description.contains("hosting")
    {
        "Software".to_string()
    } else if description.contains("hardware") {
        "Hardware".to_string()
    } else if description.contains("contractor") {
        "ContractLabor".to_string()
    } else if let Some(rest) = posting.debit_account.strip_prefix("Expenses:") {
        let segment = rest.split(':').next().unwrap_or("");
        if segment.is_empty() {
            "Uncategorized".to_string()
        } else {
            segment.to_string()
        }
    } else {
        "Uncategorized".to_string()
    };
    Ok((category, deductible))
}
