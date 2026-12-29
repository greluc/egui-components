//! Sample data for keyboard, search and export interactions.

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub(super) enum Status {
    Ready,
    Draft,
    Archived,
}

impl Status {
    pub(super) const fn label(self) -> &'static str {
        match self {
            Self::Ready => "Ready",
            Self::Draft => "Draft",
            Self::Archived => "Archived",
        }
    }
}

pub(super) struct Document {
    pub(super) key: &'static str,
    pub(super) title: &'static str,
    pub(super) status: Status,
    pub(super) priority: u8,
    pub(super) note: &'static str,
}

pub(super) const DOCUMENTS: [Document; 4] = [
    Document {
        key: "brief",
        title: "Design brief",
        status: Status::Ready,
        priority: 3,
        note: "The brief includes the revised delivery dates.",
    },
    Document {
        key: "guide",
        title: "Getting started guide",
        status: Status::Ready,
        priority: 2,
        note: "The installation steps have passed review.",
    },
    Document {
        key: "checklist",
        title: "Review checklist",
        status: Status::Draft,
        priority: 1,
        note: "Two checklist items still need examples.",
    },
    Document {
        key: "template",
        title: "Weekly report template",
        status: Status::Archived,
        priority: 0,
        note: "The new report uses a shorter summary.",
    },
];

pub(super) fn export(rows: &[&Document]) -> String {
    let mut csv = "Document,Status,Priority\r\n".to_owned();
    for row in rows {
        csv.push_str(row.title);
        csv.push(',');
        csv.push_str(row.status.label());
        csv.push(',');
        csv.push_str(&row.priority.to_string());
        csv.push_str("\r\n");
    }
    csv
}
