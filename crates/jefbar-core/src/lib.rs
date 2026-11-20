//! JEFBAR NG — calcul de structures à poutres droites (méthode des déplacements).
//!
//! Théorie des poutres droites de Navier-Bernoulli, élastiques linéaires, en 3D
//! (6 ddl par nœud). Le calcul statique donne la solution exacte de cette théorie.

pub mod analysis;
pub mod buckling;
pub mod dynamics;
pub mod edit;
pub mod element;
pub mod frame;
pub mod io;
pub mod linalg;
pub mod modal;
pub mod model;
