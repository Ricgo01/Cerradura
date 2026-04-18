use std::fmt;

// Esta estructura guarda una regla de la gramatica, por ejemplo: S -> SS+
#[derive(Debug, Clone)]
pub struct Produccion {
    pub izquierda: String,
    pub derecha: String,
}

// Esta estructura representa un Item LR(0), que es una produccion con la posicion del punto
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Item {
    pub izquierda: String,
    pub derecha: String,
    pub punto: usize,
}

// Implementamos Display para poder imprimir los items con el punto visible
impl fmt::Display for Item {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // Tomamos los caracteres antes y despues del punto para armar la representacion
        let izq_punto: String = self.derecha.chars().take(self.punto).collect();
        let der_punto: String = self.derecha.chars().skip(self.punto).collect();

        // Usamos un punto simple (.) para marcar la posicion dentro de la produccion
        write!(f, "{} -> {}.{}", self.izquierda, izq_punto, der_punto)
    }
}