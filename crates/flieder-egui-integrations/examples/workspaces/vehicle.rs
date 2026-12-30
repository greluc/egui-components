use crate::Gallery;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Shape {
    Diesel,
    Express,
    Ocean,
    Electric,
    Railbus,
    Red,
    Coach,
    Goods,
    Tank,
}

#[derive(Clone, Copy)]
pub(super) struct Vehicle {
    pub(super) shape: Shape,
    pub(super) number: &'static str,
    pub(super) maker: &'static str,
    pub(super) era: &'static str,
    pub(super) paint: (&'static str, &'static str),
    pub(super) dcc: u8,
    pub(super) length: u16,
    pub(super) location: (&'static str, &'static str),
    pub(super) service: &'static str,
    pub(super) sound: bool,
}

impl Vehicle {
    pub(super) const fn kind(self, app: &Gallery) -> &'static str {
        match self.shape {
            Shape::Diesel | Shape::Ocean | Shape::Red => app.text("Diesellok", "Diesel"),
            Shape::Express | Shape::Electric => app.text("Elektrolok", "Electric"),
            Shape::Railbus => app.text("Triebwagen", "Railcar"),
            Shape::Coach => app.text("Reisezugwagen", "Coach"),
            Shape::Tank | Shape::Goods => app.text("Güterwagen", "Wagon"),
        }
    }

    pub(super) const fn company(self) -> &'static str {
        if matches!(self.shape, Shape::Red) {
            "DB AG"
        } else {
            "DB"
        }
    }

    pub(super) fn status(self, app: &Gallery) -> &'static str {
        match self.location.0 {
            "Depot" => app.text("Im Depot", "In depot"),
            "Werkstatt" => app.text("Wartung", "Servicing"),
            _ => app.text("Im Einsatz", "In service"),
        }
    }

    pub(super) fn digital(self) -> String {
        if self.dcc == 0 {
            String::from("–")
        } else {
            format!("DCC {}", self.dcc)
        }
    }
}

pub(super) const FLEET: [Vehicle; 9] = [
    Vehicle {
        shape: Shape::Diesel,
        number: "212 084-8",
        maker: "Brawa",
        era: "IV",
        paint: ("Altrot", "Old red"),
        dcc: 12,
        length: 139,
        location: ("Gleis 1", "Track 1"),
        service: "N 421",
        sound: true,
    },
    Vehicle {
        shape: Shape::Express,
        number: "103 113-7",
        maker: "Roco",
        era: "IV",
        paint: ("Beige und Rot", "Beige and red"),
        dcc: 3,
        length: 224,
        location: ("Depot", "Depot"),
        service: "–",
        sound: true,
    },
    Vehicle {
        shape: Shape::Ocean,
        number: "212 062-4",
        maker: "Brawa",
        era: "IV",
        paint: ("Ozeanblau und Beige", "Ocean blue and beige"),
        dcc: 22,
        length: 139,
        location: ("Depot", "Depot"),
        service: "–",
        sound: false,
    },
    Vehicle {
        shape: Shape::Electric,
        number: "140 438-3",
        maker: "Piko",
        era: "IV",
        paint: ("Chromoxidgrün", "Chrome green"),
        dcc: 40,
        length: 189,
        location: ("Gleis 2", "Track 2"),
        service: "G 82",
        sound: true,
    },
    Vehicle {
        shape: Shape::Railbus,
        number: "798 625-0",
        maker: "Roco",
        era: "IV",
        paint: ("Purpurrot", "Purple red"),
        dcc: 98,
        length: 160,
        location: ("Depot", "Depot"),
        service: "–",
        sound: false,
    },
    Vehicle {
        shape: Shape::Red,
        number: "218 424-0",
        maker: "Piko",
        era: "VI",
        paint: ("Verkehrsrot", "Traffic red"),
        dcc: 18,
        length: 189,
        location: ("Werkstatt", "Workshop"),
        service: "–",
        sound: true,
    },
    Vehicle {
        shape: Shape::Coach,
        number: "Bn 719",
        maker: "Roco",
        era: "IV",
        paint: ("Silber", "Silver"),
        dcc: 0,
        length: 303,
        location: ("Gleis 1", "Track 1"),
        service: "N 421",
        sound: false,
    },
    Vehicle {
        shape: Shape::Goods,
        number: "Gms 54",
        maker: "Brawa",
        era: "III",
        paint: ("Rotbraun", "Red brown"),
        dcc: 0,
        length: 115,
        location: ("Gleis 2", "Track 2"),
        service: "G 82",
        sound: false,
    },
    Vehicle {
        shape: Shape::Tank,
        number: "Zas",
        maker: "Piko",
        era: "IV",
        paint: ("Lichtgrau", "Light grey"),
        dcc: 0,
        length: 180,
        location: ("Gleis 2", "Track 2"),
        service: "G 82",
        sound: false,
    },
];
